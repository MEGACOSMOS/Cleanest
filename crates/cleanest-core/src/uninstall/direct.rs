//! Removing an application without its uninstaller, for when there is none or it does not work.
//!
//! The folder goes to the Recycle Bin, and what points to it goes away. This is only right when
//! everything the application has is in that folder, so whenever there is a doubt it is refused.

use crate::leftovers::{self, Backup};
use crate::names::{self, Match, Pattern};
use crate::platform::{com, env, files, process, services, shell, tasks};
use crate::{App, Cancel, Installer, Source, discover};
use std::io;
use std::path::Path;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// Security software, VPNs and drivers change Windows in ways only their uninstaller undoes.
    PartOfWindows,
    /// Other applications use the folder.
    Shared,
    /// Nothing proves that the folder is only of this application.
    Unsure,
}

#[derive(Debug)]
pub enum Error {
    Refused,
    Failed(String),
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Failed(error.to_string())
    }
}

/// Words that give away security software, VPNs and drivers, in any part of a name.
const DEEP: &[&str] = &[
    "vpn", "virus", "malware", "firewall", "driver", "treiber", "pilote", "controlador",
    "stuurprogramma", "sterownik", "драйвер", "ドライバ", "驱动", "驅動",
];

/// The same, for makers and products that would otherwise be found inside other words.
const DEEP_NAMES: &[&str] = &[
    "avast", "avg", "avira", "bitdefender", "eset", "kaspersky", "mcafee", "trellix", "norton",
    "symantec", "sophos", "trend micro", "f-secure", "withsecure", "webroot", "panda", "comodo",
    "crowdstrike", "sentinel", "g data", "dr.web", "zonealarm", "emsisoft", "cylance", "vipre",
    "spybot", "endpoint", "internet security", "total security", "wireguard", "tailscale",
    "zerotier", "hamachi", "windscribe", "tunnelbear", "globalprotect", "anyconnect", "warp",
    "proxifier", "chipset", "bios", "firmware",
];

/// The folder that can be removed, going by the application alone.
pub fn check(app: &App) -> Result<&Path, Refusal> {
    let folder = app.location.as_deref().ok_or(Refusal::Unsure)?;
    if app.source != Source::Desktop
        || app.registry.is_none()
        || app.system
        || app.update
        || app.protected
    {
        return Err(Refusal::Unsure);
    }
    let text = format!("{} {}", app.name, app.publisher).to_lowercase();
    if app.installer == Installer::Nvidia
        || DEEP.iter().any(|word| text.contains(word))
        || names::mentions(&text, DEEP_NAMES)
        || !files::find_files(folder, &["sys"], 4, 1).is_empty()
    {
        return Err(Refusal::PartOfWindows);
    }
    if files::is_protected(folder)
        || env::common_roots().iter().any(|root| files::is_within(folder, root))
    {
        return Err(Refusal::Shared);
    }
    // What is deleted through a link is somewhere else.
    let is_link = folder.symlink_metadata().is_ok_and(|metadata| files::is_link(&metadata));
    if is_link || !belongs_to(folder, app) {
        return Err(Refusal::Unsure);
    }
    Ok(folder)
}

/// Whether a folder has the name of the application, or else nothing but its programs.
fn belongs_to(folder: &Path, app: &App) -> bool {
    let Some(name) = folder.file_name().map(|name| name.to_string_lossy()) else {
        return false;
    };
    let pattern = Pattern::new(&app.name, &app.publisher);
    if names::is_publisher(&name, &app.publisher) && pattern.compare(&name) != Match::Same {
        return false;
    }
    if pattern.compare(&name) == Match::Same {
        return true;
    }
    let products = files::find_files(folder, &["exe"], 0, 50)
        .iter()
        .filter_map(|program| files::version_info(program))
        .map(|info| pattern.compare(&info.product))
        .collect::<Vec<_>>();
    products.contains(&Match::Same) && !products.contains(&Match::None)
}

/// What only the rest of the computer can tell.
fn check_others(app: &App, folder: &Path, installed: &[App]) -> Result<(), Refusal> {
    let shared = installed.iter().filter(|other| other.id != app.id).any(|other| {
        let uninstaller = other.uninstall.as_ref().map(|command| command.program.as_path());
        other
            .location
            .as_deref()
            .is_some_and(|used| files::is_within(used, folder) || files::is_within(folder, used))
            || uninstaller.is_some_and(|program| files::is_within(program, folder))
    });
    if shared {
        return Err(Refusal::Shared);
    }
    let is_maker = |driver: &Path| {
        files::is_within(driver, folder)
            || (!app.publisher.is_empty()
                && files::version_info(driver)
                    .is_some_and(|info| names::is_publisher(&info.company, &app.publisher)))
    };
    if services::drivers().any(|driver| is_maker(&driver)) {
        return Err(Refusal::PartOfWindows);
    }
    Ok(())
}

/// Removes an application, or leaves everything as it was.
pub fn remove(app: &App) -> Result<(), Error> {
    let folder = check(app).map_err(|_| Error::Refused)?;
    let options = discover::Options { store: false, portable: false };
    let installed = discover::scan(options, &Cancel::new());
    check_others(app, folder, &installed).map_err(|_| Error::Refused)?;
    remove_folder(app, folder, true, Backup::default())
}

fn remove_folder(
    app: &App,
    folder: &Path,
    recycle: bool,
    mut backup: Backup,
) -> Result<(), Error> {
    let _com = com::Apartment::enter();
    let shortcuts = leftovers::shortcuts()
        .into_iter()
        .filter(|(_, target)| files::is_within(target, folder))
        .map(|(shortcut, _)| shortcut)
        .collect::<Vec<_>>();
    let services = services::within(folder);
    let tasks = tasks::within(folder);

    // Nothing is touched before there is a copy of everything that has one.
    if let Some(entry) = app.registry.as_ref().filter(|entry| entry.exists()) {
        backup.save(entry)?;
    }
    for service in &services {
        backup.save(&services::key(service))?;
    }
    for (task, definition) in &tasks {
        backup.save_task(task, definition)?;
    }

    let stopped = services
        .iter()
        .filter(|service| services::stop(service, Duration::from_secs(20)).unwrap_or(false))
        .collect::<Vec<_>>();
    process::close_all(folder, Duration::from_secs(5));
    if folder.exists()
        && let Err(error) = delete(folder, recycle)
    {
        for service in stopped {
            _ = services::start(service);
        }
        return Err(error.into());
    }

    let roots = env::leftover_roots();
    leftovers::remove_empty_parents(folder, &roots);
    for service in &services {
        _ = services::delete(service);
    }
    for (task, _) in &tasks {
        _ = tasks::delete(task);
    }
    for shortcut in &shortcuts {
        if shell::delete(shortcut, recycle).is_ok() {
            leftovers::remove_empty_parents(shortcut, &roots);
        }
    }
    if let Some(entry) = app.registry.as_ref().filter(|entry| entry.exists()) {
        entry.delete_tree().map_err(io::Error::from)?;
    }
    Ok(())
}

/// Files can stay in use for a moment after their program ends.
fn delete(folder: &Path, recycle: bool) -> io::Result<()> {
    let mut attempts = 0;
    loop {
        match shell::delete(folder, recycle) {
            Err(_) if attempts < 4 && folder.exists() => attempts += 1,
            result => return result,
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::reg::{Hive, RegPath};
    use std::path::PathBuf;

    fn app(name: &str, publisher: &str, folder: &str) -> App {
        let mut app = App::new(name, name, Source::Desktop);
        app.publisher = publisher.into();
        app.location = Some(folder.into());
        app.registry = Some(RegPath::new(Hive::User, r"Software\CleanestTest\none"));
        app
    }

    #[test]
    fn refuses_whatever_is_not_certain() {
        let programs = env::var("ProgramFiles").unwrap();
        let place = |name: &str| programs.join(name).display().to_string();
        for (name, publisher, folder, expected) in [
            ("Contoso Paint 3.1", "Contoso", "Contoso Paint", Ok(())),
            ("Contoso Paint", "Contoso", r"Contoso\Paint", Ok(())),
            ("Contoso Preset Editor", "Contoso", "Preset Editor", Ok(())),
            ("NordVPN", "Nord Security", "NordVPN", Err(Refusal::PartOfWindows)),
            ("ESET Security", "ESET", "ESET Security", Err(Refusal::PartOfWindows)),
            ("Contoso Antivirus", "Contoso", "Contoso Antivirus", Err(Refusal::PartOfWindows)),
            ("Audio Driver", "Contoso", "Audio Driver", Err(Refusal::PartOfWindows)),
            // The folder of the publisher may have more than this application.
            ("Contoso Paint", "Contoso", "Contoso", Err(Refusal::Unsure)),
            ("Contoso Paint", "Contoso", "Tools", Err(Refusal::Unsure)),
            ("Paint", "Contoso", r"Common Files\Paint", Err(Refusal::Shared)),
            ("Windows Mail", "Contoso", "Windows Mail", Err(Refusal::Shared)),
        ] {
            let app = app(name, publisher, &place(folder));
            assert_eq!(check(&app).map(|_| ()), expected, "{name} in {folder}");
        }
        let mut system = app("Contoso Paint", "Contoso", &place("Contoso Paint"));
        system.system = true;
        assert_eq!(check(&system), Err(Refusal::Unsure));
        system.system = false;
        system.location = None;
        assert_eq!(check(&system), Err(Refusal::Unsure));
    }

    #[test]
    fn refuses_folders_that_others_use() {
        let paint = app("Contoso Paint", "Contoso", r"C:\Apps\Contoso Paint");
        let folder = Path::new(r"C:\Apps\Contoso Paint");
        let music = app("Music", "Contoso", r"C:\Apps\Music");
        assert_eq!(check_others(&paint, folder, &[paint.clone(), music.clone()]), Ok(()));
        let mut brushes = app("Brushes", "Other", r"C:\Apps\Contoso Paint\Brushes");
        let installed = [paint.clone(), music, brushes.clone()];
        assert_eq!(check_others(&paint, folder, &installed), Err(Refusal::Shared));
        brushes.location = None;
        brushes.uninstall =
            Some(crate::command::Command::new(r"C:\Apps\Contoso Paint\un-brushes.exe", ""));
        assert_eq!(check_others(&paint, folder, &[brushes]), Err(Refusal::Shared));

        // The maker of a driver that this computer has.
        let maker = services::drivers()
            .find_map(|driver| Some(files::version_info(&driver)?.company))
            .filter(|company| !company.is_empty())
            .unwrap();
        let tool = app("Some Tool", &maker, r"C:\Apps\Some Tool");
        let folder = Path::new(r"C:\Apps\Some Tool");
        assert_eq!(check_others(&tool, folder, &[]), Err(Refusal::PartOfWindows));
    }

    #[test]
    fn removes_the_folder_and_what_points_to_it() {
        let name = format!("Cleanest Direct {}", std::process::id());
        let root = std::env::temp_dir().join(&name);
        let folder = root.join("App");
        std::fs::create_dir_all(&folder).unwrap();
        // A program that is running, and that ignores being asked to close.
        let program = folder.join("app.exe");
        std::fs::copy(env::windows_dir().join(r"System32\ping.exe"), &program).unwrap();
        let running = std::process::Command::new(&program)
            .args(["-n", "60", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn();
        let menu = env::user_programs().unwrap();
        let links = [menu.join(&name).join("App.lnk"), menu.join(format!("{name}.lnk"))];
        std::fs::create_dir_all(links[0].parent().unwrap()).unwrap();
        let other = PathBuf::from(r"C:\Windows\explorer.exe");
        {
            let _com = com::Apartment::enter();
            shell::create_shortcut(&links[0], &program, "").unwrap();
            shell::create_shortcut(&links[1], &other, "").unwrap();
        }
        let mut app = app(&name, "", folder.to_str().unwrap());
        let entry = RegPath::new(Hive::User, format!(r"Software\{name}"));
        entry.create().unwrap().set_string("DisplayName", &name).unwrap();
        app.registry = Some(entry.clone());

        let result = remove_folder(&app, &folder, false, Backup::new(root.join("Backups")));
        let backups = files::find_files(&root.join("Backups"), &["reg"], 1, 10).len();
        let left = (folder.exists(), links.each_ref().map(|link| link.exists()), entry.exists());
        let menu_left = links[0].parent().unwrap().exists();
        _ = running.map(|mut process| process.kill());
        _ = std::fs::remove_dir_all(&root);
        _ = std::fs::remove_file(&links[1]);
        _ = std::fs::remove_dir_all(menu.join(&name));
        _ = entry.delete_tree();
        assert!(result.is_ok(), "{result:?}");
        assert_eq!((left, menu_left, backups), ((false, [false, true], false), false, 1));
    }
}
