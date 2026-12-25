use crate::command::Command;
use crate::platform::files;
use crate::platform::reg::{Hive, RegPath};
use crate::{App, Date, IconRef, Installer, Source};
use std::path::{Path, PathBuf};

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
