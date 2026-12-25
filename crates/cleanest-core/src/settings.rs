use crate::platform::env;
use serde::{Deserialize, Serialize};
use std::io;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    System,
    Portuguese,
    English,
}

/// User preferences. Unknown or missing fields fall back to their defaults, so old and new
/// versions can read each other's files.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    pub language: Language,
    /// Ask for administrator rights once, when starting, and never again.
    pub elevate: bool,
    pub quiet: bool,
    pub parallel: usize,
    pub restore_point: bool,
    pub recycle: bool,
    pub find_leftovers: bool,
    pub show_system: bool,
    pub show_updates: bool,
    pub show_store: bool,
    pub show_portable: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            language: Language::System,
            elevate: true,
            quiet: true,
            parallel: 2,
            restore_point: false,
            recycle: true,
            find_leftovers: true,
            show_system: false,
            show_updates: false,
            show_store: true,
            show_portable: true,
        }
    }
}

impl Settings {
    fn file() -> PathBuf {
        env::app_dir().join("settings.json")
    }

    pub fn load() -> Self {
        std::fs::read(Self::file())
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> io::Result<()> {
        let file = Self::file();
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(file, serde_json::to_vec_pretty(self)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_files_keep_defaults() {
        let settings: Settings =
            serde_json::from_str(r#"{"theme":"dark","quiet":false,"future":1}"#).unwrap();
        assert_eq!(settings.theme, Theme::Dark);
        assert!(!settings.quiet);
        assert!(settings.recycle && settings.elevate);
    }
}
