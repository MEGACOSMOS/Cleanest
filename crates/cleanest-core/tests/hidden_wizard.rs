//! Uninstalls a harmless fake application that can only be removed by answering its wizard.
//!
//! It only touches the current user's registry and temporary folder, under a name of this run.

use cleanest_core::platform::reg::{Hive, RegPath};
use cleanest_core::uninstall::{self, Control, Event, Method, Options, Outcome};
use cleanest_core::{Cancel, discover};
use std::path::PathBuf;
use std::sync::Mutex;

struct Fixture {
    name: String,
    folder: PathBuf,
    entry: RegPath,
}

impl Fixture {
    fn install() -> Self {
        let name = format!("Cleanest Wizard {}", std::process::id());
        let entry = RegPath::new(Hive::User, format!(r"{}\{name}", discover::UNINSTALL_KEY));
        let fixture = Self { folder: std::env::temp_dir().join(&name), entry, name };
        std::fs::create_dir_all(&fixture.folder).unwrap();
        let script = fixture.folder.join("uninstall.ps1");
        let common = include_str!("../src/uninstall/wizard.ps1");
        let steps = format!(
            "Ask 'Do you want to remove {name}?'
             Page '{name}' 'Ready to uninstall' '&Uninstall' 'Cancel'
             Remove-Item 'HKCU:\\{key}'
             Ask 'Do you want to answer a short survey?'
             ",
            name = fixture.name,
            key = fixture.entry.path,
        );
        std::fs::write(&script, format!("\u{feff}{common}\n{steps}")).unwrap();
        let command = format!(
            "powershell.exe -NoProfile -Sta -ExecutionPolicy Bypass -File \"{}\"",
            script.display()
        );
        let key = windows_registry::CURRENT_USER.create(&fixture.entry.path).unwrap();
        key.set_string("DisplayName", &fixture.name).unwrap();
        key.set_string("UninstallString", &command).unwrap();
        fixture
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        _ = std::fs::remove_dir_all(&self.folder);
        _ = self.entry.delete_tree();
    }
}

#[test]
fn a_wizard_is_answered_out_of_sight() {
    let fixture = Fixture::install();
    let options = discover::Options { store: false, portable: false };
    let app = discover::scan(options, &Cancel::new())
        .into_iter()
        .find(|app| app.name == fixture.name)
        .expect("the fake application is detected");
    assert_eq!(Method::of(&app, true), Method::Hidden);
    assert_eq!(Method::of(&app, false), Method::Window);

    let outcomes = Mutex::new(Vec::new());
    let options = Options { quiet: true, parallel: 1, restore_point: false };
    uninstall::run(&[app], options, &Control::default(), |event| {
        if let Event::Finished(_, outcome) = event {
            outcomes.lock().unwrap().push(outcome);
        }
    });
    // It says no to the survey, and that ends the wizard with an error code of its own.
    assert_eq!(*outcomes.lock().unwrap(), [Outcome::Removed]);
    assert!(!fixture.entry.exists());
}
