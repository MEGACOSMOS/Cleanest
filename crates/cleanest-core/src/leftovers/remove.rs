use super::{Leftover, Target, registry};
use crate::platform::reg::RegPath;
use crate::platform::{env, files, shell};
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use windows::Win32::System::SystemInformation::GetLocalTime;

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub removed: usize,
    pub freed: u64,
    /// What could not be removed, with the reason.
    pub failed: Vec<(Target, String)>,
    /// Where the registry backups are, when anything was removed from the registry.
    pub backup: Option<PathBuf>,
}

/// Removes items. Files go to the Recycle Bin when `recycle` is set, and registry keys are
/// always exported first: without a backup, they are left alone.
pub fn remove(items: &[Leftover], recycle: bool, progress: impl Fn(usize)) -> Report {
    let mut report = Report::default();
    let mut backup = Backup::default();
    let roots = env::leftover_roots();
    for (index, item) in items.iter().enumerate() {
        progress(index);
        // Removing a folder may already have taken this item with it.
        if !item.target.exists() {
            report.removed += 1;
            continue;
        }
        match remove_target(&item.target, recycle, &mut backup) {
            Ok(()) => {
                report.removed += 1;
                report.freed += item.size;
                if let Target::Folder(path) | Target::File(path) = &item.target {
                    remove_empty_parents(path, &roots);
                }
            }
            Err(error) => report.failed.push((item.target.clone(), error.to_string())),
        }
    }
    report.backup = backup.folder;
    report
}

fn remove_target(target: &Target, recycle: bool, backup: &mut Backup) -> io::Result<()> {
    let refused = || io::Error::new(io::ErrorKind::PermissionDenied, "protected");
    match target {
        Target::Folder(path) => {
            if files::is_protected(path) {
                return Err(refused());
            }
            shell::delete(path, recycle)
        }
        Target::File(path) => {
            if !path.is_file() || files::is_within(path, &env::windows_dir()) {
                return Err(refused());
            }
            shell::delete(path, recycle)
        }
        Target::Key(path) => {
            if registry::is_protected(path) {
                return Err(refused());
            }
            backup.save(path)?;
            path.delete_tree().map_err(io::Error::from)
        }
        Target::Value(path, name) => {
            if !registry::allows_value_removal(path) {
                return Err(refused());
            }
            backup.save(path)?;
            path.delete_value(name).map_err(io::Error::from)
        }
    }
}

/// Removes the folders that were only there to hold `path`, up to the first one still in use.
///
/// Windows refuses to remove a folder that is not empty this way, so nothing else can go with it.
/// Outside the places where applications keep their folders, an empty one may be wanted.
pub(crate) fn remove_empty_parents(path: &Path, roots: &[PathBuf]) {
    let is_root = |folder: &Path| roots.iter().any(|root| files::key(root) == files::key(folder));
    for folder in path.ancestors().skip(1) {
        // The folder directly inside the closest root says whose this one is.
        let of_an_app = folder
            .ancestors()
            .find(|folder| folder.parent().is_some_and(is_root))
            .and_then(Path::file_name)
            .is_some_and(|name| !files::is_shared_name(&name.to_string_lossy()));
        if !of_an_app || files::is_protected(folder) || std::fs::remove_dir(folder).is_err() {
            return;
        }
    }
}

/// Copies of what one removal takes away from the system, in a folder of their own.
pub(crate) struct Backup {
    root: PathBuf,
    pub folder: Option<PathBuf>,
    saved: HashSet<RegPath>,
    files: usize,
}

impl Default for Backup {
    fn default() -> Self {
        Self::new(env::app_dir().join("Backups"))
    }
}

/// A folder for the backups of now. Two removals can start in the same second.
fn create_folder(root: &Path) -> io::Result<PathBuf> {
    std::fs::create_dir_all(root)?;
    let now = unsafe { GetLocalTime() };
    let name = format!(
        "{:04}-{:02}-{:02} {:02}.{:02}.{:02}",
        now.wYear, now.wMonth, now.wDay, now.wHour, now.wMinute, now.wSecond
    );
    let mut number = 1;
    loop {
        let folder = match number {
            1 => root.join(&name),
            number => root.join(format!("{name} ({number})")),
        };
        match std::fs::create_dir(&folder) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
            result => return result.map(|()| folder),
        }
    }
}

impl Backup {
    pub fn new(root: PathBuf) -> Self {
        Self { root, folder: None, saved: HashSet::new(), files: 0 }
    }

    /// Exports a registry key.
    pub fn save(&mut self, path: &RegPath) -> io::Result<()> {
        if !self.saved.contains(path) {
            path.export(&self.file(path.leaf(), "reg")?)?;
            self.saved.insert(path.clone());
        }
        Ok(())
    }

    /// Keeps the definition of a scheduled task, which Task Scheduler can import.
    pub fn save_task(&mut self, path: &str, definition: &str) -> io::Result<()> {
        let name = path.rsplit('\\').next().unwrap_or(path);
        let data = std::iter::once('\u{feff}')
            .chain(definition.chars())
            .collect::<String>()
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>();
        std::fs::write(self.file(name, "xml")?, data)
    }

    /// A new file for a copy of something.
    fn file(&mut self, name: &str, extension: &str) -> io::Result<PathBuf> {
        let folder = match &self.folder {
            Some(folder) => folder.clone(),
            None => self.folder.insert(create_folder(&self.root)?).clone(),
        };
        self.files += 1;
        let name = name
            .chars()
            .map(|c| if c.is_alphanumeric() || " .-_".contains(c) { c } else { '_' })
            .take(60)
            .collect::<String>();
        Ok(folder.join(format!("{:03} {name}.{extension}", self.files)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_folders_left_empty_go_with_the_last_item() {
        let root = std::env::temp_dir().join(format!("cleanest-parents-{}", std::process::id()));
        for folder in [r"Contoso\Tools\Paint", r"Fabrikam\Music", r"Microsoft\Paint"] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        std::fs::write(root.join(r"Fabrikam\notes.txt"), "x").unwrap();
        for folder in [r"Contoso\Tools\Paint", r"Fabrikam\Music", r"Microsoft\Paint"] {
            let path = root.join(folder);
            std::fs::remove_dir(&path).unwrap();
            remove_empty_parents(&path, std::slice::from_ref(&root));
        }
        let left = ["Contoso", "Fabrikam", "Microsoft"].map(|name| root.join(name).exists());
        // Without a known root around it, nothing is removed.
        remove_empty_parents(&root.join(r"Microsoft\Paint"), &[]);
        let kept = root.join("Microsoft").exists();
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!((left, kept), ([false, true, true], true));
    }
}
