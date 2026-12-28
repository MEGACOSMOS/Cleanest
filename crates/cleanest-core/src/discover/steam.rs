use super::UNINSTALL_KEY;
use crate::command::Command;
use crate::leftovers::Backup;
use crate::platform::reg::{Hive, RegPath};
use crate::platform::{files, process, shell};
use crate::{App, Date, IconRef, Installer, Source};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub fn scan() -> Vec<App> {
    let Some(steam) = install_path() else {
        return Vec::new();
    };
    let mut libraries = vec![steam.clone()];
    if let Ok(text) = std::fs::read_to_string(steam.join(r"steamapps\libraryfolders.vdf")) {
        for (key, value) in pairs(&text) {
            let path = PathBuf::from(value);
            if key == "path" && !libraries.iter().any(|known| files::key(known) == files::key(&path))
            {
                libraries.push(path);
            }
        }
    }
    libraries
        .iter()
        .flat_map(|library| {
            let folder = library.join("steamapps");
            files::find_files(&folder, &["acf"], 0, 5000)
                .into_iter()
                .filter_map(|manifest| read(&steam, &folder, &manifest))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn install_path() -> Option<PathBuf> {
    let user = RegPath::new(Hive::User, r"Software\Valve\Steam");
    let path = user.open().ok()?.get_string("SteamPath").ok()?;
    let path = PathBuf::from(path.replace('/', "\\"));
    path.is_dir().then_some(path)
}

fn read(steam: &Path, folder: &Path, manifest: &Path) -> Option<App> {
    let text = std::fs::read_to_string(manifest).ok()?;
    let pairs = pairs(&text);
    let find = |name: &str| {
        pairs
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
            .filter(|value| !value.is_empty())
    };
    let id = find("appid")?;
    let mut app = App::new(format!("steam:{id}"), find("name")?, Source::Steam);
    app.installer = Installer::Steam;
    app.size = find("SizeOnDisk")
        .and_then(|size| size.parse().ok())
        .filter(|&size| size > 0);
    app.installed = find("LastUpdated")
        .and_then(|time| time.parse().ok())
        .and_then(Date::from_unix);
    app.location = find("installdir")
        .map(|name| folder.join("common").join(name))
        .filter(|path| path.is_dir());
    app.uninstall = Some(Command::new(
        steam.join("steam.exe"),
        format!("steam://uninstall/{id}"),
    ));
    app.website = Some(format!("https://store.steampowered.com/app/{id}"));
    // Shared redistributables that Steam manages by itself.
    app.system = id == "228980";
    app.icon = app
        .location
        .as_deref()
        .and_then(|folder| super::registry::main_program(folder, &app.name))
        .map(|program| IconRef::Resource(program, 0));
    Some(app)
}

/// Deletes the files of a game, as Steam itself does, and what tells Steam that they are there.
///
/// Returns `None` when only Steam can tell what belongs to it.
pub fn remove(app: &App) -> Option<std::io::Result<()>> {
    let id = app.id.strip_prefix("steam:")?;
    let folder = app.location.as_deref()?;
    let library = library_of(folder)?;
    let manifest = library.join(format!("appmanifest_{id}.acf"));
    if files::is_protected(folder) || !manifest.is_file() {
        return None;
    }
    // Some games live in the folder of another one.
    let name = folder.file_name()?.to_string_lossy();
    let shared = files::find_files(library, &["acf"], 0, 5000)
        .into_iter()
        .filter(|other| *other != manifest)
        .filter_map(|other| std::fs::read_to_string(other).ok())
        .any(|text| {
            pairs(&text).iter().any(|(key, value)| {
                key.eq_ignore_ascii_case("installdir") && value.eq_ignore_ascii_case(&name)
            })
        });
    if shared {
        return None;
    }
    process::close_all(folder, Duration::from_secs(5));
    Some(shell::delete(folder, false).and_then(|()| {
        for extra in [
            format!(r"downloading\{id}"),
            format!(r"shadercache\{id}"),
            format!(r"workshop\content\{id}"),
            format!(r"workshop\appworkshop_{id}.acf"),
        ] {
            let path = library.join(extra);
            if path.exists() {
                _ = shell::delete(&path, false);
            }
        }
        std::fs::remove_file(&manifest)?;
        // Without the game, its entry in Settings would only open Steam.
        let mut backup = Backup::default();
        for hive in [Hive::Machine, Hive::Machine32, Hive::User] {
            let key = RegPath::new(hive, format!(r"{UNINSTALL_KEY}\Steam App {id}"));
            if key.exists() && backup.save(&key).is_ok() {
                _ = key.delete_tree();
            }
        }
        Ok(())
    }))
}

/// The `steamapps` folder that a game is in, if it is where Steam puts them.
fn library_of(folder: &Path) -> Option<&Path> {
    let named = |folder: &Path, name: &str| {
        folder.file_name().is_some_and(|found| found.eq_ignore_ascii_case(name))
    };
    let common = folder.parent().filter(|parent| named(parent, "common"))?;
    common.parent().filter(|parent| named(parent, "steamapps"))
}

/// Whether Steam still has the game installed.
pub fn is_installed(app: &App) -> bool {
    let Some(id) = app.id.strip_prefix("steam:") else {
        return false;
    };
    app.location
        .as_deref()
        .and_then(|location| location.parent()?.parent())
        .is_some_and(|folder| folder.join(format!("appmanifest_{id}.acf")).is_file())
}

/// The key and value pairs of a Valve KeyValues file, ignoring how they are nested.
fn pairs(text: &str) -> Vec<(String, String)> {
    let mut result = Vec::new();
    let mut key = None::<String>;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut token = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => token.extend(chars.next()),
                        c => token.push(c),
                    }
                }
                match key.take() {
                    Some(key) => result.push((key, token)),
                    None => key = Some(token),
                }
            }
            // The previous token named a section.
            '{' | '}' => key = None,
            _ => {}
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_a_game_leaves_the_others() {
        let root = std::env::temp_dir().join(format!("cleanest-steam-{}", std::process::id()));
        let library = root.join("steamapps");
        // The third one lives in the folder of the second one.
        for (id, folder) in [("41", "First"), ("42", "Second"), ("43", "second")] {
            std::fs::create_dir_all(library.join("common").join(folder).join("data")).unwrap();
            let text = format!(
                r#""AppState" {{ "appid" "{id}" "name" "{folder}" "installdir" "{folder}" }}"#
            );
            std::fs::write(library.join(format!("appmanifest_{id}.acf")), text).unwrap();
        }
        std::fs::create_dir_all(library.join(r"shadercache\41")).unwrap();
        let game = |id: &str| {
            read(&root, &library, &library.join(format!("appmanifest_{id}.acf"))).unwrap()
        };
        let (first, second) = (game("41"), game("42"));
        let mut elsewhere = first.clone();
        elsewhere.location = Some(root.join("First"));

        let left_to_steam = remove(&second).is_none() && remove(&elsewhere).is_none();
        let removed = remove(&first);
        let gone = !is_installed(&first) && !library.join(r"common\First").exists();
        let extras_gone = !library.join(r"shadercache\41").exists();
        let kept = is_installed(&second) && library.join(r"common\Second\data").exists();
        std::fs::remove_dir_all(&root).unwrap();
        assert!(matches!(removed, Some(Ok(()))), "{removed:?}");
        assert!(left_to_steam && gone && extras_gone && kept);
    }

    #[test]
    fn key_values() {
        let text = r#""AppState"
{
    "appid"  "42"
    "name"   "A \"Quoted\" Game"
    "UserConfig" { "language" "english" }
    "path" "D:\\Games\\Steam"
}"#;
        let pairs = pairs(text);
        let find = |name: &str| pairs.iter().find(|(key, _)| key == name).unwrap().1.clone();
        assert_eq!(find("appid"), "42");
        assert_eq!(find("name"), "A \"Quoted\" Game");
        assert_eq!(find("language"), "english");
        assert_eq!(find("path"), r"D:\Games\Steam");
    }
}
