//! Services and drivers.

use super::reg::{Hive, RegPath};
use super::{env, files, wide};
use crate::command::Command;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windows::Win32::System::Services::{
    CloseServiceHandle, ControlService, DeleteService, OpenSCManagerW, OpenServiceW,
    QueryServiceStatus, SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_CONTROL_STOP, SERVICE_QUERY_STATUS,
    SERVICE_START, SERVICE_STATUS, SERVICE_STOP, SERVICE_STOPPED, StartServiceW,
};
use windows::core::{PCWSTR, Result};

pub const KEY: &str = r"SYSTEM\CurrentControlSet\Services";
/// The kinds of service that run inside Windows itself.
const DRIVER: u32 = 0x1 | 0x2 | 0x8;
/// The kinds that have a process, of their own or shared.
pub const PROCESS: u32 = 0x10 | 0x20;

struct Handle(SC_HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        _ = unsafe { CloseServiceHandle(self.0) };
    }
}

/// Opens a service to do one thing with it.
pub fn with<T>(name: &str, access: u32, action: impl FnOnce(SC_HANDLE) -> Result<T>) -> Result<T> {
    let name = wide(name);
    unsafe {
        let manager = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT)?;
        let manager = Handle(manager);
        let service = Handle(OpenServiceW(manager.0, PCWSTR(name.as_ptr()), access)?);
        action(service.0)
    }
}

/// The key with everything there is to know about a service.
pub fn key(name: &str) -> RegPath {
    RegPath::new(Hive::Machine, KEY).join(name)
}

/// The services of these kinds, with what they run.
fn all(kinds: u32) -> impl Iterator<Item = (String, String)> {
    RegPath::new(Hive::Machine, KEY).keys().into_iter().filter_map(move |name| {
        let key = key(&name).open().ok()?;
        let wanted = key.get_u32("Type").ok()? & kinds != 0;
        let path = key.get_string("ImagePath").ok()?;
        wanted.then(|| (name, env::expand(&path)))
    })
}

/// The services whose program is in a folder.
pub fn within(folder: &Path) -> Vec<String> {
    all(PROCESS)
        .filter(|(_, command)| {
            Command::parse(command)
                .is_some_and(|command| files::is_within(&command.program, folder))
        })
        .map(|(name, _)| name)
        .collect()
}

/// The files of the drivers that Windows loads.
pub fn drivers() -> impl Iterator<Item = PathBuf> {
    all(DRIVER).map(|(_, path)| driver_path(&path))
}

/// Drivers are named by paths that only make sense inside Windows.
fn driver_path(path: &str) -> PathBuf {
    let path = path.trim().trim_matches('"');
    let path = path.strip_prefix(r"\??\").unwrap_or(path);
    let lower = path.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix(r"\systemroot\") {
        env::windows_dir().join(&path[path.len() - rest.len()..])
    } else if lower.starts_with(r"system32\") {
        env::windows_dir().join(path)
    } else {
        PathBuf::from(path)
    }
}

/// Stops a service and waits for it. Returns whether it was running until now.
pub fn stop(name: &str, timeout: Duration) -> Result<bool> {
    with(name, SERVICE_STOP | SERVICE_QUERY_STATUS, |service| unsafe {
        let mut status = SERVICE_STATUS::default();
        QueryServiceStatus(service, &mut status)?;
        if status.dwCurrentState == SERVICE_STOPPED {
            return Ok(false);
        }
        ControlService(service, SERVICE_CONTROL_STOP, &mut status)?;
        let start = Instant::now();
        while status.dwCurrentState != SERVICE_STOPPED && start.elapsed() < timeout {
            std::thread::sleep(Duration::from_millis(200));
            QueryServiceStatus(service, &mut status)?;
        }
        Ok(true)
    })
}

pub fn start(name: &str) -> Result<()> {
    with(name, SERVICE_START, |service| unsafe { StartServiceW(service, None) })
}

pub fn delete(name: &str) -> Result<()> {
    // The standard right to delete, which the services share with everything else.
    const DELETE: u32 = 0x0001_0000;
    with(name, DELETE, |service| unsafe { DeleteService(service) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn driver_paths() {
        let expected = files::key(&env::windows_dir().join(r"System32\drivers\x.sys"));
        for path in [
            r"\SystemRoot\System32\drivers\x.sys",
            r"System32\drivers\x.sys",
            &format!(r"\??\{}\System32\drivers\x.sys", env::windows_dir().display()),
        ] {
            assert_eq!(files::key(&driver_path(path)), expected, "{path}");
        }
        assert!(drivers().any(|path| path.is_file()));
    }
}
