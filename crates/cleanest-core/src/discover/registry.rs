use crate::command::{self, Command};
use crate::platform::reg::{Hive, RegPath, last_write};
use crate::platform::{env, files};
use crate::uninstall::silent::{classify, silent};
use crate::{App, Date, IconRef, Installer, Scope, Source};
use std::path::{Path, PathBuf};
use windows_registry::Key;

pub const UNINSTALL_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";

pub fn scan() -> Vec<App> {
    [Hive::Machine, Hive::Machine32, Hive::User]
        .into_iter()
        .flat_map(|hive| {
            let root = RegPath::new(hive, UNINSTALL_KEY);
            root.keys()
                .into_iter()
                .filter_map(move |name| read(&root.join(&name)))
        })
        .collect()
}

/// Whether the application is still registered, that is, its uninstaller did not complete.
pub fn still_registered(app: &App) -> bool {
    app.registry.as_ref().is_some_and(|path| {
        path.open()
            .is_ok_and(|key| key.get_string("DisplayName").is_ok())
    })
}

fn text(key: &Key, name: &str) -> Option<String> {
    let value = key.get_string(name).ok()?;
    let value = value.trim_matches(['\0', ' ', '\t']);
    (!value.is_empty()).then(|| value.to_string())
}

fn flag(key: &Key, name: &str) -> bool {
    key.get_u32(name).is_ok_and(|value| value != 0)
}

fn read(path: &RegPath) -> Option<App> {
    let key = path.open().ok()?;
    let name = text(&key, "DisplayName")?;
    let id = format!("reg:{path}");
    let mut app = App::new(id, name, Source::Desktop);
    app.scope = match path.hive {
        Hive::User => Scope::User,
        Hive::Machine | Hive::Machine32 => Scope::Machine,
    };
    app.publisher = text(&key, "Publisher").unwrap_or_default();
    app.version = text(&key, "DisplayVersion").unwrap_or_default();
    app.website = text(&key, "URLInfoAbout").filter(|url| url.starts_with("http"));
    app.size = key
        .get_u32("EstimatedSize")
        .ok()
        .filter(|&kilobytes| kilobytes > 0)
        .map(|kilobytes| u64::from(kilobytes) * 1024);
    app.installed = text(&key, "InstallDate")
        .and_then(|date| Date::parse_compact(&date))
        .or_else(|| last_write(&key).and_then(Date::from_filetime));
    app.system = flag(&key, "SystemComponent");
    app.protected = flag(&key, "NoRemove");
    app.update = text(&key, "ParentKeyName").is_some()
        || text(&key, "ReleaseType")
            .is_some_and(|kind| kind.contains("Update") || kind.contains("Hotfix"));

    app.uninstall = text(&key, "UninstallString").and_then(|text| Command::parse(&text));
    app.quiet = text(&key, "QuietUninstallString").and_then(|text| Command::parse(&text));

    let product = command::is_guid(path.leaf())
        .then(|| path.leaf().to_string())
        .filter(|_| {
            flag(&key, "WindowsInstaller")
                || app.uninstall.as_ref().is_some_and(Command::is_msiexec)
        })
        .or_else(|| {
            let uninstall = app.uninstall.as_ref()?;
            uninstall
                .is_msiexec()
                .then(|| command::find_guid(&uninstall.args).map(str::to_string))
                .flatten()
        });
    if let Some(product) = product {
        app.installer = Installer::Msi;
        // `UninstallString` often says /I, which opens the maintenance window instead.
        app.uninstall = Some(command::msi(&product, false));
        app.quiet = Some(command::msi(&product, true));
    } else {
        let bundle = text(&key, "BundleCachePath").is_some()
            || key.get_multi_string("BundleUpgradeCode").is_ok();
        if let Some(uninstall) = &app.uninstall {
            app.installer = if bundle {
                Installer::WixBundle
            } else {
                classify(uninstall)
            };
            if app.quiet.is_none() {
                app.quiet = silent(app.installer, uninstall);
            }
            app.broken = uninstall.is_missing();
        } else if app.quiet.is_some() {
            app.uninstall.clone_from(&app.quiet);
        } else {
            // Windows itself does not list entries that have no way to be removed.
            app.broken = true;
            app.system = true;
        }
    }

    let icon = text(&key, "DisplayIcon").and_then(|text| parse_icon(&env::expand(&text)));
    app.location = text(&key, "InstallLocation")
        .map(|text| PathBuf::from(env::expand(text.trim_matches('"'))))
        .filter(|path| path.is_dir() && !files::is_protected(path))
        .or_else(|| infer_location(&app, icon.as_ref()));
    app.icon = icon.or_else(|| {
        let folder = app.location.as_deref()?;
        main_program(folder, &app.name).map(|program| IconRef::Resource(program, 0))
    });
    app.registry = Some(path.clone());
    Some(app)
}

/// Parses `path[,index]`.
fn parse_icon(text: &str) -> Option<IconRef> {
    let text = text.trim();
    let (path, index) = match text.rsplit_once(',') {
        Some((path, index)) if index.trim().parse::<i32>().is_ok() => {
            (path, index.trim().parse().unwrap_or(0))
        }
        _ => (text, 0),
    };
    let path = PathBuf::from(path.trim().trim_matches('"'));
    path.is_file().then_some(IconRef::Resource(path, index))
}

/// Guesses the folder from the uninstaller or icon when the installer did not record it.
fn infer_location(app: &App, icon: Option<&IconRef>) -> Option<PathBuf> {
    let uninstaller = app
        .uninstall
        .as_ref()
        .filter(|command| !command.is_msiexec() && command.program.is_absolute())
        .map(|command| command.program.as_path());
    let icon = icon.map(|icon| match icon {
        IconRef::Image(path) | IconRef::Resource(path, _) => path.as_path(),
    });
    let cached = [
        r"\package cache\",
        r"\installshield installation information\",
        r"\windows\installer\",
        r"\temp\",
    ];
    uninstaller
        .into_iter()
        .chain(icon)
        .filter(|path| {
            let key = files::key(path);
            !cached.iter().any(|folder| key.contains(folder))
        })
        .filter_map(|path| {
            let mut folder = path.parent()?;
            // Uninstallers often live in a subfolder of the application.
            let name = folder.file_name()?.to_string_lossy().to_lowercase();
            if ["uninstall", "uninst", "uninstaller", "bin", "_uninst"].contains(&name.as_str()) {
                folder = folder.parent()?;
            }
            Some(folder.to_path_buf())
        })
        .find(|folder| folder.is_dir() && !files::is_protected(folder))
}

/// The program in a folder that most likely represents the application.
pub fn main_program(folder: &Path, name: &str) -> Option<PathBuf> {
    let pattern = crate::names::Pattern::new(name, "");
    let programs = files::find_files(folder, &["exe"], 1, 60);
    programs
        .into_iter()
        .filter(|path| {
            let stem = stem(path);
            !["unins", "setup", "update", "crash", "helper", "install"]
                .iter()
                .any(|word| stem.contains(word))
        })
        .max_by_key(|path| {
            let size = path.metadata().map_or(0, |metadata| metadata.len());
            let depth = path.components().count();
            (pattern.compare(&stem(path)), std::cmp::Reverse(depth), size)
        })
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scanning_this_computer_works() {
        for app in scan() {
            assert!(!app.name.is_empty());
            assert!(app.registry.is_some());
            if let Some(location) = &app.location {
                assert!(!files::is_protected(location), "{}", location.display());
            }
        }
    }
}
