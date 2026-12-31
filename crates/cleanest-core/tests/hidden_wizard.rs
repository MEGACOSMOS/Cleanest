//! Uninstalls harmless fake applications whose uninstallers do not work in silence.
//!
//! It only touches the current user's registry and temporary folder, under a name of this run.

use cleanest_core::platform::reg::{Hive, RegPath};
use cleanest_core::uninstall::{self, Control, Event, Method, Options, Outcome};
use cleanest_core::{App, Cancel, discover};
use std::path::PathBuf;
use std::sync::Mutex;

struct Fixture {
    name: String,
    folder: PathBuf,
    entry: RegPath,
}

impl Fixture {
    /// `{name}`, `{key}` and `{folder}` can be used in the commands and in the script.
    fn install(kind: &str, uninstall: &str, quiet: Option<&str>, script: &str) -> Self {
        let name = format!("Cleanest {kind} {}", std::process::id());
        let entry = RegPath::new(Hive::User, format!(r"{}\{name}", discover::UNINSTALL_KEY));
        let fixture = Self { folder: std::env::temp_dir().join(&name), entry, name };
        let fill = |text: &str| {
            text.replace("{name}", &fixture.name)
                .replace("{key}", &fixture.entry.path)
                .replace("{folder}", &fixture.folder.display().to_string())
        };
        std::fs::create_dir_all(&fixture.folder).unwrap();
        let common = include_str!("../src/uninstall/wizard.ps1");
        let script = format!("\u{feff}{common}\n{}", fill(script));
        std::fs::write(fixture.folder.join("uninstall.ps1"), script).unwrap();
        let key = windows_registry::CURRENT_USER.create(&fixture.entry.path).unwrap();
        key.set_string("DisplayName", &fixture.name).unwrap();
        key.set_string("UninstallString", fill(uninstall)).unwrap();
        if let Some(quiet) = quiet {
            key.set_string("QuietUninstallString", fill(quiet)).unwrap();
        }
        fixture
    }

    fn find(&self) -> App {
        let options = discover::Options { store: false, portable: false };
        discover::scan(options, &Cancel::new())
            .into_iter()
            .find(|app| app.name == self.name)
            .expect("the fake application is detected")
    }
}

/// Uninstalls it in silence, and tells everything that happened.
fn events(app: App, last_resort: bool) -> Vec<Event> {
    let events = Mutex::new(Vec::new());
    let options = Options { quiet: true, parallel: 1, restore_point: false, last_resort };
    uninstall::run(&[app], options, &Control::default(), |event| {
        events.lock().unwrap().push(event);
    });
    events.into_inner().unwrap()
}

impl Drop for Fixture {
    fn drop(&mut self) {
        _ = std::fs::remove_dir_all(&self.folder);
        _ = self.entry.delete_tree();
    }
}

#[test]
fn a_wizard_is_answered_out_of_sight() {
    let fixture = Fixture::install(
        "Wizard",
        "powershell.exe -NoProfile -Sta -ExecutionPolicy Bypass -File \"{folder}\\uninstall.ps1\"",
        None,
        "Ask 'Do you want to remove {name}?'
         Page '{name}' 'Ready to uninstall' '&Uninstall' 'Cancel'
         Remove-Item 'HKCU:\\{key}'
         Ask 'Do you want to answer a short survey?'",
    );
    let app = fixture.find();
    assert_eq!(Method::of(&app, true), Method::Hidden);
    assert_eq!(Method::of(&app, false), Method::Window);
    // It says no to the survey, and that ends the wizard with an error code of its own.
    assert_eq!(
        events(app, true),
        [
            Event::Started(0),
            Event::Trying(0, Method::Hidden),
            Event::Finished(0, Outcome::Removed),
        ]
    );
    assert!(!fixture.entry.exists());
}

/// Its silent uninstaller always fails, and the other one only works the second time.
#[test]
fn every_way_is_tried_until_one_works() {
    let fixture = Fixture::install(
        "Stubborn",
        "cmd.exe /c if exist \"{folder}\\mark\" (reg delete \"HKCU\\{key}\" /f) else (echo 1 > \"{folder}\\mark\" & exit 5)",
        Some("cmd.exe /c exit 3"),
        "",
    );
    let app = fixture.find();
    assert_eq!(Method::of(&app, true), Method::Silent);
    // Nothing says where it is installed, so it cannot be removed directly.
    assert_eq!(
        events(app.clone(), false),
        [
            Event::Started(0),
            Event::Trying(0, Method::Hidden),
            Event::Finished(0, Outcome::FailedWithCode(5)),
        ]
    );
    std::fs::remove_file(fixture.folder.join("mark")).unwrap();
    assert_eq!(
        events(app, true),
        [
            Event::Started(0),
            Event::Trying(0, Method::Hidden),
            Event::Postponed(0),
            Event::Started(0),
            Event::Trying(0, Method::Window),
            Event::Finished(0, Outcome::Removed),
        ]
    );
    assert!(!fixture.entry.exists());
}
