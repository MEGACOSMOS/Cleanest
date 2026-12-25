//! Programs that start with Windows.
//!
//! Turning an entry off uses the same mechanism as Task Manager, so both agree on its state and
//! nothing is lost.

use crate::Scope;
use crate::command::Command;
use crate::platform::reg::{Hive, RegPath};
use crate::platform::{com, env, files, shell, wide};
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::VARIANT_BOOL;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Services::{
    ChangeServiceConfigW, CloseServiceHandle, ENUM_SERVICE_TYPE, OpenSCManagerW, OpenServiceW,
    SC_MANAGER_CONNECT, SERVICE_AUTO_START, SERVICE_CHANGE_CONFIG, SERVICE_DEMAND_START,
    SERVICE_ERROR, SERVICE_NO_CHANGE,
};
use windows::Win32::System::TaskScheduler::{
    IExecAction, IRegisteredTask, ITaskFolder, ITaskService, TASK_TRIGGER_BOOT,
    TASK_TRIGGER_LOGON, TaskScheduler,
};
use windows::Win32::System::Variant::VARIANT;
use windows::core::{BSTR, Interface, PCWSTR, Result};

const RUN: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str =
    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";
const SERVICES: &str = r"SYSTEM\CurrentControlSet\Services";

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Kind {
    Registry,
    Folder,
    Task,
    Service,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Origin {
    /// The value under `StartupApproved` that Task Manager writes.
    Approved { key: RegPath, name: String },
    Task(String),
    Service(String),
    Sample,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub command: String,
    pub program: Option<PathBuf>,
    pub kind: Kind,
    pub scope: Scope,
    pub enabled: bool,
    origin: Origin,
}

impl Entry {
    fn new(name: &str, command: &str, kind: Kind, scope: Scope, origin: Origin) -> Self {
        let program = Command::parse(command)
            .map(|command| command.program)
            .filter(|path| path.is_absolute());
        let info = program.as_deref().and_then(files::version_info).unwrap_or_default();
        let id = match &origin {
            Origin::Approved { key, name } => format!("{key}\\{name}"),
            Origin::Task(path) => format!("task:{path}"),
            Origin::Service(name) => format!("service:{name}"),
            Origin::Sample => format!("sample:{name}"),
        };
        Self {
            id,
            name: if info.description.is_empty() { name.to_string() } else { info.description },
            publisher: info.company,
            command: command.to_string(),
            program,
            kind,
            scope,
            enabled: true,
            origin,
        }
    }

    /// An entry that exists only to be shown. Changing it has no effect.
    pub fn sample(name: &str, publisher: &str, enabled: bool) -> Self {
        Self {
            id: format!("sample:{name}"),
            name: name.to_string(),
            publisher: publisher.to_string(),
            command: format!(r"C:\Demo\{name}.exe"),
            program: None,
            kind: Kind::Registry,
            scope: Scope::User,
            enabled,
            origin: Origin::Sample,
        }
    }

    /// Whether the program it starts no longer exists.
    pub fn is_broken(&self) -> bool {
        self.program.as_deref().is_some_and(|path| !path.exists())
    }

    pub fn needs_admin(&self) -> bool {
        self.scope == Scope::Machine
    }
}

pub fn scan() -> Vec<Entry> {
    let _com = com::Apartment::enter();
    let mut entries = run_keys();
    entries.extend(folders());
    entries.extend(tasks().unwrap_or_default());
    entries.extend(services());
    entries.sort_by_cached_key(|entry| (entry.name.to_lowercase(), entry.id.clone()));
    entries
}

/// Turns an entry on or off.
pub fn set_enabled(entry: &Entry, enabled: bool) -> std::result::Result<(), String> {
    let _com = com::Apartment::enter();
    match &entry.origin {
        Origin::Approved { key, name } => approve(key, name, enabled),
        Origin::Task(path) => find_task(path)
            .and_then(|task| unsafe { task.SetEnabled(VARIANT_BOOL::from(enabled)) }),
        Origin::Service(name) => set_service(name, enabled),
        Origin::Sample => Ok(()),
    }
    .map_err(|error| error.message().to_string())
}

fn run_keys() -> Vec<Entry> {
    [
        (Hive::User, "Run", Scope::User),
        (Hive::Machine, "Run", Scope::Machine),
        (Hive::Machine32, "Run32", Scope::Machine),
    ]
    .into_iter()
    .flat_map(|(hive, approved, scope)| {
        // Approvals for the 32-bit view are kept in the 64-bit one.
        let approved_hive = if hive == Hive::User { Hive::User } else { Hive::Machine };
        let key = RegPath::new(approved_hive, format!(r"{APPROVED}\{approved}"));
        RegPath::new(hive, RUN)
            .strings()
            .into_iter()
            .filter(|(name, command)| !name.is_empty() && !command.trim().is_empty())
            .map(move |(name, command)| {
                let origin = Origin::Approved { key: key.clone(), name: name.clone() };
                let mut entry =
                    Entry::new(&name, &env::expand(&command), Kind::Registry, scope, origin);
                entry.enabled = is_approved(&key, &name);
                entry
            })
            .collect::<Vec<_>>()
    })
    .collect()
}

fn folders() -> Vec<Entry> {
    [
        (env::var("APPDATA"), Hive::User, Scope::User),
        (env::var("ProgramData"), Hive::Machine, Scope::Machine),
    ]
    .into_iter()
    .filter_map(|(root, hive, scope)| {
        let folder = root?.join(r"Microsoft\Windows\Start Menu\Programs\Startup");
        Some((folder, hive, scope))
    })
    .flat_map(|(folder, hive, scope)| {
        let key = RegPath::new(hive, format!(r"{APPROVED}\StartupFolder"));
        std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.is_file() && path.file_name().is_some_and(|name| name != "desktop.ini")
            })
            .map(|path| {
                let file = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                let target = shell::shortcut_target(&path).unwrap_or(path);
                let command = format!("\"{}\"", target.display());
                let origin = Origin::Approved { key: key.clone(), name: file.clone() };
                let mut entry = Entry::new(&stem, &command, Kind::Folder, scope, origin);
                entry.enabled = is_approved(&key, &file);
                entry
            })
            .collect::<Vec<_>>()
    })
    .collect()
}

/// Entries without a record are enabled. In a record, an odd first byte means disabled.
fn is_approved(key: &RegPath, name: &str) -> bool {
    key.open()
        .and_then(|key| key.get_bytes(name))
        .ok()
        .and_then(|data| data.first().copied())
        .is_none_or(|state| state & 1 == 0)
}

fn approve(key: &RegPath, name: &str, enabled: bool) -> Result<()> {
    let root = match key.hive {
        Hive::User => windows_registry::CURRENT_USER,
        Hive::Machine | Hive::Machine32 => windows_registry::LOCAL_MACHINE,
    };
    let mut record = [0_u8; 12];
    record[0] = if enabled { 2 } else { 3 };
    root.create(&key.path)?
        .set_bytes(name, windows_registry::Type::Bytes, &record)
}

fn task_service() -> Result<ITaskService> {
    let empty = VARIANT::default();
    unsafe {
        let service: ITaskService =
            CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        service.Connect(&empty, &empty, &empty, &empty)?;
        Ok(service)
    }
}

fn find_task(path: &str) -> Result<IRegisteredTask> {
    unsafe { task_service()?.GetFolder(&BSTR::from("\\"))?.GetTask(&BSTR::from(path)) }
}

fn tasks() -> Result<Vec<Entry>> {
    let service = task_service()?;
    let mut pending = vec![unsafe { service.GetFolder(&BSTR::from("\\"))? }];
    let mut entries = Vec::new();
    while let Some(folder) = pending.pop() {
        unsafe {
            if let Ok(children) = folder.GetFolders(0) {
                for index in 1..=children.Count().unwrap_or(0) {
                    if let Ok(child) = children.get_Item(&VARIANT::from(index))
                        && !is_windows_folder(&child)
                    {
                        pending.push(child);
                    }
                }
            }
            if let Ok(tasks) = folder.GetTasks(0) {
                for index in 1..=tasks.Count().unwrap_or(0) {
                    if let Ok(task) = tasks.get_Item(&VARIANT::from(index))
                        && let Ok(Some(entry)) = read_task(&task)
                    {
                        entries.push(entry);
                    }
                }
            }
        }
    }
    Ok(entries)
}

fn is_windows_folder(folder: &ITaskFolder) -> bool {
    unsafe { folder.Path() }
        .is_ok_and(|path| path.display().to_string().to_lowercase().starts_with(r"\microsoft\windows"))
}

/// Reads a task that runs a program when Windows starts or someone signs in.
fn read_task(task: &IRegisteredTask) -> Result<Option<Entry>> {
    unsafe {
        let definition = task.Definition()?;
        let triggers = definition.Triggers()?;
        let mut count = 0;
        triggers.Count(&mut count)?;
        let at_start = (1..=count).any(|index| {
            let mut kind = Default::default();
            triggers
                .get_Item(index)
                .and_then(|trigger| trigger.Type(&mut kind))
                .is_ok()
                && (kind == TASK_TRIGGER_LOGON || kind == TASK_TRIGGER_BOOT)
        });
        if !at_start {
            return Ok(None);
        }
        let action = definition.Actions()?.get_Item(1)?.cast::<IExecAction>()?;
        let mut program = BSTR::new();
        let mut args = BSTR::new();
        action.Path(&mut program)?;
        _ = action.Arguments(&mut args);
        let program = env::expand(&program.display().to_string());
        let command = format!("\"{}\" {}", program.trim_matches('"'), args.display());
        let origin = Origin::Task(task.Path()?.display().to_string());
        let mut entry = Entry::new(
            &task.Name()?.display().to_string(),
            command.trim_end(),
            Kind::Task,
            // Changing any task needs elevation unless it was created by the same user.
            Scope::Machine,
            origin,
        );
        entry.enabled = task.Enabled()?.as_bool();
        Ok(Some(entry))
    }
}

/// Services that start automatically and are not part of Windows.
fn services() -> Vec<Entry> {
    let turned_off = load_turned_off();
    let root = RegPath::new(Hive::Machine, SERVICES);
    root.keys()
        .into_iter()
        .filter_map(|name| {
            let key = root.join(&name).open().ok()?;
            let automatic = key.get_u32("Start").ok()? == SERVICE_AUTO_START.0;
            let own_process = key.get_u32("Type").ok()? & 0x30 != 0;
            // Services turned off here become manual, so remember them to turn them back on.
            if !own_process || !(automatic || turned_off.contains(&name)) {
                return None;
            }
            let command = env::expand(&key.get_string("ImagePath").ok()?);
            let program = Command::parse(&command)?.program;
            if files::is_within(&program, &env::windows_dir()) || !program.is_absolute() {
                return None;
            }
            let display = key
                .get_string("DisplayName")
                .ok()
                .filter(|text| !text.starts_with('@'))
                .unwrap_or_else(|| name.clone());
            let mut entry = Entry::new(
                &display,
                &command,
                Kind::Service,
                Scope::Machine,
                Origin::Service(name),
            );
            entry.name = display;
            entry.enabled = automatic;
            Some(entry)
        })
        .collect()
}

fn turned_off_file() -> PathBuf {
    env::app_dir().join("services.json")
}

fn load_turned_off() -> Vec<String> {
    read_names(&turned_off_file())
}

fn read_names(path: &Path) -> Vec<String> {
    std::fs::read(path)
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}

fn set_service(name: &str, enabled: bool) -> Result<()> {
    let start = if enabled { SERVICE_AUTO_START } else { SERVICE_DEMAND_START };
    let wide_name = wide(name);
    unsafe {
        let manager = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT)?;
        let result = OpenServiceW(manager, PCWSTR(wide_name.as_ptr()), SERVICE_CHANGE_CONFIG)
            .and_then(|service| {
                let result = ChangeServiceConfigW(
                    service,
                    ENUM_SERVICE_TYPE(SERVICE_NO_CHANGE),
                    start,
                    SERVICE_ERROR(SERVICE_NO_CHANGE),
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                );
                _ = CloseServiceHandle(service);
                result
            });
        _ = CloseServiceHandle(manager);
        result?;
    }
    let mut names = load_turned_off();
    names.retain(|known| known != name);
    if !enabled {
        names.push(name.to_string());
    }
    let file = turned_off_file();
    if let (Some(folder), Ok(data)) = (file.parent(), serde_json::to_vec(&names)) {
        _ = std::fs::create_dir_all(folder);
        _ = std::fs::write(&file, data);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scanning_this_computer_works() {
        for entry in scan() {
            assert!(!entry.name.is_empty());
            assert!(!entry.command.is_empty());
        }
    }

    #[test]
    fn approval_round_trip() {
        let key = RegPath::new(
            Hive::User,
            format!(r"Software\CleanestTest\approval-{}", std::process::id()),
        );
        assert!(is_approved(&key, "x"));
        approve(&key, "x", false).unwrap();
        assert!(!is_approved(&key, "x"));
        approve(&key, "x", true).unwrap();
        assert!(is_approved(&key, "x"));
        key.delete_tree().unwrap();
        _ = windows_registry::CURRENT_USER.remove_key_if_empty(r"Software\CleanestTest");
    }

    trait RemoveIfEmpty {
        fn remove_key_if_empty(&self, path: &str) -> Result<()>;
    }

    impl RemoveIfEmpty for windows_registry::Key {
        fn remove_key_if_empty(&self, path: &str) -> Result<()> {
            if self.open(path)?.keys()?.next().is_none() {
                self.remove_tree(path)?;
            }
            Ok(())
        }
    }
}
