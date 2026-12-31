use super::{files, wide};
use crate::command::Command;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ELEVATION_REQUIRED, HANDLE, HWND, LPARAM, RECT, WAIT_OBJECT_0, WPARAM,
};
use windows::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_ELEVATION_TYPE, TOKEN_INFORMATION_CLASS,
    TOKEN_QUERY, TokenElevation, TokenElevationType, TokenElevationTypeLimited,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOB_OBJECT_UILIMIT_EXITWINDOWS, JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION,
    JOBOBJECT_BASIC_PROCESS_ID_LIST, JOBOBJECT_BASIC_UI_RESTRICTIONS,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOBOBJECTINFOCLASS,
    JobObjectBasicAndIoAccountingInformation, JobObjectBasicProcessIdList,
    JobObjectBasicUIRestrictions, JobObjectExtendedLimitInformation, QueryInformationJobObject,
    SetInformationJobObject, TerminateJobObject,
};
use windows::Win32::System::RemoteDesktop::{
    WTS_CURRENT_SESSION, WTSFreeMemory, WTSQuerySessionInformationW, WTSUserName,
};
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW,
    GetCurrentProcess, GetExitCodeProcess, GetProcessId, OpenMutexW, OpenProcess, OpenProcessToken,
    PROCESS_ACCESS_RIGHTS, PROCESS_INFORMATION, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    QueryFullProcessImageNameW, ResumeThread, STARTUPINFOW, SYNCHRONIZATION_SYNCHRONIZE,
    TerminateProcess, WaitForSingleObject,
};
use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible, PostMessageW,
    SW_SHOWNORMAL, WM_CLOSE,
};
use windows::core::{Error, PCWSTR, PWSTR, Result, w};

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe { _ = CloseHandle(self.0) };
        }
    }
}

// Process and job handles may be used from any thread.
unsafe impl Send for OwnedHandle {}
unsafe impl Sync for OwnedHandle {}

/// A running process, tracked together with everything it starts.
///
/// Many uninstallers copy themselves to a temporary folder, start the copy and exit at once.
/// Waiting for the first process alone would report them as finished far too early.
pub struct Tree {
    process: OwnedHandle,
    job: Option<OwnedHandle>,
    /// Every process known to belong to the tree. Needed for elevated ones, which cannot be
    /// placed in a job by a program that is not elevated itself.
    family: Mutex<HashSet<u32>>,
}

impl Tree {
    /// Starts a command as administrator, which shows the elevation prompt.
    pub fn spawn_elevated(command: &Command) -> Result<Self> {
        Self::spawn_shell(command)
    }

    /// Starts a command, showing the elevation prompt only when the program insists on it.
    pub fn spawn(command: &Command, hidden: bool) -> Result<Self> {
        match Self::spawn_direct(command, hidden, None) {
            Err(error) if error.code() == ERROR_ELEVATION_REQUIRED.to_hresult() => {
                Self::spawn_shell(command)
            }
            result => result,
        }
    }

    /// Starts a command with its windows on another desktop. It never shows the elevation prompt,
    /// so it fails when the program needs rights that this one does not have.
    ///
    /// Nobody could close what stays open there, so it ends with this program at the latest. And
    /// nobody would see it coming if it restarted Windows, so it cannot.
    pub fn spawn_on_desktop(command: &Command, desktop: &str) -> Result<Self> {
        let tree = Self::spawn_direct(command, true, Some(desktop))?;
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        tree.limit(JobObjectExtendedLimitInformation, &limits);
        let restrictions = JOBOBJECT_BASIC_UI_RESTRICTIONS {
            UIRestrictionsClass: JOB_OBJECT_UILIMIT_EXITWINDOWS,
        };
        tree.limit(JobObjectBasicUIRestrictions, &restrictions);
        Ok(tree)
    }

    fn limit<T>(&self, class: JOBOBJECTINFOCLASS, value: &T) {
        if let Some(job) = &self.job {
            let value = std::ptr::from_ref(value).cast();
            unsafe {
                _ = SetInformationJobObject(job.0, class, value, size_of::<T>() as u32);
            }
        }
    }

    fn spawn_direct(command: &Command, hidden: bool, desktop: Option<&str>) -> Result<Self> {
        let mut line = wide(format!("\"{}\" {}", command.program.display(), command.args));
        let folder = command
            .program
            .parent()
            .filter(|folder| folder.is_absolute() && folder.is_dir())
            .map(wide);
        let mut desktop = desktop.map(wide);
        let startup = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            lpDesktop: desktop
                .as_mut()
                .map_or(PWSTR::null(), |desktop| PWSTR(desktop.as_mut_ptr())),
            ..Default::default()
        };
        let mut info = PROCESS_INFORMATION::default();
        let mut flags = CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT;
        if hidden {
            flags |= CREATE_NO_WINDOW;
        }
        unsafe {
            CreateProcessW(
                PCWSTR::null(),
                Some(PWSTR(line.as_mut_ptr())),
                None,
                None,
                false,
                flags,
                None,
                folder
                    .as_ref()
                    .map_or(PCWSTR::null(), |folder| PCWSTR(folder.as_ptr())),
                &startup,
                &mut info,
            )?;
        }
        let process = OwnedHandle(info.hProcess);
        let thread = OwnedHandle(info.hThread);
        // Joining the job before the first instruction runs means no child can escape it.
        let job = unsafe { CreateJobObjectW(None, PCWSTR::null()) }
            .ok()
            .map(OwnedHandle)
            .filter(|job| unsafe { AssignProcessToJobObject(job.0, process.0) }.is_ok());
        unsafe { ResumeThread(thread.0) };
        Ok(Self {
            process,
            job,
            family: Mutex::default(),
        })
    }

    fn spawn_shell(command: &Command) -> Result<Self> {
        let _com = super::com::Apartment::enter();
        let verb = wide("runas");
        let file = wide(&command.program);
        let args = wide(&command.args);
        let mut info = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS,
            lpVerb: PCWSTR(verb.as_ptr()),
            lpFile: PCWSTR(file.as_ptr()),
            lpParameters: PCWSTR(args.as_ptr()),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        unsafe { ShellExecuteExW(&mut info)? };
        if info.hProcess.is_invalid() {
            return Err(Error::from(windows::Win32::Foundation::E_FAIL));
        }
        let id = unsafe { GetProcessId(info.hProcess) };
        Ok(Self {
            process: OwnedHandle(info.hProcess),
            job: None,
            family: Mutex::new(HashSet::from([id])),
        })
    }

    /// Waits up to `timeout` for the first process, and returns its exit code once it ends.
    pub fn wait(&self, timeout: Duration) -> Option<u32> {
        if self.job.is_none() {
            self.update_family();
        }
        let timeout = u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX - 1);
        if unsafe { WaitForSingleObject(self.process.0, timeout) } != WAIT_OBJECT_0 {
            return None;
        }
        let mut code = 0;
        unsafe { GetExitCodeProcess(self.process.0, &mut code) }.ok()?;
        Some(code)
    }

    /// Whether anything the process started is still running.
    pub fn has_descendants(&self) -> bool {
        match &self.job {
            Some(_) => self
                .accounting()
                .is_some_and(|info| info.BasicInfo.ActiveProcesses > 0),
            None => self.update_family(),
        }
    }

    /// How many times the processes read, wrote or changed files so far. It stays the same while
    /// they only wait.
    pub fn activity(&self) -> u64 {
        self.accounting().map_or(0, |info| {
            let io = info.IoInfo;
            io.ReadOperationCount + io.WriteOperationCount + io.OtherOperationCount
        })
    }

    /// Whether it can be told what the processes are doing.
    pub fn is_observed(&self) -> bool {
        self.job.is_some()
    }

    /// Whether any of the processes shows a window.
    pub fn shows_window(&self) -> bool {
        let mut search = (self.ids(), false);
        let list = LPARAM(std::ptr::from_mut(&mut search) as isize);
        _ = unsafe { EnumWindows(Some(find_window), list) };
        search.1
    }

    fn accounting(&self) -> Option<JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION> {
        let job = self.job.as_ref()?;
        let mut info = JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION::default();
        unsafe {
            QueryInformationJobObject(
                Some(job.0),
                JobObjectBasicAndIoAccountingInformation,
                std::ptr::from_mut(&mut info).cast(),
                size_of::<JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION>() as u32,
                None,
            )
        }
        .ok()?;
        Some(info)
    }

    /// The programs that are still running. The path is empty for those that do not tell it.
    pub fn programs(&self) -> Vec<PathBuf> {
        self.ids()
            .into_iter()
            .map(|id| {
                unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) }
                    .ok()
                    .and_then(|process| image_path(&OwnedHandle(process)))
                    .unwrap_or_default()
            })
            .collect()
    }

    fn ids(&self) -> Vec<u32> {
        let Some(job) = &self.job else {
            return Vec::new();
        };
        // The structure ends in a list, which only has room for one item by itself.
        const ROOM: usize = 256;
        let mut buffer = [0_usize; ROOM + 1];
        let read = unsafe {
            QueryInformationJobObject(
                Some(job.0),
                JobObjectBasicProcessIdList,
                buffer.as_mut_ptr().cast(),
                size_of_val(&buffer) as u32,
                None,
            )
        };
        if read.is_err() {
            return Vec::new();
        }
        let list = buffer.as_ptr().cast::<JOBOBJECT_BASIC_PROCESS_ID_LIST>();
        let count = unsafe { (*list).NumberOfProcessIdsInList } as usize;
        buffer[1..=count.min(ROOM)].iter().map(|&id| id as u32).collect()
    }

    /// Looks for new children of the known processes, and returns whether any is running.
    fn update_family(&self) -> bool {
        let processes = running_processes();
        let mut family = self.family.lock().unwrap();
        // A child can be listed before its parent, so repeat until nothing is added.
        loop {
            let before = family.len();
            for (id, parent) in &processes {
                if family.contains(parent) {
                    family.insert(*id);
                }
            }
            if family.len() == before {
                break;
            }
        }
        processes.iter().any(|(id, _)| family.contains(id))
    }

    pub fn kill(&self) {
        unsafe {
            match &self.job {
                Some(job) => _ = TerminateJobObject(job.0, 1),
                None => _ = TerminateProcess(self.process.0, 1),
            }
        }
    }
}

/// The identifier of every running process, with that of its parent.
fn running_processes() -> Vec<(u32, u32)> {
    let mut processes = Vec::new();
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return processes;
    };
    let snapshot = OwnedHandle(snapshot);
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut found = unsafe { Process32FirstW(snapshot.0, &mut entry) }.is_ok();
    while found {
        // Process 0 is its own parent.
        if entry.th32ProcessID != 0 {
            processes.push((entry.th32ProcessID, entry.th32ParentProcessID));
        }
        found = unsafe { Process32NextW(snapshot.0, &mut entry) }.is_ok();
    }
    processes
}

/// Reads a fixed-size property of this process's token.
fn token<T: Default>(class: TOKEN_INFORMATION_CLASS) -> Option<T> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let token = OwnedHandle(token);
        let mut value = T::default();
        let mut length = 0;
        GetTokenInformation(
            token.0,
            class,
            Some(std::ptr::from_mut(&mut value).cast()),
            size_of::<T>() as u32,
            &mut length,
        )
        .ok()?;
        Some(value)
    }
}

/// Whether Windows Installer is changing something. It works in a service, outside of any tree.
pub fn is_installer_busy() -> bool {
    unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, w!(r"Global\_MSIExecute")) }
        .map(OwnedHandle)
        .is_ok()
}

pub fn is_elevated() -> bool {
    token::<TOKEN_ELEVATION>(TokenElevation).is_some_and(|token| token.TokenIsElevated != 0)
}

/// Whether this user is an administrator running without those rights. For anyone else the
/// prompt asks for another account, which would see its own applications instead of theirs.
pub fn can_elevate() -> bool {
    token::<TOKEN_ELEVATION_TYPE>(TokenElevationType) == Some(TokenElevationTypeLimited)
}

/// Whether this process belongs to whoever is using the computer. It does not when the prompt for
/// administrator rights was answered with another account.
pub fn is_session_user() -> bool {
    let mut name = PWSTR::null();
    let mut length = 0;
    let user = unsafe {
        let result = WTSQuerySessionInformationW(
            None,
            WTS_CURRENT_SESSION,
            WTSUserName,
            &mut name,
            &mut length,
        );
        if result.is_err() {
            return false;
        }
        let user = String::from_utf16_lossy(name.as_wide());
        WTSFreeMemory(name.as_ptr().cast());
        user
    };
    std::env::var("USERNAME").is_ok_and(|name| name.eq_ignore_ascii_case(&user))
}

/// Asks the windows of a program to close, and waits for it to end. Returns whether it did.
pub fn close(program: &Path, timeout: Duration) -> bool {
    let is_program = |path: &Path| files::key(path) == files::key(program);
    ask_to_close(is_program, PROCESS_SYNCHRONIZE, timeout).is_empty()
}

/// Closes every program that runs from a folder. Those that do not close when asked are ended.
pub fn close_all(folder: &Path, timeout: Duration) {
    let access = PROCESS_SYNCHRONIZE | PROCESS_TERMINATE;
    for process in ask_to_close(|path| files::is_within(path, folder), access, timeout) {
        unsafe {
            _ = TerminateProcess(process.0, 1);
            WaitForSingleObject(process.0, 5000);
        }
    }
}

/// Asks the windows of some programs to close, and returns the ones that stay.
fn ask_to_close(
    wanted: impl Fn(&Path) -> bool,
    access: PROCESS_ACCESS_RIGHTS,
    timeout: Duration,
) -> Vec<OwnedHandle> {
    let mut running = running_processes()
        .into_iter()
        .filter_map(|(id, _)| {
            let access = access | PROCESS_QUERY_LIMITED_INFORMATION;
            let process = OwnedHandle(unsafe { OpenProcess(access, false, id) }.ok()?);
            wanted(&image_path(&process)?).then_some((id, process))
        })
        .collect::<Vec<_>>();
    let ids = running.iter().map(|(id, _)| *id).collect::<Vec<_>>();
    if !ids.is_empty() {
        _ = unsafe { EnumWindows(Some(close_window), LPARAM(std::ptr::from_ref(&ids) as isize)) };
    }
    let start = Instant::now();
    running.retain(|(_, process)| {
        let left = timeout.saturating_sub(start.elapsed()).as_millis();
        let left = u32::try_from(left).unwrap_or(u32::MAX - 1);
        unsafe { WaitForSingleObject(process.0, left) != WAIT_OBJECT_0 }
    });
    running.into_iter().map(|(_, process)| process).collect()
}

fn image_path(process: &OwnedHandle) -> Option<PathBuf> {
    let mut buffer = [0_u16; 1024];
    let mut length = buffer.len() as u32;
    unsafe {
        QueryFullProcessImageNameW(
            process.0,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        )
    }
    .ok()?;
    Some(PathBuf::from(super::from_wide(&buffer)))
}

/// `ids` points to the list of processes, which outlives the enumeration.
unsafe extern "system" fn close_window(window: HWND, ids: LPARAM) -> windows::core::BOOL {
    let mut id = 0;
    unsafe {
        GetWindowThreadProcessId(window, Some(&mut id));
        let ids = &*(ids.0 as *const Vec<u32>);
        if ids.contains(&id) && IsWindowVisible(window).as_bool() {
            _ = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
    true.into()
}

/// `search` points to a list of processes and to whether one of their windows was found.
unsafe extern "system" fn find_window(window: HWND, search: LPARAM) -> windows::core::BOOL {
    let mut id = 0;
    let mut area = RECT::default();
    unsafe {
        GetWindowThreadProcessId(window, Some(&mut id));
        let (ids, found) = &mut *(search.0 as *mut (Vec<u32>, bool));
        // Some are visible to Windows, but have no size.
        *found = ids.contains(&id)
            && IsWindowVisible(window).as_bool()
            && GetWindowRect(window, &mut area).is_ok()
            && area.right > area.left
            && area.bottom > area.top;
        (!*found).into()
    }
}

/// Starts this program again as administrator. The caller exits once this succeeds.
pub fn restart_elevated(args: &str) -> Result<()> {
    let program = std::env::current_exe().map_err(Error::from)?;
    Tree::spawn_shell(&Command::new(program, args)).map(|_| ())
}

/// Runs a console program without a window and returns its output.
pub fn capture(program: impl AsRef<Path>, args: &[&str]) -> Option<String> {
    use std::os::windows::process::CommandExt;
    let output = std::process::Command::new(program.as_ref())
        .args(args)
        .creation_flags(CREATE_NO_WINDOW.0)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_elevated_program_never_asks_again() {
        println!("elevated: {}, can elevate: {}", is_elevated(), can_elevate());
        assert!(!(is_elevated() && can_elevate()));
    }

    #[test]
    fn a_tree_without_a_job_still_finds_children() {
        // The first process ends at once and leaves another one behind, like NSIS uninstallers.
        let command = Command::new(
            "cmd.exe",
            "/c start \"\" /b ping.exe -n 3 127.0.0.1 >nul",
        );
        let mut tree = Tree::spawn_direct(&command, true, None).unwrap();
        tree.job = None;
        let id = unsafe { GetProcessId(tree.process.0) };
        tree.family.lock().unwrap().insert(id);
        while tree.wait(Duration::from_millis(5)).is_none() {}
        assert!(tree.has_descendants());
        let start = std::time::Instant::now();
        while tree.has_descendants() {
            assert!(start.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}
