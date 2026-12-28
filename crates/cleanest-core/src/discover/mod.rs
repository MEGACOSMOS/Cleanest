//! Finding installed applications.
//!
//! Every source runs on its own thread and fails independently: a broken package manager must
//! not hide everything else.

mod packages;
mod portable;
mod registry;
mod steam;
mod store;

use crate::platform::files;
use crate::{App, Cancel, Source};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

pub use registry::{UNINSTALL_KEY, still_registered};
pub use steam::remove as remove_game;
pub use store::remove_package;

/// Whether the application is still there, asked of whichever source manages it.
pub fn is_installed(app: &App) -> bool {
    match app.source {
        Source::Desktop => still_registered(app),
        Source::Store => store::is_installed(app),
        Source::Steam => steam::is_installed(app),
        Source::Scoop | Source::Chocolatey | Source::Portable => packages::is_installed(app),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub store: bool,
    pub portable: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            store: true,
            portable: true,
        }
    }
}

/// Lists installed applications sorted by name. Sizes may be missing: see [`measure`].
pub fn scan(options: Options, cancel: &Cancel) -> Vec<App> {
    let mut apps = std::thread::scope(|scope| {
        let mut sources = vec![
            scope.spawn(registry::scan),
            scope.spawn(steam::scan),
            scope.spawn(packages::scoop),
            scope.spawn(packages::chocolatey),
        ];
        if options.store {
            sources.push(scope.spawn(store::scan));
        }
        sources
            .into_iter()
            .flat_map(|source| source.join().unwrap_or_default())
            .collect::<Vec<_>>()
    });
    if cancel.is_cancelled() {
        return Vec::new();
    }
    merge(&mut apps);
    if options.portable {
        let found = portable::scan(&apps, cancel);
        apps.extend(found);
    }
    // Removing this very program halfway through its own work would not end well.
    if let Ok(program) = std::env::current_exe() {
        protect(&mut apps, &program);
    }
    apps.sort_by_cached_key(|app| (app.name.to_lowercase(), app.id.clone()));
    apps
}

/// Marks the application that `program` belongs to, so that it cannot be selected.
fn protect(apps: &mut [App], program: &Path) {
    for app in apps {
        app.protected |= app
            .location
            .as_ref()
            .is_some_and(|folder| files::is_within(program, folder));
    }
}

/// Removes entries that describe the same installation.
fn merge(apps: &mut Vec<App>) {
    // Steam also registers its games with Windows. Keep one entry, with the better icon.
    let steam_icons = apps
        .iter()
        .filter(|app| app.source == Source::Desktop)
        .filter_map(|app| {
            let id = app.registry.as_ref()?.leaf().strip_prefix("Steam App ")?;
            Some((format!("steam:{id}"), app.icon.clone()))
        })
        .collect::<HashMap<_, _>>();
    let steam = apps
        .iter()
        .filter(|app| app.source == Source::Steam)
        .map(|app| app.id.clone())
        .collect::<HashSet<_>>();
    apps.retain(|app| {
        let registered = app
            .registry
            .as_ref()
            .and_then(|key| key.leaf().strip_prefix("Steam App "));
        app.source != Source::Desktop
            || registered.is_none_or(|id| !steam.contains(&format!("steam:{id}")))
    });
    for app in apps.iter_mut() {
        if let Some(Some(icon)) = steam_icons.get(&app.id) {
            app.icon = Some(icon.clone());
        }
    }

    // Some installers register in both the 32-bit and 64-bit views, or per user and machine.
    let mut seen = HashSet::new();
    apps.retain(|app| {
        let Some(command) = &app.uninstall else {
            return true;
        };
        seen.insert((
            app.name.to_lowercase(),
            app.version.clone(),
            files::key(&command.program),
            command.args.to_lowercase(),
        ))
    });
}

/// Measures applications whose installer did not report a size, calling back for each one.
pub fn measure(apps: &[(String, PathBuf)], cancel: &Cancel, done: impl Fn(&str, u64) + Sync) {
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(2, |count| count.get().clamp(2, 6));
    // Several applications can share a folder; measure it only once.
    let known = Mutex::new(HashMap::<String, u64>::new());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some((id, path)) = apps.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let key = files::key(path);
                    let cached = known.lock().unwrap().get(&key).copied();
                    let size = match cached {
                        Some(size) => size,
                        None => match files::folder_size(path, cancel) {
                            Some(size) => size,
                            None => return,
                        },
                    };
                    known.lock().unwrap().insert(key, size);
                    if size > 0 {
                        done(id, size);
                    }
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Command;
    use crate::platform::reg::{Hive, RegPath};

    #[test]
    fn the_running_program_cannot_be_selected() {
        let mut own = App::new("reg:1", "Own", Source::Desktop);
        own.location = Some(r"C:\Apps\Own".into());
        let mut other = App::new("reg:2", "Other", Source::Desktop);
        other.location = Some(r"C:\Apps\Own Tools".into());
        let unknown = App::new("reg:3", "Unknown", Source::Desktop);
        let mut apps = [own, other, unknown];
        protect(&mut apps, Path::new(r"c:\apps\own\own.exe"));
        assert_eq!(apps.map(|app| app.protected), [true, false, false]);
    }

    #[test]
    fn steam_games_and_duplicates_are_merged() {
        let mut registered = App::new("reg:1", "Some Game", Source::Desktop);
        registered.registry = Some(RegPath::new(Hive::Machine, r"X\Steam App 42"));
        registered.icon = Some(crate::IconRef::Image("game.ico".into()));
        let steam = App::new("steam:42", "Some Game", Source::Steam);
        let mut native = App::new("reg:2", "Tool", Source::Desktop);
        native.uninstall = Some(Command::new(r"C:\Tool\un.exe", ""));
        let mut twin = native.clone();
        twin.id = "reg:3".into();

        let mut apps = vec![registered, steam, native, twin];
        merge(&mut apps);
        let ids = apps.iter().map(|app| app.id.as_str()).collect::<Vec<_>>();
        assert_eq!(ids, ["steam:42", "reg:2"]);
        assert!(apps[0].icon.is_some());
    }
}
