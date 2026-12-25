//! Parsing and building uninstall commands.
//!
//! `UninstallString` has no reliable format: paths may be unquoted and contain spaces, use
//! environment variables, or omit the extension.

use crate::platform::env;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct Command {
    pub program: PathBuf,
    /// Raw arguments, passed on verbatim. Uninstallers parse them in incompatible ways, so
    /// splitting and re-quoting them would break some.
    pub args: String,
}

impl Command {
    pub fn new(program: impl Into<PathBuf>, args: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            args: args.into(),
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::parse_with(&env::expand(text), |path| path.is_file())
    }

    /// Parses `text`, using `exists` to settle where an unquoted path with spaces ends.
    pub fn parse_with(text: &str, exists: impl Fn(&Path) -> bool) -> Option<Self> {
        let text = text.trim();
        if let Some(rest) = text.strip_prefix('"') {
            let (program, args) = rest.split_once('"')?;
            let program = program.trim();
            return (!program.is_empty()).then(|| Self::new(program, args.trim()));
        }
        if text.is_empty() {
            return None;
        }

        let breaks = text
            .char_indices()
            .filter(|(_, c)| c.is_whitespace())
            .map(|(index, _)| index)
            .chain([text.len()])
            .collect::<Vec<_>>();
        if is_absolute(text) {
            for &end in &breaks {
                if exists(Path::new(&text[..end])) {
                    return Some(Self::new(&text[..end], text[end..].trim()));
                }
            }
        }
        // Nothing on disk to go by, so end at the first word that looks like a program.
        let end = breaks
            .iter()
            .copied()
            .find(|&end| {
                let head = text[..end].to_ascii_lowercase();
                [".exe", ".bat", ".cmd", ".msi", ".com"]
                    .iter()
                    .any(|extension| head.ends_with(extension))
            })
            .unwrap_or(breaks[0]);
        Some(Self::new(&text[..end], text[end..].trim()))
    }

    pub fn file_name(&self) -> String {
        self.program
            .file_name()
            .map(|name| name.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default()
    }

    pub fn is_msiexec(&self) -> bool {
        matches!(self.file_name().as_str(), "msiexec.exe" | "msiexec")
    }

    /// Whether the program is an absolute path to a file that no longer exists.
    pub fn is_missing(&self) -> bool {
        self.program.is_absolute() && !self.program.exists()
    }

    pub fn display(&self) -> String {
        let program = self.program.display().to_string();
        let program = if program.contains(' ') {
            format!("\"{program}\"")
        } else {
            program
        };
        if self.args.is_empty() {
            program
        } else {
            format!("{program} {}", self.args)
        }
    }
}

fn is_absolute(text: &str) -> bool {
    let bytes = text.as_bytes();
    (bytes.len() > 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic())
        || text.starts_with(r"\\")
}

/// Finds a `{xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx}` product code.
pub fn find_guid(text: &str) -> Option<&str> {
    text.match_indices('{').find_map(|(start, _)| {
        let guid = text.get(start..start + 38)?;
        is_guid(guid).then_some(guid)
    })
}

pub fn is_guid(text: &str) -> bool {
    text.len() == 38
        && text.bytes().enumerate().all(|(index, byte)| match index {
            0 => byte == b'{',
            37 => byte == b'}',
            9 | 14 | 19 | 24 => byte == b'-',
            _ => byte.is_ascii_hexdigit(),
        })
}

pub fn msi(product: &str, quiet: bool) -> Command {
    Command::new(
        "msiexec.exe",
        if quiet {
            format!("/x{product} /qn /norestart")
        } else {
            format!("/x{product} /norestart")
        },
    )
}

/// Appends each switch that is not already there, ignoring case.
pub fn with_switches(command: &Command, switches: &[&str]) -> Command {
    let mut args = command.args.clone();
    for switch in switches {
        let present = args
            .split_whitespace()
            .any(|arg| arg.eq_ignore_ascii_case(switch));
        if !present {
            if !args.is_empty() {
                args.push(' ');
            }
            args.push_str(switch);
        }
    }
    Command::new(command.program.clone(), args)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str, existing: &[&str]) -> Command {
        Command::parse_with(text, |path| {
            existing.iter().any(|known| Path::new(known) == path)
        })
        .unwrap()
    }

    #[test]
    fn quoted_program() {
        let command = parse(r#""C:\Program Files\App\unins000.exe" /SILENT"#, &[]);
        assert_eq!(
            command,
            Command::new(r"C:\Program Files\App\unins000.exe", "/SILENT")
        );
    }

    #[test]
    fn unquoted_program_with_spaces() {
        let expected = Command::new(r"C:\Program Files\My App\un.exe", "/S _?=C:\\x");
        let text = r"C:\Program Files\My App\un.exe /S _?=C:\x";
        assert_eq!(parse(text, &[r"C:\Program Files\My App\un.exe"]), expected);
        assert_eq!(parse(text, &[]), expected);
    }

    #[test]
    fn bare_program_and_empty_text() {
        assert_eq!(
            parse("MsiExec.exe /X{0}", &[]),
            Command::new("MsiExec.exe", "/X{0}")
        );
        assert!(Command::parse_with("  ", |_| false).is_none());
        assert!(Command::parse_with("\"\" /x", |_| false).is_none());
    }

    #[test]
    fn guids() {
        let guid = "{90160000-008C-0000-1000-0000000FF1CE}";
        assert_eq!(find_guid(&format!("MsiExec.exe /I{guid}")), Some(guid));
        assert_eq!(find_guid("MsiExec.exe /I{not-a-guid}"), None);
        assert_eq!(find_guid("{é"), None);
    }

    #[test]
    fn switches_are_not_repeated() {
        let command = Command::new("u.exe", "/verysilent");
        assert_eq!(
            with_switches(&command, &["/VERYSILENT", "/NORESTART"]).args,
            "/verysilent /NORESTART"
        );
    }
}
