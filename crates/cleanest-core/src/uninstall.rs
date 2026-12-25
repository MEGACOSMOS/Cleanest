//! Running many uninstallers with as little interruption as possible.

use crate::command::Command;
use crate::platform::process::{self, Tree};
use crate::platform::{files, shell};
use crate::{App, Cancel, Installer, discover};
use std::collections::{HashSet, VecDeque};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::ERROR_CANCELLED;

const POLL: Duration = Duration::from_millis(200);

#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Prefer silent commands, and fall back to the regular one when there is none.
    pub quiet: bool,
    /// How many silent uninstallers may run at once.
    pub parallel: usize,
    pub restore_point: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Outcome {
    Removed,
    /// Removed, but some files stay until Windows restarts.
    RestartNeeded,
    /// Its uninstaller is gone. What remains is offered as leftovers instead.
    NoUninstaller,
    /// The uninstaller ended without an error, yet the application is still there.
    StillInstalled,
    Cancelled,
    Skipped,
    /// Its folder may not be deleted.
    Protected,
    Failed(String),
    FailedWithCode(u32),
}

impl Outcome {
    /// Whether looking for leftovers makes sense.
    pub fn is_gone(&self) -> bool {
        matches!(
            self,
            Self::Removed | Self::RestartNeeded | Self::NoUninstaller
        )
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    RestorePointStarted,
    RestorePointFinished(bool),
    Started(usize),
    Finished(usize, Outcome),
}

/// Lets another thread stop a run or skip one of its items.
#[derive(Debug, Default)]
pub struct Control {
    pub cancel: Cancel,
    skipped: Mutex<HashSet<usize>>,
}

impl Control {
    pub fn skip(&self, index: usize) {
        self.skipped.lock().unwrap().insert(index);
    }

    fn stops(&self, index: usize) -> bool {
        self.cancel.is_cancelled() || self.skipped.lock().unwrap().contains(&index)
    }
}

/// What an uninstaller cannot share with another one that is running.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Lane {
    /// Windows Installer allows a single transaction on the whole computer.
    installer: bool,
    /// Two setup windows at once are confusing.
    window: bool,
}

impl Lane {
    fn of(app: &App, quiet: bool) -> Self {
        Self {
            installer: matches!(
                app.installer,
                Installer::Msi
                    | Installer::WixBundle
                    | Installer::Chocolatey
                    | Installer::Nvidia
                    | Installer::WinGet
            ),
            window: !(app.is_quiet() && quiet),
        }
    }

    fn conflicts(self, other: Self) -> bool {
        (self.installer && other.installer) || (self.window && other.window)
    }
}

#[derive(Default)]
struct Queue {
    waiting: VecDeque<usize>,
    running: Vec<(usize, Lane)>,
}

/// Uninstalls everything, reporting progress as it goes. Blocks until the end.
pub fn run(apps: &[App], options: Options, control: &Control, event: impl Fn(Event) + Sync) {
    if options.restore_point {
        event(Event::RestorePointStarted);
        event(Event::RestorePointFinished(create_restore_point()));
    }
    let lanes = apps
        .iter()
        .map(|app| Lane::of(app, options.quiet))
        .collect::<Vec<_>>();
    // Silent ones first, so the ones that need attention come together at the end.
    let mut order = (0..apps.len()).collect::<Vec<_>>();
    order.sort_by_key(|&index| lanes[index].window);
    let queue = Mutex::new(Queue {
        waiting: order.into(),
        running: Vec::new(),
    });
    let changed = Condvar::new();

    let workers = options.parallel.clamp(1, 8).min(apps.len());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(index) = next(&queue, &changed, &lanes) {
                    let outcome = if control.stops(index) {
                        Outcome::Skipped
                    } else {
                        event(Event::Started(index));
                        uninstall(&apps[index], options.quiet, &|| control.stops(index))
                    };
                    event(Event::Finished(index, outcome));
                    queue.lock().unwrap().running.retain(|(id, _)| *id != index);
                    changed.notify_all();
                }
            });
        }
    });
}

/// Takes the first waiting item that can run next to the current ones.
fn next(queue: &Mutex<Queue>, changed: &Condvar, lanes: &[Lane]) -> Option<usize> {
    let mut queue = queue.lock().unwrap();
    loop {
        if queue.waiting.is_empty() {
            return None;
        }
        let position = queue.waiting.iter().position(|&index| {
            !queue
                .running
                .iter()
                .any(|(_, lane)| lane.conflicts(lanes[index]))
        });
        if let Some(position) = position {
            let index = queue.waiting.remove(position)?;
            queue.running.push((index, lanes[index]));
            return Some(index);
        }
        queue = changed.wait(queue).unwrap();
    }
}

fn uninstall(app: &App, quiet: bool, stopped: &dyn Fn() -> bool) -> Outcome {
    if app.broken {
        return Outcome::NoUninstaller;
    }
    match app.installer {
        Installer::Msix => {
            return match discover::remove_package(app) {
                Ok(()) => Outcome::Removed,
                Err(error) => Outcome::Failed(error),
            };
        }
        Installer::Folder => return recycle_folder(app),
        _ => {}
    }
    let command = if quiet { app.quiet.as_ref() } else { None };
    let Some(command) = command.or(app.uninstall.as_ref()) else {
        return Outcome::NoUninstaller;
    };
    if app.installer == Installer::Steam {
        // Through the shell, or Steam itself would start as administrator when this program is.
        shell::open(&command.args);
        return wait_until_gone(app, Duration::from_secs(600), stopped);
    }
    // Windows Installer refuses to start while something else is being installed.
    for _ in 0..60 {
        let outcome = execute(app, command, stopped);
        if outcome != Err(ANOTHER_INSTALLATION_RUNNING) {
            return outcome.unwrap_or_else(Outcome::FailedWithCode);
        }
        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until {
            if stopped() {
                return Outcome::Skipped;
            }
            std::thread::sleep(POLL);
        }
    }
    Outcome::FailedWithCode(ANOTHER_INSTALLATION_RUNNING)
}

fn recycle_folder(app: &App) -> Outcome {
    match &app.location {
        Some(folder) if !files::is_protected(folder) => match shell::delete(folder, true) {
            Ok(()) => Outcome::Removed,
            Err(error) => Outcome::Failed(error.to_string()),
        },
        _ => Outcome::Protected,
    }
}

fn start_failure(error: &windows::core::Error) -> Outcome {
    if error.code() == ERROR_CANCELLED.to_hresult() {
        Outcome::Cancelled
    } else {
        Outcome::Failed(error.message().to_string())
    }
}

const ANOTHER_INSTALLATION_RUNNING: u32 = 1618;

/// Runs one command to the end. An error is an exit code that means failure.
fn execute(app: &App, command: &Command, stopped: &dyn Fn() -> bool) -> Result<Outcome, u32> {
    // Only affects console programs. A silent one has nothing to show.
    let hidden = command.file_name() == "cmd.exe" || app.quiet.as_ref() == Some(command);
    // A silent Windows Installer never asks for permission, it just fails without it.
    let elevate = app.installer == Installer::Msi && app.needs_admin() && !process::is_elevated();
    let spawned = if elevate {
        Tree::spawn_elevated(command)
    } else {
        Tree::spawn(command, hidden)
    };
    let tree = match spawned {
        Ok(tree) => tree,
        Err(error) => return Ok(start_failure(&error)),
    };
    let code = loop {
        if let Some(code) = tree.wait(POLL) {
            break code;
        }
        if stopped() {
            tree.kill();
            return Ok(Outcome::Skipped);
        }
    };
    // The work may continue in a copy of the uninstaller. It is over when every process has
    // ended, or shortly after the application disappears: some open a web page to say goodbye,
    // and that browser would otherwise keep us waiting forever.
    let mut gone_since = None;
    while tree.has_descendants() {
        if stopped() {
            tree.kill();
            return Ok(Outcome::Skipped);
        }
        if discover::is_installed(app) {
            gone_since = None;
        } else if gone_since.get_or_insert_with(Instant::now).elapsed() > Duration::from_secs(4) {
            break;
        }
        std::thread::sleep(POLL);
    }
    let code = match (app.installer, code) {
        // Its way to say that it worked and a restart is needed.
        (Installer::Nvidia, 1) if !discover::is_installed(app) => 3010,
        _ => code,
    };
    interpret(code, || {
        matches!(
            wait_until_gone(app, Duration::from_secs(3), stopped),
            Outcome::Removed
        )
    })
}

/// Turns an exit code into an outcome, using `gone` to check what really happened.
fn interpret(code: u32, gone: impl Fn() -> bool) -> Result<Outcome, u32> {
    match code {
        ANOTHER_INSTALLATION_RUNNING => Err(code),
        // Success, restart required and restart started.
        3010 | 1641 => Ok(Outcome::RestartNeeded),
        // Cancelled by the user, in the installer or at the elevation prompt.
        1602 | 1223 => Ok(Outcome::Cancelled),
        // The product is not installed, which is what was asked for.
        1605 | 1614 => Ok(Outcome::Removed),
        _ if gone() => Ok(Outcome::Removed),
        0 => Ok(Outcome::StillInstalled),
        code => Err(code),
    }
}

fn wait_until_gone(app: &App, timeout: Duration, stopped: &dyn Fn() -> bool) -> Outcome {
    let until = Instant::now() + timeout;
    while discover::is_installed(app) {
        if stopped() {
            return Outcome::Skipped;
        }
        if Instant::now() >= until {
            return Outcome::StillInstalled;
        }
        std::thread::sleep(POLL);
    }
    Outcome::Removed
}

fn create_restore_point() -> bool {
    process::capture(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Checkpoint-Computer -Description 'Cleanest' -RestorePointType APPLICATION_UNINSTALL -ErrorAction Stop",
        ],
    )
    .is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Source;

    #[test]
    fn exit_codes() {
        let gone = || true;
        let present = || false;
        assert_eq!(interpret(0, gone), Ok(Outcome::Removed));
        assert_eq!(interpret(0, present), Ok(Outcome::StillInstalled));
        // Many uninstallers return garbage after succeeding.
        assert_eq!(interpret(7, gone), Ok(Outcome::Removed));
        assert_eq!(interpret(7, present), Err(7));
        assert_eq!(interpret(3010, present), Ok(Outcome::RestartNeeded));
        assert_eq!(interpret(1602, present), Ok(Outcome::Cancelled));
        assert_eq!(interpret(1605, present), Ok(Outcome::Removed));
        assert_eq!(interpret(1618, gone), Err(1618));
    }

    #[test]
    fn conflicting_uninstallers_never_overlap() {
        let msi = Lane {
            installer: true,
            window: false,
        };
        let window = Lane {
            installer: false,
            window: true,
        };
        let free = Lane::default();
        let lanes = [msi, msi, window, window, free];
        let queue = Mutex::new(Queue {
            waiting: (0..5).collect(),
            running: Vec::new(),
        });
        let changed = Condvar::new();
        let take = || next(&queue, &changed, &lanes);
        assert_eq!([take(), take(), take()], [Some(0), Some(2), Some(4)]);
        queue.lock().unwrap().running.retain(|(id, _)| *id != 0);
        assert_eq!(take(), Some(1));
    }

    #[test]
    fn broken_and_cancelled_items_run_nothing() {
        let mut broken = App::new("a", "Broken", Source::Desktop);
        broken.broken = true;
        let options = Options {
            quiet: true,
            parallel: 2,
            restore_point: false,
        };
        let outcomes = Mutex::new(Vec::new());
        let record = |event| {
            if let Event::Finished(_, outcome) = event {
                outcomes.lock().unwrap().push(outcome);
            }
        };
        run(&[broken.clone()], options, &Control::default(), record);
        let control = Control::default();
        control.cancel.cancel();
        run(&[broken], options, &control, record);
        assert_eq!(
            *outcomes.lock().unwrap(),
            [Outcome::NoUninstaller, Outcome::Skipped]
        );
    }
}
