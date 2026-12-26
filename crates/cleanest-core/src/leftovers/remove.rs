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
fn remove_empty_parents(path: &Path, roots: &[PathBuf]) {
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

/// Registry exports of one removal, in a folder of their own.
#[derive(Default)]
struct Backup {
    folder: Option<PathBuf>,
    saved: HashSet<RegPath>,
}

impl Backup {
    fn save(&mut self, path: &RegPath) -> io::Result<()> {
        if self.saved.contains(path) {
            return Ok(());
        }
        let folder = match &self.folder {
            Some(folder) => folder.clone(),
            None => {
                let now = unsafe { GetLocalTime() };
                let folder = env::app_dir().join("Backups").join(format!(
                    "{:04}-{:02}-{:02} {:02}.{:02}.{:02}",
                    now.wYear, now.wMonth, now.wDay, now.wHour, now.wMinute, now.wSecond
                ));
                std::fs::create_dir_all(&folder)?;
                self.folder.insert(folder).clone()
            }
        };
        let name = path
            .leaf()
            .chars()
            .map(|c| if c.is_alphanumeric() || " .-_".contains(c) { c } else { '_' })
            .take(60)
            .collect::<String>();
        path.export(&folder.join(format!("{:03} {name}.reg", self.saved.len() + 1)))?;
        self.saved.insert(path.clone());
        Ok(())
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
