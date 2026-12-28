use crate::command::Command;
use crate::platform::reg::RegPath;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;

/// Where an application was discovered.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Desktop,
    Store,
    Steam,
    Scoop,
    Chocolatey,
    /// Found on disk, but not registered with Windows.
    Portable,
}

/// The technology behind the uninstaller. It decides how to run it silently.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Installer {
    Msi,
    Inno,
    Nsis,
    InstallShield,
    WixBundle,
    Squirrel,
    BitRock,
    Chromium,
    Nvidia,
    WinGet,
    Msix,
    Steam,
    Scoop,
    Chocolatey,
    /// No uninstaller: removing the application means recycling its folder.
    Folder,
    Unknown,
}

impl Installer {
    pub fn label(self) -> &'static str {
        match self {
            Self::Msi => "Windows Installer",
            Self::Inno => "Inno Setup",
            Self::Nsis => "NSIS",
            Self::InstallShield => "InstallShield",
            Self::WixBundle => "WiX Bundle",
            Self::Squirrel => "Squirrel",
            Self::BitRock => "InstallBuilder",
            Self::Chromium => "Chromium",
            Self::Nvidia => "NVIDIA",
            Self::WinGet => "WinGet",
            Self::Msix => "MSIX",
            Self::Steam => "Steam",
            Self::Scoop => "Scoop",
            Self::Chocolatey => "Chocolatey",
            Self::Folder => "-",
            Self::Unknown => "EXE",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    User,
    Machine,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Date {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl Date {
    pub fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        ((1980..=2200).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day))
            .then_some(Self { year, month, day })
    }

    /// Parses the `yyyymmdd` form the Windows Installer writes to `InstallDate`.
    pub fn parse_compact(text: &str) -> Option<Self> {
        let text = text.trim();
        if text.len() != 8 || !text.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        Self::new(
            text[..4].parse().ok()?,
            text[4..6].parse().ok()?,
            text[6..].parse().ok()?,
        )
    }

    pub fn from_unix(seconds: i64) -> Option<Self> {
        // Civil-from-days, over 400-year eras that start on 1 March.
        let days = seconds.div_euclid(86_400) + 719_468;
        let era = days.div_euclid(146_097);
        let day_of_era = days.rem_euclid(146_097);
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * shifted + 2) / 5 + 1;
        let month = if shifted < 10 { shifted + 3 } else { shifted - 9 };
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        Self::new(
            u16::try_from(year).ok()?,
            u8::try_from(month).ok()?,
            u8::try_from(day).ok()?,
        )
    }

    /// Converts a Win32 `FILETIME` tick count.
    pub fn from_filetime(ticks: u64) -> Option<Self> {
        let seconds = i64::try_from(ticks / 10_000_000).ok()? - 11_644_473_600;
        (seconds > 0).then(|| Self::from_unix(seconds)).flatten()
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Where to load an application's icon from.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub enum IconRef {
    /// An image file that can be shown as is.
    Image(PathBuf),
    /// An icon resource in an executable, library or `.ico` file.
    Resource(PathBuf, i32),
}

/// An installed application, independent of how it was discovered.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct App {
    /// Stable across scans, so a selection survives a refresh or a restart as administrator.
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub source: Source,
    pub installer: Installer,
    pub scope: Scope,
    /// Bytes on disk, when known.
    pub size: Option<u64>,
    pub installed: Option<Date>,
    pub location: Option<PathBuf>,
    pub uninstall: Option<Command>,
    pub quiet: Option<Command>,
    pub icon: Option<IconRef>,
    pub website: Option<String>,
    pub registry: Option<RegPath>,
    /// A component Windows normally hides.
    pub system: bool,
    /// An update or hotfix rather than a standalone application.
    pub update: bool,
    /// The publisher marked it as not removable.
    pub protected: bool,
    /// It is registered, but its uninstaller no longer exists.
    pub broken: bool,
}

impl App {
    pub fn new(id: impl Into<String>, name: impl Into<String>, source: Source) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            publisher: String::new(),
            version: String::new(),
            source,
            installer: Installer::Unknown,
            scope: Scope::Machine,
            size: None,
            installed: None,
            location: None,
            uninstall: None,
            quiet: None,
            icon: None,
            website: None,
            registry: None,
            system: false,
            update: false,
            protected: false,
            broken: false,
        }
    }

    /// Whether it can be removed without its uninstaller showing any window.
    pub fn is_quiet(&self) -> bool {
        self.broken
            || self.quiet.is_some()
            || matches!(self.installer, Installer::Msix | Installer::Folder)
            || (self.installer == Installer::Steam && self.location.is_some())
    }

    /// Whether removing it changes machine-wide state, which needs administrator rights.
    pub fn needs_admin(&self) -> bool {
        self.scope == Scope::Machine
            && !matches!(
                self.installer,
                Installer::Msix | Installer::Steam | Installer::Scoop
            )
    }
}

/// Formats bytes the way File Explorer does, with the decimal separator the caller wants.
pub fn format_size(bytes: u64, decimal: char) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    let text = if unit == 0 || value >= 100.0 {
        format!("{value:.0}")
    } else if value >= 10.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    };
    format!("{} {}", text.replace('.', &decimal.to_string()), UNITS[unit])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_parse_and_convert() {
        assert_eq!(Date::parse_compact("20240229"), Date::new(2024, 2, 29));
        assert_eq!(Date::parse_compact("2024-2-9"), None);
        assert_eq!(Date::parse_compact("20241399"), None);
        assert_eq!(Date::from_unix(1_709_164_800), Date::new(2024, 2, 29));
        assert_eq!(Date::from_unix(1_735_689_599), Date::new(2024, 12, 31));
        assert_eq!(Date::from_filetime(0), None);
    }

    #[test]
    fn sizes_are_short() {
        assert_eq!(format_size(512, '.'), "512 B");
        assert_eq!(format_size(1536, ','), "1,50 KB");
        assert_eq!(format_size(50 * 1024 * 1024, '.'), "50.0 MB");
        assert_eq!(format_size(1010 * 1024 * 1024, '.'), "0.99 GB");
    }
}
