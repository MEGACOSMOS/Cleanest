use super::{Leftover, Target, registry};
use crate::platform::reg::RegPath;
use crate::platform::{env, files, shell};
use std::collections::HashSet;
use std::io;
use std::path::PathBuf;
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
