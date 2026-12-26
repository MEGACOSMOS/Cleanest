//! What installing and uninstalling change on the computer.

use crate::files::FILES;
use cleanest_core::platform::com::Apartment;
use cleanest_core::platform::reg::{Hive, RegPath};
use cleanest_core::platform::{env, files, process, shell};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, io};
use windows_registry::Type;

pub const PROGRAM: &str = "cleanest.exe";
const UNINSTALLER: &str = "uninstall.exe";
const REPOSITORY: &str = "https://github.com/MEGACOSMOS/Cleanest";
const UNINSTALL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Cleanest";
const APP_PATH: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\cleanest.exe";
const ENVIRONMENT: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";

/// Where everything goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub folder: PathBuf,
    shortcut: PathBuf,
    /// The entry in the list of installed applications.
    entry: RegPath,
    /// Lets Windows find the program by its name alone, as in the Run dialog.
    app_path: RegPath,
    /// Has the `Path` that terminals look for commands in.
    environment: RegPath,
    /// Where a running program waits for the restart that deletes it.
    attic: PathBuf,
    /// The settings and registry backups of the current user.
    data: PathBuf,
    /// Up to version 0.2, Cleanest was installed for a single user.
    previous: Previous,
}

#[derive(Clone, Debug, PartialEq)]
struct Previous {
    folder: PathBuf,
    shortcut: PathBuf,
    entry: RegPath,
}

impl Layout {
    pub fn system() -> io::Result<Self> {
        let local = env::local_app_data()?;
        Ok(Self {
            folder: env::program_files()?.join("Cleanest"),
            shortcut: env::common_programs()?.join("Cleanest.lnk"),
            entry: RegPath::new(Hive::Machine, UNINSTALL),
            app_path: RegPath::new(Hive::Machine, APP_PATH),
            environment: RegPath::new(Hive::Machine, ENVIRONMENT),
            attic: env::windows_dir().join("Temp"),
            data: local.join("Cleanest"),
            previous: Previous {
                folder: local.join(r"Programs\Cleanest"),
                shortcut: env::user_programs()?.join("Cleanest.lnk"),
                entry: RegPath::new(Hive::User, UNINSTALL),
            },
        })
    }

    /// Everything inside a folder, and in a registry key named after it.
    pub fn inside(root: &Path) -> Self {
        let name = root.file_name().unwrap_or_default().to_string_lossy();
        let key = RegPath::new(Hive::User, format!(r"Software\Cleanest Setup {name}"));
        Self {
            folder: root.join(r"Program Files\Cleanest"),
            shortcut: root.join(r"Start Menu\Cleanest.lnk"),
            entry: key.join("Uninstall"),
            app_path: key.join("App Path"),
            environment: key.join("Environment"),
            attic: root.join("Temp"),
            data: root.join(r"User\Cleanest"),
            previous: Previous {
                folder: root.join(r"User\Programs\Cleanest"),
                shortcut: root.join(r"User\Start Menu\Cleanest.lnk"),
                entry: key.join("Previous"),
            },
        }
    }

    pub fn program(&self) -> PathBuf {
        self.folder.join(PROGRAM)
    }

    /// Whether any version is installed, also for this user alone.
    pub fn is_installed(&self) -> bool {
        self.program().is_file() || self.previous.folder.join(PROGRAM).is_file()
    }
}

/// Installs the files, over an earlier version if there is one. The entry in the list of installed
/// applications comes after the files, so it never announces an installation that failed.
pub fn install(layout: &Layout, payload: &[(&str, &[u8])]) -> io::Result<()> {
    fs::create_dir_all(&layout.folder)?;
    remove_remains(&layout.folder);
    for (name, data) in payload {
        place(&layout.folder.join(name), data)?;
    }
    let _com = Apartment::enter();
    if let Some(folder) = layout.shortcut.parent() {
        fs::create_dir_all(folder)?;
    }
    shell::create_shortcut(&layout.shortcut, &layout.program(), "Bulk uninstaller")?;
    register(layout, payload)?;
    // Only the command line tool misses it, and only when it is called by its name.
    _ = change_path(layout, true);
    remove_previous(&layout.previous);
    Ok(())
}

/// Writes a file next to its place first, so that a failure never leaves half of it there.
fn place(path: &Path, data: &[u8]) -> io::Result<()> {
    let new = path.with_extension("new");
    fs::write(&new, data)?;
    if fs::rename(&new, path).is_ok() {
        return Ok(());
    }
    // A running program cannot be replaced, but it can be renamed. Its window keeps working, and
    // the new version is used the next time.
    let old = (0..)
        .map(|number| path.with_extension(format!("{number}.old")))
        .find(|old| !old.exists())
        .expect("some number is free");
    fs::rename(path, &old)?;
    if let Err(error) = fs::rename(&new, path) {
        _ = fs::rename(&old, path);
        return Err(error);
    }
    _ = files::delete_on_restart(&old);
    Ok(())
}

/// Deletes what earlier updates left because it was running.
fn remove_remains(folder: &Path) {
    for path in files::find_files(folder, &["old", "new"], 0, 100) {
        _ = fs::remove_file(path);
    }
}

fn register(layout: &Layout, payload: &[(&str, &[u8])]) -> io::Result<()> {
    let program = layout.program().display().to_string();
    let uninstaller = layout.folder.join(UNINSTALLER);
    let size = payload.iter().map(|(_, data)| data.len()).sum::<usize>();
    let entry = layout.entry.create()?;
    for (name, value) in [
        ("DisplayName", "Cleanest"),
        ("DisplayVersion", env!("CARGO_PKG_VERSION")),
        ("Publisher", "MEGACOSMOS"),
        ("URLInfoAbout", REPOSITORY),
        ("DisplayIcon", &program),
        ("InstallLocation", &layout.folder.display().to_string()),
        ("UninstallString", &format!("\"{}\"", uninstaller.display())),
        ("QuietUninstallString", &format!("\"{}\" --quiet", uninstaller.display())),
    ] {
        entry.set_string(name, value)?;
    }
    entry.set_u32("EstimatedSize", (size / 1024) as u32)?;
    entry.set_u32("NoModify", 1)?;
    entry.set_u32("NoRepair", 1)?;
    layout.app_path.create()?.set_string("", program)?;
    Ok(())
}

/// Adds the folder to the `Path` of the computer, or takes it out.
fn change_path(layout: &Layout, present: bool) -> io::Result<()> {
    let key = layout.environment.open_write()?;
    let value = key.get_value("Path")?;
    let text = match value.ty() {
        Type::String | Type::ExpandString => String::from_utf16(value.as_wide()),
        _ => return Ok(()),
    };
    // Every program depends on it, so what is not understood is left alone.
    let Ok(text) = text else { return Ok(()) };
    let text = text.trim_end_matches('\0');
    let changed = edit_path(text, &layout.folder, present);
    if changed != text {
        if value.ty() == Type::String {
            key.set_string("Path", changed)?;
        } else {
            key.set_expand_string("Path", changed)?;
        }
        shell::announce_environment();
    }
    Ok(())
}

fn edit_path(text: &str, folder: &Path, present: bool) -> String {
    let is_folder = |entry: &str| {
        files::key(Path::new(entry.trim().trim_matches('"'))) == files::key(folder)
    };
    if !present {
        let kept = text.split(';').filter(|entry| !is_folder(entry));
        kept.collect::<Vec<_>>().join(";")
    } else if text.split(';').any(is_folder) {
        text.to_string()
    } else {
        let separator = if text.is_empty() || text.ends_with(';') { "" } else { ";" };
        format!("{text}{separator}{}", folder.display())
    }
}

/// Removes the installation for a single user, which this one replaces. The settings are kept in
/// another folder, so they stay.
fn remove_previous(previous: &Previous) {
    let folder = &previous.folder;
    let points_here = |path: &Path| {
        shell::shortcut_target(path).is_some_and(|target| files::is_within(&target, folder))
    };
    if points_here(&previous.shortcut) {
        _ = fs::remove_file(&previous.shortcut);
    }
    let registered_here = |key: windows_registry::Key| {
        key.get_string("InstallLocation")
            .is_ok_and(|location| files::key(Path::new(&location)) == files::key(folder))
    };
    if previous.entry.open().is_ok_and(registered_here) {
        _ = previous.entry.delete_tree();
    }
    if !folder.join(PROGRAM).is_file() {
        return;
    }
    remove_remains(folder);
    for name in FILES.into_iter().chain(["uninstall.ps1"]) {
        let path = folder.join(name);
        if path.is_file() && fs::remove_file(&path).is_err() {
            _ = files::delete_on_restart(&path);
        }
    }
    if fs::remove_dir(folder).is_err() {
        _ = files::delete_on_restart(folder);
    }
}

/// Removes everything that [`install`] made. With `forget`, also the settings and registry backups.
pub fn uninstall(layout: &Layout, forget: bool) -> io::Result<()> {
    // One that was open during an update still runs, under another name.
    let replaced = files::find_files(&layout.folder, &["old"], 0, 100);
    for program in replaced.iter().chain([&layout.program()]) {
        process::close(program, Duration::from_secs(5));
    }
    for path in FILES.map(|name| layout.folder.join(name)).iter().chain(&replaced) {
        discard(path, &layout.attic)?;
    }
    remove_remains(&layout.folder);
    if fs::remove_dir(&layout.folder).is_err() {
        _ = files::delete_on_restart(&layout.folder);
    }
    _ = fs::remove_file(&layout.shortcut);
    _ = layout.app_path.delete_tree();
    _ = change_path(layout, false);
    if forget {
        for name in ["settings.json", "resume.txt", "cleanest.ico"] {
            _ = fs::remove_file(layout.data.join(name));
        }
        _ = fs::remove_dir_all(layout.data.join("Backups"));
        _ = fs::remove_dir(&layout.data);
    }
    // Last, because it is the way to try again if something before it failed.
    if layout.entry.exists() {
        layout.entry.delete_tree()?;
    }
    Ok(())
}

/// Deletes a file. One that is running, such as this very program, cannot be deleted before it
/// ends, so it leaves the folder and Windows deletes it when it restarts.
fn discard(path: &Path, attic: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let aside = attic.join(format!("cleanest-{}-{name}", std::process::id()));
            fs::create_dir_all(attic)?;
            fs::rename(path, &aside)?;
            _ = files::delete_on_restart(&aside);
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Sandbox {
        root: PathBuf,
        layout: Layout,
    }

    impl Sandbox {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!("cleanest-{name}-{}", std::process::id()));
            let layout = Layout::inside(&root);
            fs::create_dir_all(&root).unwrap();
            Self { root, layout }
        }

        fn path(&self) -> String {
            self.layout.environment.open().unwrap().get_string("Path").unwrap()
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            _ = fs::remove_dir_all(&self.root);
            _ = self.layout.entry.parent().unwrap().delete_tree();
        }
    }

    fn payload(program: &'static [u8]) -> Vec<(&'static str, &'static [u8])> {
        FILES
            .into_iter()
            .map(|name| (name, if name == PROGRAM { program } else { name.as_bytes() }))
            .collect()
    }

    #[test]
    fn installs_updates_and_leaves_nothing() {
        let sandbox = Sandbox::new("setup");
        let layout = &sandbox.layout;
        let environment = layout.environment.create().unwrap();
        environment.set_expand_string("Path", r"%SystemRoot%\system32;C:\Tools\").unwrap();

        install(layout, &payload(b"one")).unwrap();
        assert!(layout.is_installed());
        assert_eq!(fs::read(layout.program()).unwrap(), b"one");
        let _com = Apartment::enter();
        assert_eq!(shell::shortcut_target(&layout.shortcut), Some(layout.program()));
        let entry = layout.entry.open().unwrap();
        assert_eq!(entry.get_string("DisplayVersion").unwrap(), env!("CARGO_PKG_VERSION"));
        let app_path = layout.app_path.open().unwrap();
        assert_eq!(app_path.get_string("").unwrap(), layout.program().display().to_string());
        let path = sandbox.path();
        assert_eq!(path, format!(r"%SystemRoot%\system32;C:\Tools\;{}", layout.folder.display()));
        assert_eq!(environment.get_type("Path").unwrap(), Type::ExpandString);

        install(layout, &payload(b"two")).unwrap();
        assert_eq!(fs::read(layout.program()).unwrap(), b"two");
        assert_eq!(sandbox.path(), path);
        assert_eq!(fs::read_dir(&layout.folder).unwrap().count(), FILES.len());

        fs::create_dir_all(layout.data.join(r"Backups\1")).unwrap();
        fs::write(layout.data.join("settings.json"), "{}").unwrap();
        uninstall(layout, false).unwrap();
        assert!(!layout.folder.exists() && !layout.shortcut.exists());
        assert!(!layout.entry.exists() && !layout.app_path.exists());
        assert_eq!(sandbox.path(), r"%SystemRoot%\system32;C:\Tools\");
        assert!(layout.data.join("settings.json").exists());

        uninstall(layout, true).unwrap();
        assert!(!layout.data.exists());
    }

    #[test]
    fn a_running_program_is_replaced_and_removed() {
        let sandbox = Sandbox::new("running");
        let layout = &sandbox.layout;
        let ping: &'static [u8] =
            fs::read(env::windows_dir().join(r"System32\ping.exe")).unwrap().leak();
        install(layout, &payload(ping)).unwrap();
        let run = || {
            std::process::Command::new(layout.program())
                .args(["-n", "60", "127.0.0.1"])
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        };
        let mut first = run();
        install(layout, &payload(ping)).unwrap();
        assert!(first.try_wait().unwrap().is_none(), "the update does not end it");

        // They have no window to close, so both are still running when they have to go.
        let second = run();
        uninstall(layout, false).unwrap();
        assert!(!layout.folder.exists() && !layout.entry.exists());
        for mut program in [first, second] {
            program.kill().unwrap();
            program.wait().unwrap();
        }
    }

    #[test]
    fn replaces_the_installation_for_one_user() {
        let sandbox = Sandbox::new("previous");
        let layout = &sandbox.layout;
        let previous = &layout.previous;
        fs::create_dir_all(&previous.folder).unwrap();
        fs::create_dir_all(previous.shortcut.parent().unwrap()).unwrap();
        for name in [PROGRAM, "cleanest-cli.exe", "uninstall.ps1", "cleanest.exe.120000.old"] {
            fs::write(previous.folder.join(name), "x").unwrap();
        }
        let _com = Apartment::enter();
        shell::create_shortcut(&previous.shortcut, &previous.folder.join(PROGRAM), "").unwrap();
        let entry = previous.entry.create().unwrap();
        entry.set_string("InstallLocation", previous.folder.display().to_string()).unwrap();
        assert!(layout.is_installed());

        install(layout, &payload(b"new")).unwrap();
        assert!(!previous.folder.exists() && !previous.shortcut.exists());
        assert!(!previous.entry.exists());
        assert!(layout.program().is_file());
    }

    #[test]
    fn the_path_is_only_changed_where_needed() {
        let folder = Path::new(r"C:\Program Files\Cleanest");
        assert_eq!(edit_path(r"C:\A;C:\B", folder, true), r"C:\A;C:\B;C:\Program Files\Cleanest");
        assert_eq!(edit_path("", folder, true), r"C:\Program Files\Cleanest");
        let present = r#"C:\A;"c:\program files\cleanest\";;C:\B"#;
        assert_eq!(edit_path(present, folder, true), present);
        assert_eq!(edit_path(present, folder, false), r"C:\A;;C:\B");
        assert_eq!(edit_path(r"C:\A;;C:\B;", folder, false), r"C:\A;;C:\B;");
    }
}
