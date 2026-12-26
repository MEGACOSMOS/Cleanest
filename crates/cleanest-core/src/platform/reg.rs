use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::Path;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Registry::{HKEY, RegQueryInfoKeyW};
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE, OpenOptions, Result};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub enum Hive {
    User,
    Machine,
    /// The 32-bit view of the machine hive.
    Machine32,
}

/// A registry key location, without an open handle.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct RegPath {
    pub hive: Hive,
    pub path: String,
}

impl RegPath {
    pub fn new(hive: Hive, path: impl Into<String>) -> Self {
        Self {
            hive,
            path: path.into(),
        }
    }

    pub fn join(&self, name: &str) -> Self {
        Self::new(self.hive, format!(r"{}\{name}", self.path))
    }

    pub fn leaf(&self) -> &str {
        self.path.rsplit('\\').next().unwrap_or(&self.path)
    }

    pub fn parent(&self) -> Option<Self> {
        let (parent, _) = self.path.rsplit_once('\\')?;
        Some(Self::new(self.hive, parent))
    }

    pub fn depth(&self) -> usize {
        self.path.split('\\').filter(|part| !part.is_empty()).count()
    }

    /// Calls `open` with options for the right view of the registry.
    fn options(&self, open: impl FnOnce(&mut OpenOptions) -> Result<Key>) -> Result<Key> {
        let root = match self.hive {
            Hive::User => CURRENT_USER,
            Hive::Machine | Hive::Machine32 => LOCAL_MACHINE,
        };
        let mut options = root.options();
        match self.hive {
            Hive::User => {}
            Hive::Machine => {
                options.wow64_64();
            }
            Hive::Machine32 => {
                options.wow64_32();
            }
        }
        open(&mut options)
    }

    pub fn open(&self) -> Result<Key> {
        self.options(|options| options.read().open(&self.path))
    }

    pub fn open_write(&self) -> Result<Key> {
        self.options(|options| options.read().write().open(&self.path))
    }

    /// Opens the key to write to it, and makes it first if it is missing.
    pub fn create(&self) -> Result<Key> {
        self.options(|options| options.read().write().create().open(&self.path))
    }

    pub fn exists(&self) -> bool {
        self.open().is_ok()
    }

    pub fn keys(&self) -> Vec<String> {
        self.open()
            .and_then(|key| Ok(key.keys()?.collect()))
            .unwrap_or_default()
    }

    /// String values, with their names. Other types are skipped.
    pub fn strings(&self) -> Vec<(String, String)> {
        let Ok(key) = self.open() else {
            return Vec::new();
        };
        let Ok(values) = key.values() else {
            return Vec::new();
        };
        values
            .filter_map(|(name, value)| Some((name, String::try_from(value).ok()?)))
            .collect()
    }

    pub fn value_names(&self) -> Vec<String> {
        self.open()
            .and_then(|key| Ok(key.values()?.map(|(name, _)| name).collect()))
            .unwrap_or_default()
    }

    pub fn delete_tree(&self) -> Result<()> {
        let parent = self
            .parent()
            .ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_INVALIDARG))?;
        parent.open_write()?.remove_tree(self.leaf())
    }

    pub fn delete_value(&self, name: &str) -> Result<()> {
        self.open_write()?.remove_value(name)
    }

    /// Exports the key to a `.reg` file, so that removing it can be undone.
    pub fn export(&self, file: &Path) -> std::io::Result<()> {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let status = std::process::Command::new("reg.exe")
            .arg("export")
            // Spelled out, because the file keeps this path. An export from the 32-bit view would
            // not say so, and importing it would write to the 64-bit one.
            .arg(self.to_string())
            .arg(file)
            .args(["/y", "/reg:64"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(std::io::Error::other("reg export failed"))
        }
    }
}

impl fmt::Display for RegPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.hive {
            Hive::User => write!(f, r"HKCU\{}", self.path),
            Hive::Machine => write!(f, r"HKLM\{}", self.path),
            Hive::Machine32 => {
                let rest = self
                    .path
                    .get(..9)
                    .filter(|head| head.eq_ignore_ascii_case(r"SOFTWARE\"))
                    .map(|_| &self.path[9..]);
                match rest {
                    Some(rest) => write!(f, r"HKLM\SOFTWARE\WOW6432Node\{rest}"),
                    None => write!(f, r"HKLM\{}", self.path),
                }
            }
        }
    }
}

/// When the key was last written, as `FILETIME` ticks.
pub fn last_write(key: &Key) -> Option<u64> {
    let mut time = FILETIME::default();
    unsafe {
        RegQueryInfoKeyW(
            HKEY(key.as_raw()),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(&mut time),
        )
    }
    .ok()
    .ok()?;
    Some((u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_spells_out_redirection() {
        let path = RegPath::new(Hive::Machine32, r"SOFTWARE\Contoso");
        assert_eq!(path.to_string(), r"HKLM\SOFTWARE\WOW6432Node\Contoso");
        assert_eq!(path.leaf(), "Contoso");
        assert_eq!(path.parent().unwrap().path, "SOFTWARE");
        assert_eq!(path.depth(), 2);
    }

    #[test]
    fn exports_keep_the_redirected_path() {
        let path = RegPath::new(
            Hive::Machine32,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
        );
        let file = std::env::temp_dir().join(format!("cleanest-{}.reg", std::process::id()));
        path.export(&file).unwrap();
        let data = std::fs::read(&file).unwrap();
        std::fs::remove_file(&file).unwrap();
        let units = data
            .as_chunks()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect::<Vec<_>>();
        let text = String::from_utf16(&units).unwrap();
        assert!(text.contains(r"[HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Microsoft\"));
    }
}
