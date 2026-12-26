use std::path::PathBuf;

const START_MENU: &str = r"Microsoft\Windows\Start Menu\Programs";

pub fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// Expands `%NAME%` references and leaves unknown ones as they are.
pub fn expand(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        result.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let expanded = after.find('%').and_then(|end| {
            let value = std::env::var(&after[..end]).ok()?;
            Some((value, &after[end + 1..]))
        });
        if let Some((value, tail)) = expanded {
            result.push_str(&value);
            rest = tail;
        } else {
            result.push('%');
            rest = after;
        }
    }
    result.push_str(rest);
    result
}

fn existing(paths: impl IntoIterator<Item = Option<PathBuf>>) -> Vec<PathBuf> {
    let mut result = Vec::<PathBuf>::new();
    for path in paths.into_iter().flatten() {
        if path.is_dir() && !result.contains(&path) {
            result.push(path);
        }
    }
    result
}

/// Folders applications install into.
pub fn program_roots() -> Vec<PathBuf> {
    existing([
        var("ProgramW6432"),
        var("ProgramFiles"),
        var("ProgramFiles(x86)"),
        var("LOCALAPPDATA").map(|path| path.join("Programs")),
    ])
}

/// Folders applications keep their data in.
pub fn data_roots() -> Vec<PathBuf> {
    existing([
        var("APPDATA"),
        var("LOCALAPPDATA"),
        var("USERPROFILE").map(|path| path.join(r"AppData\LocalLow")),
        var("ProgramData"),
    ])
}

/// Folders applications share files through.
pub fn common_roots() -> Vec<PathBuf> {
    existing([
        var("CommonProgramW6432"),
        var("CommonProgramFiles"),
        var("CommonProgramFiles(x86)"),
    ])
}

/// Every place where applications make folders of their own.
pub fn leftover_roots() -> Vec<PathBuf> {
    let mut roots = data_roots();
    roots.extend(program_roots());
    roots.extend(common_roots());
    roots.extend(var("LOCALAPPDATA").map(|path| path.join("Temp")));
    roots.extend(start_menu_roots());
    roots
}

pub fn start_menu_roots() -> Vec<PathBuf> {
    existing([
        var("APPDATA").map(|path| path.join(START_MENU)),
        var("ProgramData").map(|path| path.join(START_MENU)),
    ])
}

/// Folders that hold shortcuts.
pub fn shortcut_roots() -> Vec<PathBuf> {
    existing([
        var("APPDATA").map(|path| path.join(START_MENU)),
        var("ProgramData").map(|path| path.join(START_MENU)),
        var("USERPROFILE").map(|path| path.join("Desktop")),
        var("OneDrive").map(|path| path.join("Desktop")),
        var("PUBLIC").map(|path| path.join("Desktop")),
        var("APPDATA").map(|path| {
            path.join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar")
        }),
    ])
}

/// The language Windows is displayed in, such as `pt-PT`.
pub fn ui_language() -> String {
    let mut buffer = [0_u16; 85];
    let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    unsafe {
        windows::Win32::Globalization::LCIDToLocaleName(u32::from(id), Some(&mut buffer), 0);
    }
    super::from_wide(&buffer).to_lowercase()
}

pub fn windows_dir() -> PathBuf {
    var("SystemRoot").unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
}

/// A folder as Windows knows it. Unlike environment variables, programs of the user cannot change
/// it, which matters to one that runs as administrator.
fn known_folder(id: &windows::core::GUID) -> windows::core::Result<PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{KF_FLAG_DEFAULT, SHGetKnownFolderPath};
    unsafe {
        let text = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None)?;
        let path = String::from_utf16_lossy(text.as_wide());
        CoTaskMemFree(Some(text.as_ptr().cast()));
        Ok(PathBuf::from(path))
    }
}

pub fn program_files() -> windows::core::Result<PathBuf> {
    known_folder(&windows::Win32::UI::Shell::FOLDERID_ProgramFiles)
}

pub fn local_app_data() -> windows::core::Result<PathBuf> {
    known_folder(&windows::Win32::UI::Shell::FOLDERID_LocalAppData)
}

/// The Start menu folder of the current user.
pub fn user_programs() -> windows::core::Result<PathBuf> {
    known_folder(&windows::Win32::UI::Shell::FOLDERID_Programs)
}

/// The Start menu folder of all users.
pub fn common_programs() -> windows::core::Result<PathBuf> {
    known_folder(&windows::Win32::UI::Shell::FOLDERID_CommonPrograms)
}

/// Where Cleanest keeps its settings and registry backups.
pub fn app_dir() -> PathBuf {
    var("CLEANEST_HOME").unwrap_or_else(|| {
        var("LOCALAPPDATA")
            .unwrap_or_else(std::env::temp_dir)
            .join("Cleanest")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expansion() {
        let windows = std::env::var("SystemRoot").unwrap();
        assert_eq!(expand(r"%SystemRoot%\a"), format!(r"{windows}\a"));
        assert_eq!(expand("100% %no_such_name% ok"), "100% %no_such_name% ok");
    }
}
