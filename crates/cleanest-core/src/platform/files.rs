use super::{env, wide};
use crate::Cancel;
use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, MOVEFILE_DELAY_UNTIL_REBOOT, MoveFileExW,
    VerQueryValueW,
};
use windows::core::PCWSTR;

const REPARSE_POINT: u32 = 0x400;

/// Lowercase form for comparisons, without a trailing separator.
pub fn key(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

/// Whether `path` is `parent` or is inside it. Compares whole components.
pub fn is_within(path: &Path, parent: &Path) -> bool {
    let (path, parent) = (key(path), key(parent));
    !parent.is_empty()
        && path
            .strip_prefix(&parent)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('\\'))
}

pub fn is_link(metadata: &fs::Metadata) -> bool {
    metadata.file_attributes() & REPARSE_POINT != 0
}

/// Totals a folder without following links. Returns `None` when cancelled.
pub fn folder_size(path: &Path, cancel: &Cancel) -> Option<u64> {
    let mut total = 0;
    let mut pending = vec![path.to_path_buf()];
    while let Some(folder) = pending.pop() {
        if cancel.is_cancelled() {
            return None;
        }
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if is_link(&metadata) {
                continue;
            }
            if metadata.is_dir() {
                pending.push(entry.path());
            } else {
                total += metadata.len();
            }
        }
    }
    Some(total)
}

pub fn subfolders(path: &Path) -> Vec<PathBuf> {
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| {
            entry
                .metadata()
                .is_ok_and(|metadata| metadata.is_dir() && !is_link(&metadata))
        })
        .map(|entry| entry.path())
        .collect()
}

/// Files with one of the extensions, down to `depth` levels of subfolders.
pub fn find_files(path: &Path, extensions: &[&str], depth: usize, limit: usize) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![(path.to_path_buf(), 0)];
    while let Some((folder, level)) = pending.pop() {
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            let path = entry.path();
            if metadata.is_dir() {
                if level < depth && !is_link(&metadata) {
                    pending.push((path, level + 1));
                }
            } else if path.extension().is_some_and(|extension| {
                extensions
                    .iter()
                    .any(|wanted| extension.eq_ignore_ascii_case(wanted))
            }) {
                found.push(path);
                if found.len() >= limit {
                    return found;
                }
            }
        }
    }
    found
}

/// Folders shared by many applications, or owned by Windows, in lowercase.
const SHARED_NAMES: &[&str] = &[
    "common files", "microsoft", "windows", "windowsapps", "modifiablewindowsapps", "packages",
    "package cache", "temp", "programs", "internet explorer", "windows defender",
    "windows defender advanced threat protection", "windows mail", "windows media player",
    "windows nt", "windows photo viewer", "windows portable devices", "windows security",
    "windows sidebar", "windowspowershell", "reference assemblies", "msbuild", "dotnet",
    "microsoft.net", "history", "temporary internet files", "application data", "desktop",
    "documents", "start menu", "templates", "ssh", "usoshared", "usoprivate", "regid.1991-06.com.microsoft",
    "softwaredistribution", "connecteddevicesplatform", "crashdumps", "d3dscache", "comms",
    "virtualstore", "identities", "microsoft help", "installshield installation information",
    "common", "uninstall information", "microsoft shared", "system", "services", "publishers",
    "diagnostics", "inethistory", "peerdistrepub", "placeholdertilelogofolder", "wercrashdumps",
    "shimgen",
    // In the Start menu.
    "startup", "accessories", "accessibility", "administrative tools", "system tools",
    "maintenance", "windows powershell",
];

/// Whether a folder must never be offered for removal, whatever else points at it.
///
/// This is the last line of defence, so it is also checked right before deleting.
pub fn is_protected(path: &Path) -> bool {
    let normal = path
        .components()
        .filter(|component| matches!(component, Component::Normal(_)))
        .count();
    if !path.is_absolute()
        || normal < 2
        || path
            .components()
            .any(|component| matches!(component, Component::ParentDir | Component::CurDir))
    {
        return true;
    }
    if is_within(path, &env::windows_dir()) {
        return true;
    }
    let mut roots = env::leftover_roots();
    roots.extend(env::shortcut_roots());
    roots.extend(["USERPROFILE", "PUBLIC", "OneDrive"].into_iter().filter_map(env::var));
    if let Some(profile) = env::var("USERPROFILE") {
        roots.extend(
            [
                "Documents", "Downloads", "Pictures", "Music", "Videos", "Desktop", "Saved Games",
                "Favorites", "Contacts", "Links", "Searches", "AppData",
            ]
            .map(|name| profile.join(name)),
        );
    }
    // Neither a root itself nor anything that contains one.
    if roots.iter().any(|root| is_within(root, path)) {
        return true;
    }
    // A shared folder directly inside a root.
    path.parent().is_some_and(|parent| {
        roots.iter().any(|root| key(root) == key(parent))
            && path
                .file_name()
                .is_some_and(|name| is_shared_name(&name.to_string_lossy()))
    })
}

pub fn is_shared_name(name: &str) -> bool {
    let name = name.to_lowercase();
    // Microsoft's own products are serviced by Windows in ways the registry does not show.
    SHARED_NAMES.contains(&name.as_str()) || name.starts_with("microsoft ")
}

/// Whether a folder holds nothing but other folders. One that cannot be read may hold anything.
pub fn has_no_files(path: &Path) -> bool {
    let mut pending = vec![path.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let Ok(entries) = fs::read_dir(&folder) else {
            return false;
        };
        for entry in entries {
            match entry.and_then(|entry| Ok((entry.path(), entry.metadata()?))) {
                Ok((path, metadata)) if metadata.is_dir() && !is_link(&metadata) => {
                    pending.push(path);
                }
                _ => return false,
            }
        }
    }
    true
}

/// Has Windows remove a file, or a folder that is empty by then, the next time it starts. It takes
/// administrator rights, and is meant for programs that are still running.
pub fn delete_on_restart(path: &Path) -> windows::core::Result<()> {
    let path = wide(path);
    unsafe { MoveFileExW(PCWSTR(path.as_ptr()), None, MOVEFILE_DELAY_UNTIL_REBOOT) }
}

fn modified_within(metadata: &fs::Metadata, limit: Duration) -> bool {
    metadata
        .modified()
        .is_ok_and(|time| time.elapsed().map_or(true, |age| age < limit))
}

/// Whether something was put in or taken out of the folder itself within `limit`.
pub fn was_modified_within(path: &Path, limit: Duration) -> bool {
    path.metadata()
        .map_or(true, |metadata| modified_within(&metadata, limit))
}

/// Whether anything in a folder changed within `limit`, as in a download still under way.
pub fn changed_within(path: &Path, limit: Duration) -> bool {
    let mut pending = vec![path.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let Ok(entries) = fs::read_dir(&folder) else {
            // What cannot be read cannot be judged.
            return true;
        };
        for entry in entries.flatten() {
            let Ok(metadata) = entry.metadata() else {
                return true;
            };
            if modified_within(&metadata, limit) {
                return true;
            }
            if metadata.is_dir() && !is_link(&metadata) {
                pending.push(entry.path());
            }
        }
    }
    false
}

/// Text from an executable's version resource.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct VersionInfo {
    pub product: String,
    pub description: String,
    pub company: String,
    pub version: String,
}

pub fn version_info(path: &Path) -> Option<VersionInfo> {
    let name = wide(path);
    let name = PCWSTR(name.as_ptr());
    let size = unsafe { GetFileVersionInfoSizeW(name, None) };
    if size == 0 {
        return None;
    }
    let mut data = vec![0_u8; size as usize];
    unsafe { GetFileVersionInfoW(name, None, size, data.as_mut_ptr().cast()) }.ok()?;

    let query = |block: &str| -> Option<(*const u16, u32)> {
        let block = wide(block);
        let mut value = std::ptr::null_mut();
        let mut length = 0;
        unsafe {
            VerQueryValueW(
                data.as_ptr().cast(),
                PCWSTR(block.as_ptr()),
                &mut value,
                &mut length,
            )
        }
        .as_bool()
        .then_some((value.cast_const().cast::<u16>(), length))
        .filter(|(value, length)| !value.is_null() && *length > 0)
    };
    // The length is in bytes for the translation table and in characters for strings.
    let (language, codepage) = query(r"\VarFileInfo\Translation")
        .filter(|(_, length)| *length >= 4)
        .map_or((0x0409, 0x04b0), |(value, _)| unsafe {
            (value.read_unaligned(), value.add(1).read_unaligned())
        });
    let text = |field: &str| {
        query(&format!(
            r"\StringFileInfo\{language:04x}{codepage:04x}\{field}"
        ))
        .map(|(value, length)| {
            super::from_wide(unsafe { std::slice::from_raw_parts(value, length as usize) })
                .trim()
                .to_string()
        })
        .unwrap_or_default()
    };
    Some(VersionInfo {
        product: text("ProductName"),
        description: text("FileDescription"),
        company: text("CompanyName"),
        version: text("ProductVersion"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn containment_compares_components() {
        assert!(is_within(Path::new(r"C:\Apps\One\bin"), Path::new(r"c:\apps\one\")));
        assert!(is_within(Path::new(r"C:\Apps\One"), Path::new(r"C:\Apps\One")));
        assert!(!is_within(Path::new(r"C:\Apps\OneTwo"), Path::new(r"C:\Apps\One")));
        assert!(!is_within(Path::new(r"C:\Apps"), Path::new("")));
    }

    #[test]
    fn important_folders_are_protected() {
        let profile = env::var("USERPROFILE").unwrap();
        let program_files = env::var("ProgramFiles").unwrap();
        for path in [
            PathBuf::from(r"C:\"),
            PathBuf::from(r"D:\Games"),
            PathBuf::from("relative"),
            env::windows_dir().join("System32"),
            program_files.clone(),
            program_files.join("Common Files"),
            program_files.join(r"App\..\..\Windows"),
            profile.clone(),
            profile.join("Documents"),
            profile.join("AppData"),
            profile.join(r"AppData\Local"),
            profile.join(r"AppData\Local\Microsoft"),
            profile.join(r"AppData\Roaming\Microsoft"),
            profile.join(r"AppData\Local\Temp"),
            profile.join(r"AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Startup"),
        ] {
            assert!(is_protected(&path), "{} must be protected", path.display());
        }
        for path in [
            program_files.join("Contoso Paint"),
            profile.join(r"AppData\Local\Contoso Paint"),
            PathBuf::from(r"D:\Games\Some Game"),
        ] {
            assert!(!is_protected(&path), "{} must be removable", path.display());
        }
    }

    #[test]
    fn version_resource_of_a_system_file() {
        let info = version_info(&env::windows_dir().join("explorer.exe")).unwrap();
        assert!(info.company.contains("Microsoft"));
        assert!(!info.version.is_empty());
    }
}
