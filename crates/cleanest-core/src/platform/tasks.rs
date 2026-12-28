//! Scheduled tasks. COM must be initialized on the current thread.

use super::{env, files};
use std::path::{Path, PathBuf};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::TaskScheduler::{
    IExecAction, IRegisteredTask, ITaskFolder, ITaskService, TaskScheduler,
};
use windows::Win32::System::Variant::VARIANT;
use windows::core::{BSTR, Interface, Result};

fn root() -> Result<ITaskFolder> {
    let empty = VARIANT::default();
    unsafe {
        let service: ITaskService =
            CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        service.Connect(&empty, &empty, &empty, &empty)?;
        service.GetFolder(&BSTR::from("\\"))
    }
}

pub fn find(path: &str) -> Result<IRegisteredTask> {
    unsafe { root()?.GetTask(&BSTR::from(path)) }
}

/// Removes a task. It takes administrator rights unless this user created it.
pub fn delete(path: &str) -> Result<()> {
    unsafe { root()?.DeleteTask(&BSTR::from(path), 0) }
}

/// Every task, except the ones that are part of Windows.
pub fn all() -> Vec<IRegisteredTask> {
    let mut pending = root().into_iter().collect::<Vec<_>>();
    let mut found = Vec::new();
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
                    found.extend(tasks.get_Item(&VARIANT::from(index)));
                }
            }
        }
    }
    found
}

fn is_windows_folder(folder: &ITaskFolder) -> bool {
    unsafe { folder.Path() }
        .is_ok_and(|path| path.display().to_string().to_lowercase().starts_with(r"\microsoft\windows"))
}

/// The programs that a task runs.
fn programs(task: &IRegisteredTask) -> Result<Vec<PathBuf>> {
    unsafe {
        let actions = task.Definition()?.Actions()?;
        let mut count = 0;
        actions.Count(&mut count)?;
        (1..=count)
            .map(|index| {
                let action = actions.get_Item(index)?.cast::<IExecAction>()?;
                let mut program = BSTR::new();
                action.Path(&mut program)?;
                let program = env::expand(&program.display().to_string());
                Ok(PathBuf::from(program.trim_matches('"')))
            })
            .collect()
    }
}

/// The path and definition of the tasks that only run programs of a folder.
pub fn within(folder: &Path) -> Vec<(String, String)> {
    all()
        .iter()
        .filter(|task| {
            programs(task).is_ok_and(|programs| {
                !programs.is_empty()
                    && programs.iter().all(|program| files::is_within(program, folder))
            })
        })
        .filter_map(|task| unsafe {
            Some((task.Path().ok()?.display().to_string(), task.Xml().ok()?.display().to_string()))
        })
        .collect()
}
