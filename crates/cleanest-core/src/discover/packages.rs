//! Applications managed by Scoop and Chocolatey.

use crate::command::Command;
use crate::platform::{env, files};
use crate::{App, Date, IconRef, Installer, Scope, Source};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub fn scoop() -> Vec<App> {
    let user = env::var("SCOOP")
        .or_else(|| env::var("USERPROFILE").map(|path| path.join("scoop")))
        .map(|path| (path, Scope::User));
    let machine = env::var("SCOOP_GLOBAL")
        .or_else(|| env::var("ProgramData").map(|path| path.join("scoop")))
        .map(|path| (path, Scope::Machine));
    [user, machine]
        .into_iter()
        .flatten()
        .flat_map(|(root, scope)| {
            files::subfolders(&root.join("apps"))
                .into_iter()
                .filter_map(move |folder| read_scoop(folder, scope))
        })
        .collect()
}

fn read_scoop(folder: PathBuf, scope: Scope) -> Option<App> {
    let name = folder.file_name()?.to_string_lossy().into_owned();
    let current = folder.join("current");
    let manifest = std::fs::read_to_string(current.join("manifest.json")).ok()?;
    let manifest = serde_json::from_str::<serde_json::Value>(&manifest).ok()?;
    let text = |field: &str| manifest[field].as_str().unwrap_or_default().to_string();
    let mut app = App::new(format!("scoop:{name}"), &name, Source::Scoop);
    app.installer = Installer::Scoop;
    app.scope = scope;
    app.version = text("version");
    app.website = Some(text("homepage")).filter(|url| url.starts_with("http"));
    app.installed = modified(&current);
    // Scoop is a script, so it has no executable to start directly.
    let global = if scope == Scope::Machine { " --global" } else { "" };
    let command = Command::new("cmd.exe", format!("/d /c scoop uninstall{global} {name}"));
    app.uninstall = Some(command.clone());
    app.quiet = Some(command);
    app.icon = super::registry::main_program(&current, &name)
        .map(|program| IconRef::Resource(program, 0));
    app.system = name == "scoop";
    app.location = Some(folder);
    Some(app)
}

pub fn chocolatey() -> Vec<App> {
    let Some(root) = env::var("ChocolateyInstall")
        .or_else(|| env::var("ProgramData").map(|path| path.join("chocolatey")))
        .filter(|path| path.join("choco.exe").is_file())
    else {
        return Vec::new();
    };
    files::subfolders(&root.join("lib"))
        .into_iter()
        .filter_map(|folder| read_chocolatey(&root, folder))
        .collect()
}

fn read_chocolatey(root: &Path, folder: PathBuf) -> Option<App> {
    let spec = files::find_files(&folder, &["nuspec"], 0, 1).pop()?;
    let spec = std::fs::read_to_string(spec).ok()?;
    let id = element(&spec, "id")?;
    let title = element(&spec, "title").unwrap_or_else(|| id.clone());
    let mut app = App::new(format!("choco:{id}"), title, Source::Chocolatey);
    app.installer = Installer::Chocolatey;
    app.publisher = element(&spec, "authors").unwrap_or_default();
    app.version = element(&spec, "version").unwrap_or_default();
    app.website = element(&spec, "projectUrl");
    app.installed = modified(&folder);
    let program = root.join("choco.exe");
    app.uninstall = Some(Command::new(&program, format!("uninstall {id}")));
    app.quiet = Some(Command::new(&program, format!("uninstall {id} -y")));
    app.system = id == "chocolatey" || id.ends_with(".extension");
    app.location = Some(folder);
    Some(app)
}

/// Whether the package folder is still there.
pub fn is_installed(app: &App) -> bool {
    app.location.as_deref().is_some_and(Path::is_dir)
}

fn modified(path: &Path) -> Option<Date> {
    let time = path.metadata().ok()?.modified().ok()?;
    let seconds = time.duration_since(UNIX_EPOCH).ok()?.as_secs();
    Date::from_unix(i64::try_from(seconds).ok()?)
}

/// The text of the first element with this name. Package specs are too simple to need more.
fn element(xml: &str, name: &str) -> Option<String> {
    let start = xml.find(&format!("<{name}>"))? + name.len() + 2;
    let end = start + xml[start..].find(&format!("</{name}>"))?;
    let text = xml[start..end]
        .trim()
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&");
    (!text.is_empty()).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elements() {
        let xml = "<package><id>tool</id><title> A &amp; B </title><authors></authors></package>";
        assert_eq!(element(xml, "id").as_deref(), Some("tool"));
        assert_eq!(element(xml, "title").as_deref(), Some("A & B"));
        assert_eq!(element(xml, "authors"), None);
        assert_eq!(element(xml, "version"), None);
    }
}
