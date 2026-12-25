use crate::command::Command;
use crate::names::{Match, Pattern, is_publisher};
use crate::platform::reg::{Hive, RegPath};
use crate::platform::{env, files};
use crate::{App, Cancel, IconRef, Installer, Scope, Source};
use std::path::{Path, PathBuf};

/// Finds programs in the usual install folders that nothing has registered.
pub fn scan(known: &[App], cancel: &Cancel) -> Vec<App> {
    let locations = known
        .iter()
        .flat_map(|app| {
            let uninstaller = app
                .uninstall
                .as_ref()
                .and_then(|command| command.program.parent())
                .filter(|folder| folder.is_absolute())
                .map(Path::to_path_buf);
            app.location.clone().into_iter().chain(uninstaller)
        })
        .collect::<Vec<PathBuf>>();
    // Windows Installer packages often record no location, so names are the only clue.
    let unlocated = known
        .iter()
        .filter(|app| app.location.is_none())
        .map(|app| Unlocated {
            pattern: Pattern::new(&app.name, &app.publisher),
            publisher: app.publisher.clone(),
        })
        .collect::<Vec<_>>();
    let services = service_programs();

    env::program_roots()
        .iter()
        .flat_map(|root| files::subfolders(root))
        .filter(|_| !cancel.is_cancelled())
        .filter(|folder| !files::is_protected(folder))
        .filter(|folder| {
            !locations
                .iter()
                .any(|known| files::is_within(known, folder) || files::is_within(folder, known))
        })
        // A folder that runs a service was installed by something, so it is not portable.
        .filter(|folder| !services.iter().any(|path| files::is_within(path, folder)))
        .filter_map(|folder| read(folder, &unlocated))
        .collect()
}

/// A registered application that does not say where it is.
struct Unlocated {
    pattern: Pattern,
    publisher: String,
}

fn service_programs() -> Vec<PathBuf> {
    let root = RegPath::new(Hive::Machine, r"SYSTEM\CurrentControlSet\Services");
    root.keys()
        .into_iter()
        .filter_map(|name| {
            let key = root.join(&name).open().ok()?;
            let path = env::expand(&key.get_string("ImagePath").ok()?);
            Some(Command::parse(&path)?.program)
        })
        .collect()
}

fn read(folder: PathBuf, unlocated: &[Unlocated]) -> Option<App> {
    let name = folder.file_name()?.to_string_lossy().into_owned();
    if files::is_shared_name(&name)
        || unlocated.iter().any(|app| {
            app.pattern.compare(&name) != Match::None || is_publisher(&name, &app.publisher)
        })
    {
        return None;
    }
    let program = super::registry::main_program(&folder, &name)?;
    let info = files::version_info(&program).unwrap_or_default();
    // Either a component of Windows, or possibly part of an application that is registered
    // without a location. Offering to recycle that would break it.
    if info.company.starts_with("Microsoft")
        || (!info.company.is_empty()
            && unlocated
                .iter()
                .any(|app| is_publisher(&info.company, &app.publisher)))
    {
        return None;
    }
    let mut app = App::new(
        format!("folder:{}", files::key(&folder)),
        name,
        Source::Portable,
    );
    app.installer = Installer::Folder;
    app.publisher = info.company;
    app.version = info.version;
    app.scope = if env::var("LOCALAPPDATA").is_some_and(|local| files::is_within(&folder, &local)) {
        Scope::User
    } else {
        Scope::Machine
    };
    app.icon = Some(IconRef::Resource(program, 0));
    app.location = Some(folder);
    Some(app)
}
