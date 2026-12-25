use std::path::PathBuf;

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

/// Folders that hold shortcuts.
pub fn shortcut_roots() -> Vec<PathBuf> {
    existing([
        var("APPDATA").map(|path| path.join(r"Microsoft\Windows\Start Menu\Programs")),
        var("ProgramData").map(|path| path.join(r"Microsoft\Windows\Start Menu\Programs")),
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
