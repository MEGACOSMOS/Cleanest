use super::{from_wide, wide};
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile, STGM_READ,
};
use windows::Win32::UI::Shell::{
    FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT,
    FOF_WANTNUKEWARNING, IShellLinkW,
    SHFILEOPSTRUCTW, SHFileOperationW, ShellExecuteW, ShellLink,
};
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_OK, MB_YESNO, MessageBoxW,
    SMTO_ABORTIFHUNG, SW_SHOWNORMAL, SendMessageTimeoutW, WM_SETTINGCHANGE,
};
use windows::core::{Interface, PCWSTR, Result, w};

/// Moves a file or folder to the Recycle Bin, or deletes it for good, without any window.
pub fn delete(path: &Path, recycle: bool) -> std::io::Result<()> {
    // The API takes a list, so the path needs a second terminator.
    let mut from = wide(path);
    from.push(0);
    let mut flags = FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI;
    if recycle {
        // Windows deletes for good what does not fit in the Recycle Bin, so let it ask first.
        flags |= FOF_ALLOWUNDO | FOF_WANTNUKEWARNING;
    }
    let mut operation = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(from.as_ptr()),
        fFlags: flags.0 as u16,
        ..Default::default()
    };
    let code = unsafe { SHFileOperationW(&mut operation) };
    if code == 0 && !operation.fAnyOperationsAborted.as_bool() && !path.exists() {
        Ok(())
    } else if code == 5 || code == 0x78 {
        Err(std::io::ErrorKind::PermissionDenied.into())
    } else {
        Err(std::io::Error::other(format!("code {code:#x}")))
    }
}

/// The target of a `.lnk` file. COM must be initialized on the current thread.
pub fn shortcut_target(path: &Path) -> Option<PathBuf> {
    let name = wide(path);
    let mut buffer = [0_u16; 1024];
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        link.cast::<IPersistFile>()
            .ok()?
            .Load(PCWSTR(name.as_ptr()), STGM_READ)
            .ok()?;
        link.GetPath(&mut buffer, &mut WIN32_FIND_DATAW::default(), 0)
            .ok()?;
    }
    let target = from_wide(&buffer);
    (!target.is_empty()).then(|| PathBuf::from(target))
}

/// Creates a `.lnk` file. COM must be initialized on the current thread.
pub fn create_shortcut(path: &Path, target: &Path, description: &str) -> Result<()> {
    let (path, program, description) = (wide(path), wide(target), wide(description));
    let folder = wide(target.parent().unwrap_or(target));
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(PCWSTR(program.as_ptr()))?;
        link.SetWorkingDirectory(PCWSTR(folder.as_ptr()))?;
        link.SetDescription(PCWSTR(description.as_ptr()))?;
        link.cast::<IPersistFile>()?.Save(PCWSTR(path.as_ptr()), true)
    }
}

/// Tells open windows that the environment variables changed, so that new terminals have them.
pub fn announce_environment() {
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(w!("Environment").as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            1000,
            None,
        );
    }
}

fn open_with(file: PCWSTR, args: PCWSTR) {
    unsafe {
        ShellExecuteW(None, w!("open"), file, args, PCWSTR::null(), SW_SHOWNORMAL);
    }
}

/// Opens a folder in File Explorer, or a web page in the default browser.
pub fn open(target: impl AsRef<std::ffi::OsStr>) {
    if super::process::is_elevated() {
        // File Explorer passes it on to the desktop, which is not elevated. A browser started
        // from here would run as administrator.
        let args = wide(format!("\"{}\"", target.as_ref().to_string_lossy().replace('"', "")));
        open_with(w!("explorer.exe"), PCWSTR(args.as_ptr()));
    } else {
        let target = wide(target);
        open_with(PCWSTR(target.as_ptr()), PCWSTR::null());
    }
}

/// Shows a file or folder selected in File Explorer.
pub fn reveal(path: &Path) {
    let args = wide(format!("/select,\"{}\"", path.display()));
    open_with(w!("explorer.exe"), PCWSTR(args.as_ptr()));
}

/// Asks a question in a system message box, for when there is no window to show it in.
pub fn ask(title: &str, text: &str) -> bool {
    let (title, text) = (wide(title), wide(text));
    let style = MB_YESNO | MB_ICONINFORMATION;
    unsafe { MessageBoxW(None, PCWSTR(text.as_ptr()), PCWSTR(title.as_ptr()), style) == IDYES }
}

/// Says something in a system message box, for when there is no window to show it in.
pub fn tell(title: &str, text: &str) {
    let (title, text) = (wide(title), wide(text));
    let style = MB_OK | MB_ICONERROR;
    unsafe { MessageBoxW(None, PCWSTR(text.as_ptr()), PCWSTR(title.as_ptr()), style) };
}

pub fn restart_windows() -> Result<()> {
    let command = crate::command::Command::new("shutdown.exe", "/r /t 5");
    super::process::Tree::spawn(&command, true).map(|_| ())
}
