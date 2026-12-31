//! Removing many applications with as little interruption as possible.
//!
//! There are three ways, tried in this order until one works: asking the uninstaller to be silent,
//! answering its wizard where nobody sees it, and not using it at all. If none does, its wizard
//! opens for the user as a last resort. Whatever they say, an application only counts as removed
//! once it is no longer there.

mod buttons;
mod direct;
mod hidden;
pub(crate) mod silent;

use crate::command::Command;
use crate::platform::process::{self, Tree};
use crate::platform::{files, shell};
use crate::{App, Cancel, Installer, Source, discover};
use std::collections::{HashSet, VecDeque};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{ERROR_CANCELLED, ERROR_ELEVATION_REQUIRED};

const POLL: Duration = Duration::from_millis(200);
/// How long an application may take to disappear after its uninstaller ends.
const SETTLE: Duration = Duration::from_secs(3);
/// How long a silent uninstaller may do nothing. It can be waiting for a service that does the
/// work, unless it shows a window: then it is probably waiting for an answer there.
const PATIENCE: Patience = Patience {
    alone: Duration::from_secs(120),
    with_window: Duration::from_secs(15),
};

#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Remove without showing any window. Otherwise uninstallers show their wizards.
    pub quiet: bool,
    /// How many silent uninstallers may run at once.
    pub parallel: usize,
    pub restore_point: bool,
    /// Open the wizard for the user to follow when an application could not be removed otherwise.
    pub last_resort: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Outcome {
    Removed,
    /// Removed without an uninstaller. Its folder is in the Recycle Bin.
    Recycled,
    /// Removed, but some files stay until Windows restarts.
    RestartNeeded,
    /// Its uninstaller is gone. What remains is offered as leftovers instead.
    NoUninstaller,
    /// The uninstaller ended without an error, yet the application is still there.
    StillInstalled,
    /// The uninstaller could not be answered without its user.
    Stuck,
    /// The uninstaller only starts as administrator.
    NeedsAdmin,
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
            Self::Removed | Self::Recycled | Self::RestartNeeded | Self::NoUninstaller
        )
    }
}

/// How an application is removed, or at least the first way that will be tried.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Method {
    /// Its uninstaller, or whatever manages it, works without windows.
    Silent,
    /// Its uninstaller opens where nobody sees it, and is answered automatically.
    Hidden,
    /// Its uninstaller opens for the user to follow.
    Window,
    /// Its folder goes to the Recycle Bin.
    Direct,
    /// Nothing can be done with certainty, so what is left of it is offered for cleaning.
    LeftoversOnly,
}

impl Method {
    pub fn of(app: &App, quiet: bool) -> Self {
        match app.installer {
            _ if app.broken && direct::check(app).is_ok() => Self::Direct,
            _ if app.broken => Self::LeftoversOnly,
            Installer::Folder => Self::Direct,
            Installer::Msix => Self::Silent,
            _ if !quiet => Self::Window,
            _ if app.is_quiet() => Self::Silent,
            // The prompt for permission cannot start a program out of sight.
            _ if app.needs_admin() && !process::is_elevated() => Self::Window,
            _ => Self::Hidden,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Event {
    RestorePointStarted,
    RestorePointFinished(bool),
    Started(usize),
    /// Another way of removing it begins, because the previous ones failed.
    Trying(usize, Method),
    /// Only its wizard is left to try, which waits for the others to end.
    Postponed(usize),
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
    /// Only one desktop can be read at a time.
    hidden: bool,
}

impl Lane {
    fn of(app: &App, quiet: bool) -> Self {
        let method = Method::of(app, quiet);
        Self {
            installer: matches!(
                app.installer,
                Installer::Msi
                    | Installer::InstallShield
                    | Installer::WixBundle
                    | Installer::Chocolatey
                    | Installer::Nvidia
                    | Installer::WinGet
            ),
            window: method == Method::Window,
            hidden: method == Method::Hidden,
        }
    }

    fn conflicts(self, other: Self) -> bool {
        (self.installer && other.installer)
            || (self.window && other.window)
            || (self.hidden && other.hidden)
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
    order.sort_by_key(|&index| (lanes[index].window, lanes[index].hidden));
    let queue = Mutex::new(Queue {
        waiting: order.into(),
        running: Vec::new(),
    });
    let changed = Condvar::new();

    let postponed = Mutex::new(Vec::new());

    let workers = options.parallel.clamp(1, 8).min(apps.len());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(index) = next(&queue, &changed, &lanes) {
                    let outcome = if control.stops(index) {
                        Outcome::Skipped
                    } else {
                        event(Event::Started(index));
                        let trying = |method| event(Event::Trying(index, method));
                        uninstall(&apps[index], options.quiet, &trying, &|| control.stops(index))
                    };
                    if options.last_resort && has_last_resort(&apps[index], options, &outcome) {
                        event(Event::Postponed(index));
                        postponed.lock().unwrap().push((index, outcome));
                    } else {
                        event(Event::Finished(index, outcome));
                    }
                    queue.lock().unwrap().running.retain(|(id, _)| *id != index);
                    changed.notify_all();
                }
            });
        }
    });

    // One at a time, and only now: they wait for the user, and the others do not have to.
    for (index, failure) in postponed.into_inner().unwrap() {
        let outcome = if control.stops(index) {
            Outcome::Skipped
        } else {
            event(Event::Started(index));
            event(Event::Trying(index, Method::Window));
            match follow_wizard(&apps[index], &|| control.stops(index)) {
                // It did not even open, so the reason why the others failed says more.
                Outcome::Failed(_) | Outcome::NoUninstaller => failure,
                outcome => outcome,
            }
        };
        event(Event::Finished(index, outcome));
    }
}

/// Whether the wizard of an uninstaller could still do what everything else could not.
fn has_last_resort(app: &App, options: Options, outcome: &Outcome) -> bool {
    !outcome.is_gone()
        && !is_refused(outcome)
        && !matches!(Method::of(app, options.quiet), Method::Window)
        && match app.source {
            Source::Desktop => true,
            // Otherwise its own window was already open.
            Source::Steam => matches!(outcome, Outcome::Failed(_)),
            _ => false,
        }
        && app.uninstall.is_some()
        && app.uninstall != app.quiet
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

/// Tells whether the user gave up on an item.
type Stopped<'a> = &'a (dyn Fn() -> bool + Sync);

fn uninstall(app: &App, quiet: bool, trying: &dyn Fn(Method), stopped: Stopped) -> Outcome {
    let failure = match Method::of(app, quiet) {
        Method::LeftoversOnly => return Outcome::NoUninstaller,
        Method::Direct if app.installer == Installer::Folder => return recycle_folder(app),
        Method::Direct => {
            return remove_directly(app, trying).unwrap_or(Outcome::NoUninstaller);
        }
        Method::Window => return follow_wizard(app, stopped),
        Method::Silent => match uninstall_silently(app, trying, stopped) {
            outcome if is_final(app, &outcome) => return outcome,
            outcome => outcome,
        },
        Method::Hidden => Outcome::Stuck,
    };
    let failure = match answer_wizard(app, trying, stopped) {
        Some(outcome) if is_final(app, &outcome) => return outcome,
        Some(outcome) => outcome,
        None => failure,
    };
    remove_directly(app, trying).unwrap_or(failure)
}

/// Whether there is no point in trying another way without the user.
fn is_final(app: &App, outcome: &Outcome) -> bool {
    outcome.is_gone()
        || is_refused(outcome)
        // It changes the computer for every user, and so would removing it directly.
        || *outcome == Outcome::NeedsAdmin
        // Only these know how to remove what they manage.
        || app.source != Source::Desktop
}

/// Whether it was the user who did not want to go on.
fn is_refused(outcome: &Outcome) -> bool {
    match outcome {
        Outcome::Skipped => true,
        // At the prompt for permission, which does not appear with administrator rights.
        Outcome::Cancelled => !process::is_elevated(),
        _ => false,
    }
}

fn uninstall_silently(app: &App, trying: &dyn Fn(Method), stopped: Stopped) -> Outcome {
    match app.installer {
        Installer::Msix => match discover::remove_package(app) {
            Ok(()) => Outcome::Removed,
            Err(error) => Outcome::Failed(error),
        },
        Installer::Steam => match discover::remove_game(app) {
            Some(Ok(())) => wait_until_gone(app, Duration::ZERO, stopped),
            Some(Err(error)) => Outcome::Failed(error.to_string()),
            None => {
                trying(Method::Window);
                follow_wizard(app, stopped)
            }
        },
        _ => {
            let Some(command) = &app.quiet else {
                return Outcome::Stuck;
            };
            let attempt = || in_turn(stopped, || execute(app, command, true, stopped));
            match (attempt(), &app.location) {
                // It does nothing while the application is open.
                (outcome, Some(folder))
                    if app.installer == Installer::Scoop
                        && !outcome.is_gone()
                        && !is_refused(&outcome) =>
                {
                    process::close_all(folder, Duration::from_secs(5));
                    attempt()
                }
                (outcome, _) => outcome,
            }
        }
    }
}

/// Runs the uninstaller for the user to follow. What they decide there is final.
fn follow_wizard(app: &App, stopped: Stopped) -> Outcome {
    let Some(command) = &app.uninstall else {
        return Outcome::NoUninstaller;
    };
    if app.installer == Installer::Steam {
        // Through the shell, or Steam itself would start as administrator when this program is.
        shell::open(&command.args);
        return wait_until_gone(app, Duration::from_secs(600), stopped);
    }
    in_turn(stopped, || execute(app, command, false, stopped))
}

/// Runs the uninstaller out of sight and answers it. Returns `None` when it has no wizard.
fn answer_wizard(app: &App, trying: &dyn Fn(Method), stopped: Stopped) -> Option<Outcome> {
    let command = app.uninstall.as_ref().filter(|command| app.quiet.as_ref() != Some(command))?;
    trying(Method::Hidden);
    let gone = || !discover::is_installed(app);
    Some(in_turn(stopped, || match hidden::run(command, &gone, stopped) {
        hidden::End::Finished { code, restart } => {
            let gone = || wait_until_gone(app, settle(code), stopped) == Outcome::Removed;
            Ok(match interpret(code, gone)? {
                Outcome::Removed | Outcome::StillInstalled if restart => Outcome::RestartNeeded,
                // It was not the user, so there was something it could not do.
                Outcome::Cancelled => Outcome::Stuck,
                outcome => outcome,
            })
        }
        hidden::End::Stuck => Ok(Outcome::Stuck),
        hidden::End::Stopped => Ok(Outcome::Skipped),
        hidden::End::NotStarted(error) => Ok(start_failure(&error)),
    }))
}

/// Removes an application without its uninstaller. Returns `None` when that would not be safe.
fn remove_directly(app: &App, trying: &dyn Fn(Method)) -> Option<Outcome> {
    if (app.needs_admin() && !process::is_elevated()) || direct::check(app).is_err() {
        return None;
    }
    trying(Method::Direct);
    match direct::remove(app) {
        Ok(()) if discover::is_installed(app) => Some(Outcome::StillInstalled),
        Ok(()) => Some(Outcome::Recycled),
        Err(direct::Error::Refused) => None,
        Err(direct::Error::Failed(error)) => Some(Outcome::Failed(error)),
    }
}

/// Windows Installer refuses to start while something else is being installed, so this repeats an
/// attempt until it is its turn.
fn in_turn(stopped: Stopped, mut attempt: impl FnMut() -> Result<Outcome, u32>) -> Outcome {
    for _ in 0..60 {
        let outcome = attempt();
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
            Ok(()) => Outcome::Recycled,
            Err(error) => Outcome::Failed(error.to_string()),
        },
        _ => Outcome::Protected,
    }
}

fn start_failure(error: &windows::core::Error) -> Outcome {
    if error.code() == ERROR_CANCELLED.to_hresult() {
        Outcome::Cancelled
    } else if error.code() == ERROR_ELEVATION_REQUIRED.to_hresult() {
        Outcome::NeedsAdmin
    } else {
        Outcome::Failed(error.message().to_string())
    }
}

const ANOTHER_INSTALLATION_RUNNING: u32 = 1618;

/// One that says it failed did, and what comes next should not wait.
fn settle(code: u32) -> Duration {
    if code == 0 { SETTLE } else { Duration::ZERO }
}

#[derive(Clone, Copy)]
struct Patience {
    alone: Duration,
    with_window: Duration,
}

/// Tells when a silent uninstaller stopped working without ending.
struct Watch {
    patience: Patience,
    activity: u64,
    still_since: Instant,
}

impl Watch {
    fn new(patience: Patience) -> Self {
        Self { patience, activity: 0, still_since: Instant::now() }
    }

    fn is_stuck(&mut self, tree: &Tree) -> bool {
        let activity = tree.activity();
        if activity != self.activity || !tree.is_observed() || process::is_installer_busy() {
            self.activity = activity;
            self.still_since = Instant::now();
        }
        let still = self.still_since.elapsed();
        still > self.patience.alone
            || (still > self.patience.with_window && tree.shows_window())
    }
}

/// Runs one command to the end. An error is an exit code that means failure. If it is `silent`,
/// nobody can help it, so it is given up on when it stops working.
fn execute(app: &App, command: &Command, silent: bool, stopped: Stopped) -> Result<Outcome, u32> {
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
    let mut watch = Watch::new(PATIENCE);
    let mut given_up = || {
        let end = if stopped() {
            Outcome::Skipped
        } else if silent && watch.is_stuck(&tree) {
            Outcome::Stuck
        } else {
            return None;
        };
        tree.kill();
        Some(if discover::is_installed(app) { end } else { Outcome::Removed })
    };
    let code = loop {
        if let Some(code) = tree.wait(POLL) {
            break code;
        }
        if let Some(end) = given_up() {
            return Ok(end);
        }
    };
    // The work may continue in a copy of the uninstaller. It is over when every process has
    // ended, or shortly after the application disappears: some open a web page to say goodbye,
    // and that browser would otherwise keep us waiting forever.
    let mut gone_since = None;
    while tree.has_descendants() {
        if let Some(end) = given_up() {
            return Ok(end);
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
    interpret(code, || match app.installer {
        // Their word is enough, except that Scoop also says yes when the application was open and
        // it did nothing.
        Installer::Chocolatey => code == 0,
        Installer::Scoop => {
            code == 0
                && !app.location.as_ref().is_some_and(|folder| folder.join("current").exists())
        }
        _ => wait_until_gone(app, settle(code), stopped) == Outcome::Removed,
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

fn wait_until_gone(app: &App, timeout: Duration, stopped: Stopped) -> Outcome {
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
    fn a_silent_uninstaller_that_stops_working_is_noticed() {
        let patience = |alone, with_window| Patience {
            alone: Duration::from_secs(alone),
            with_window: Duration::from_secs(with_window),
        };
        let waits = Tree::spawn(&Command::new("cmd.exe", "/c pause"), true).unwrap();
        let (mut short, mut long) = (Watch::new(patience(1, 90)), Watch::new(patience(90, 1)));
        let start = Instant::now();
        while !short.is_stuck(&waits) {
            assert!(start.elapsed() < Duration::from_secs(30));
            // It has no window, so only the other limit counts.
            assert!(!long.is_stuck(&waits));
            std::thread::sleep(POLL);
        }
        assert!(waits.wait(Duration::ZERO).is_none());
        waits.kill();
    }

    #[test]
    fn conflicting_uninstallers_never_overlap() {
        let msi = Lane { installer: true, ..Default::default() };
        let window = Lane { window: true, ..Default::default() };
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
            last_resort: true,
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
