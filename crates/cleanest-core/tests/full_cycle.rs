//! Installs a harmless fake application, uninstalls it and removes what it left behind.
//!
//! It only touches the current user's registry and folders, under names unique to this run.

use cleanest_core::leftovers::{self, Confidence, Footprint, Target};
use cleanest_core::platform::env;
use cleanest_core::platform::reg::{Hive, RegPath};
use cleanest_core::uninstall::{self, Control, Event, Options, Outcome};
use cleanest_core::{App, Cancel, discover};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

struct Fixture {
    name: String,
    /// Of the publisher, with the folder of the program inside.
    vendor: PathBuf,
    program: PathBuf,
    /// Another one of the publisher, without any files.
    emptied: PathBuf,
    data: PathBuf,
    software: RegPath,
    entry: RegPath,
    home: PathBuf,
}

impl Fixture {
    fn install() -> Self {
        let name = format!("Cleanest Fixture {}", std::process::id());
        // Without a word in common with the name, which would leave less of it to recognize.
        let publisher = format!("Maker{}", std::process::id());
        let vendor = env::var("LOCALAPPDATA").unwrap().join("Programs").join(&publisher);
        let fixture = Self {
            program: vendor.join(&name),
            vendor,
            emptied: env::var("APPDATA").unwrap().join(&publisher),
            data: env::var("APPDATA").unwrap().join(&name),
            software: RegPath::new(Hive::User, format!(r"Software\{name}")),
            entry: RegPath::new(Hive::User, format!(r"{}\{name}", discover::UNINSTALL_KEY)),
            home: std::env::temp_dir().join(&name),
            name,
        };
        // Safety: this file has a single test, so no other thread reads the environment yet.
        unsafe { std::env::set_var("CLEANEST_HOME", &fixture.home) };

        fs::create_dir_all(&fixture.program).unwrap();
        fs::create_dir_all(&fixture.data).unwrap();
        fs::create_dir_all(fixture.emptied.join("Logs")).unwrap();
        fs::write(fixture.data.join("settings.ini"), "a=1").unwrap();
        fs::copy(
            env::windows_dir().join(r"System32\whoami.exe"),
            fixture.program.join("fixture-app.exe"),
        )
        .unwrap();
        // Like many real ones, this uninstaller forgets most of what it should remove.
        let script = fixture.program.join("remove.cmd");
        fs::write(
            &script,
            format!(
                "@reg delete \"HKCU\\{}\" /f >nul\r\n@del \"{}\"\r\n",
                fixture.entry.path,
                fixture.program.join("fixture-app.exe").display()
            ),
        )
        .unwrap();

        let user = windows_registry::CURRENT_USER;
        user.create(&fixture.software.path)
            .unwrap()
            .set_string("Theme", "dark")
            .unwrap();
        let entry = user.create(&fixture.entry.path).unwrap();
        entry.set_string("DisplayName", &fixture.name).unwrap();
        entry.set_string("Publisher", &publisher).unwrap();
        entry
            .set_string("InstallLocation", fixture.program.to_str().unwrap())
            .unwrap();
        let command = format!("cmd.exe /d /c \"{}\"", script.display());
        entry.set_string("UninstallString", &command).unwrap();
        entry.set_string("QuietUninstallString", &command).unwrap();
        fixture
    }

    fn find(&self) -> Option<App> {
        discover::scan(
            discover::Options { store: false, portable: true },
            &Cancel::new(),
        )
        .into_iter()
        .find(|app| app.name == self.name)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for folder in [&self.vendor, &self.emptied, &self.data, &self.home] {
            _ = fs::remove_dir_all(folder);
        }
        for key in [&self.software, &self.entry] {
            _ = key.delete_tree();
        }
    }
}

#[test]
fn uninstall_and_clean() {
    let fixture = Fixture::install();
    let app = fixture.find().expect("the fake application is detected");
    assert_eq!(app.location.as_ref(), Some(&fixture.program));
    assert!(app.is_quiet() && !app.needs_admin() && !app.broken);

    let footprints = Footprint::capture(std::slice::from_ref(&app));
    let outcomes = Mutex::new(Vec::new());
    let options = Options { quiet: true, parallel: 1, restore_point: false, last_resort: false };
    uninstall::run(
        std::slice::from_ref(&app),
        options,
        &Control::default(),
        |event| {
            if let Event::Finished(_, outcome) = event {
                outcomes.lock().unwrap().push(outcome);
            }
        },
    );
    assert_eq!(*outcomes.lock().unwrap(), [Outcome::Removed]);
    assert!(!fixture.entry.exists());

    let installed = discover::scan(
        discover::Options { store: false, portable: false },
        &Cancel::new(),
    );
    let items = leftovers::scan(&footprints, &installed, &Cancel::new(), |_| {});
    for expected in [
        Target::Folder(fixture.program.clone()),
        Target::Folder(fixture.data.clone()),
        Target::Folder(fixture.emptied.clone()),
        Target::Key(RegPath::new(Hive::User, format!(r"SOFTWARE\{}", fixture.name))),
    ] {
        let item = items
            .iter()
            .find(|item| item.target == expected)
            .unwrap_or_else(|| panic!("{} was not found", expected.display()));
        assert_eq!(item.confidence(), Confidence::High);
    }

    // Everything found must belong to the fake application before anything is deleted.
    let id = std::process::id().to_string();
    assert!(items.iter().all(|item| item.target.display().contains(&id)), "{items:#?}");
    let report = leftovers::remove(&items, false, |_| {});
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    assert_eq!(report.removed, items.len());
    assert!(!fixture.data.exists() && !fixture.emptied.exists() && !fixture.software.exists());
    // Nothing else was in the folder of the publisher, so it goes with the program.
    assert!(!fixture.vendor.exists());

    let backup = report.backup.expect("registry keys are backed up");
    assert!(backup.starts_with(&fixture.home));
    assert!(fs::read_dir(backup).unwrap().count() >= 1);
    assert!(fixture.find().is_none());
}
