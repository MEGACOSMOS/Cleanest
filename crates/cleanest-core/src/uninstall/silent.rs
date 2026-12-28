//! Asking uninstallers to be silent.
//!
//! Almost all of them are built with a few tools, and most of those tools give their uninstallers
//! a switch to run without windows.

use crate::Installer;
use crate::command::{self, Command};
use crate::platform::files;
use std::io::Read;
use std::path::Path;

/// Recognizes the tool that built an uninstaller by its command and by what it says inside.
pub fn classify(command: &Command) -> Installer {
    let name = command.file_name();
    let args = command.args.to_ascii_lowercase();
    let program = files::key(&command.program);
    if name.starts_with("unins") && name[5..].starts_with(|c: char| c.is_ascii_digit()) {
        Installer::Inno
    } else if name == "update.exe" && args.contains("--uninstall") {
        Installer::Squirrel
    } else if program.contains(r"\installshield installation information\")
        || args.contains("-runfromtemp")
    {
        Installer::InstallShield
    } else if name == "setup.exe" && program.contains(r"\application\") && args.contains("--uninstall")
    {
        Installer::Chromium
    } else if name == "rundll32.exe" && args.contains("nvi2.dll") {
        Installer::Nvidia
    } else if matches!(name.as_str(), "winget" | "winget.exe") {
        Installer::WinGet
    } else if is_nsis(&command.program) {
        Installer::Nsis
    } else if name == "uninstall.exe" && is_bitrock(&command.program) {
        Installer::BitRock
    } else {
        Installer::Unknown
    }
}

/// NSIS names itself in the manifest embedded in every uninstaller it builds.
fn is_nsis(path: &Path) -> bool {
    mentions(path, 1024 * 1024, &[b"Nullsoft.NSIS", b"NullsoftInst"])
}

/// InstallBuilder, formerly BitRock, names itself in the runtime at the start of the program.
fn is_bitrock(path: &Path) -> bool {
    mentions(path, 4 * 1024 * 1024, &[b"BitRock"])
}

/// Whether the first `limit` bytes of a file contain any of the markers.
fn mentions(path: &Path, limit: u64, markers: &[&[u8]]) -> bool {
    let mut head = Vec::new();
    std::fs::File::open(path)
        .and_then(|file| file.take(limit).read_to_end(&mut head))
        .is_ok()
        && markers
            .iter()
            .any(|marker| head.windows(marker.len()).any(|window| window == *marker))
}

/// The same command with the documented silent switches of its technology, if there are any.
pub fn silent(installer: Installer, command: &Command) -> Option<Command> {
    let switches: &[&str] = match installer {
        Installer::Inno => &["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"],
        Installer::Nsis => &["/S"],
        Installer::WixBundle => &["/uninstall", "/quiet", "/norestart"],
        Installer::Squirrel => &["-s"],
        Installer::BitRock => &["--mode unattended"],
        Installer::Chromium => &["--force-uninstall"],
        // The second one keeps it from asking to restart.
        Installer::Nvidia => &["-silent", "-n"],
        Installer::WinGet => &[
            "--silent",
            "--disable-interactivity",
            "--accept-source-agreements",
        ],
        Installer::Unknown => return known(command),
        _ => return None,
    };
    Some(command::with_switches(command, switches))
}

/// The silent switches of single programs with an uninstaller of their own. Only those that
/// are documented or were read in the uninstaller itself: with a wrong guess, a wizard opens
/// after the user was told that none would.
fn known(command: &Command) -> Option<Command> {
    let program = files::key(&command.program);
    let args = command.args.to_ascii_lowercase();
    let switches: &[&str] = if program.contains(r"\google\drive file stream\") {
        &["--silent", "--force_stop"]
    } else if program.ends_with(r"\winrar\uninstall.exe") {
        &["/S"]
    } else if program.ends_with(r"\rustup.exe") && args == "self uninstall" {
        &["-y"]
    } else if command.file_name().starts_with("dpinst") && args.starts_with("/u ") {
        &["/q"]
    } else if args.contains(r"\.bun\uninstall.ps1") {
        // Without this switch the script never stops to wait for a key.
        return Some(Command::new(
            command.program.clone(),
            command.args.replace(" -PauseOnError", ""),
        ));
    } else {
        return None;
    };
    Some(command::with_switches(command, switches))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installers_are_recognized_by_command() {
        let inno = Command::new(r"C:\App\unins000.exe", "");
        assert_eq!(classify(&inno), Installer::Inno);
        assert_eq!(
            silent(Installer::Inno, &inno).unwrap().args,
            "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART"
        );
        let squirrel = Command::new(r"C:\App\Update.exe", "--uninstall");
        assert_eq!(classify(&squirrel), Installer::Squirrel);
        let chrome = Command::new(
            r"C:\Google\Chrome\Application\1.2\Installer\setup.exe",
            "--uninstall --system-level",
        );
        assert_eq!(classify(&chrome), Installer::Chromium);
        assert_eq!(
            silent(Installer::Chromium, &chrome).unwrap().args,
            "--uninstall --system-level --force-uninstall"
        );
        let nvidia = Command::new(
            r"C:\WINDOWS\SysWOW64\RunDll32.EXE",
            r#""C:\NVI2.DLL",UninstallPackage Display.Driver"#,
        );
        assert_eq!(classify(&nvidia), Installer::Nvidia);
        assert_eq!(
            silent(Installer::Nvidia, &nvidia).unwrap().args,
            r#""C:\NVI2.DLL",UninstallPackage Display.Driver -silent -n"#
        );
        let bun = Command::new("powershell", r#"-c "& 'C:\U\.bun\uninstall.ps1' -PauseOnError" -x"#);
        assert_eq!(
            silent(classify(&bun), &bun).unwrap().args,
            r#"-c "& 'C:\U\.bun\uninstall.ps1'" -x"#
        );
        let other = Command::new(r"C:\App\uninstall.exe", "");
        assert_eq!(classify(&other), Installer::Unknown);
        assert_eq!(silent(Installer::Unknown, &other), None);
    }
}
