//! Made-up data for `--demo`, to try the whole interface without changing the computer.

use crate::work::{Feed, Job};
use cleanest_core::leftovers::{Evidence, Leftover, Report, Target};
use cleanest_core::platform::reg::{Hive, RegPath};
use cleanest_core::startup::Entry;
use cleanest_core::uninstall::{Event, Method, Outcome};
use cleanest_core::{App, Date, Installer, Scope, Source};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::Duration;

const MB: u64 = 1024 * 1024;

/// Name, publisher, version, megabytes and installer.
const APPS: &[(&str, &str, &str, u64, Installer)] = &[
    ("Aurora Notes", "Northwind Labs", "4.2.1", 312, Installer::Msix),
    ("Basalt Studio", "Basalt Systems", "2026.3", 6_840, Installer::Msi),
    ("Calmaria", "Estúdio Maré", "1.9.0", 148, Installer::Msix),
    ("Driftwood Player", "Driftwood", "7.0.4", 96, Installer::Nsis),
    ("Ember Terminal", "Ember Project", "0.31.2", 74, Installer::Scoop),
    ("Fjord Backup", "Fjord Software", "3.8", 221, Installer::WixBundle),
    ("Glasswing Browser", "Glasswing", "131.0.2", 1_190, Installer::Squirrel),
    ("Harbor Sync", "Harbor Cloud", "12.4.0", 540, Installer::Inno),
    ("Inkwell PDF", "Inkwell", "5.5.1", 287, Installer::Inno),
    ("Juniper Paint", "Juniper Arts", "2.0.7", 1_420, Installer::Msi),
    ("Kestrel IDE", "Kestrel Tools", "2026.2.4", 3_310, Installer::Unknown),
    ("Lantern Mail", "Lantern", "10.1", 405, Installer::Nsis),
    ("Moss & Stone", "Pebble Games", "1.4", 18_700, Installer::Steam),
    ("Nimbus Drive Tools", "Nimbus", "1.0.12", 33, Installer::Folder),
    ("Orchard Music", "Orchard Audio", "8.8.0", 265, Installer::Msix),
    ("Paper Lighthouse", "Pebble Games", "2.1", 42_300, Installer::Steam),
    ("Quartz Archiver", "Quartz", "24.08", 9, Installer::Nsis),
    ("Ripple Chat", "Ripple", "3.77.1", 610, Installer::Squirrel),
];

pub fn apps() -> Vec<App> {
    std::thread::sleep(Duration::from_millis(1_200));
    APPS.iter()
        .enumerate()
        .map(|(index, &(name, publisher, version, size, installer))| {
            let source = match installer {
                Installer::Msix => Source::Store,
                Installer::Steam => Source::Steam,
                Installer::Scoop => Source::Scoop,
                Installer::Folder => Source::Portable,
                _ => Source::Desktop,
            };
            let mut app = App::new(format!("demo:{index}"), name, source);
            app.publisher = publisher.into();
            app.version = version.into();
            app.size = Some(size * MB);
            app.installer = installer;
            app.scope = Scope::User;
            app.installed = Date::new(2026, (index % 12) as u8 + 1, (index * 7 % 28) as u8 + 1);
            app.location = Some(PathBuf::from(format!(r"C:\Demo\{name}")));
            let command = cleanest_core::command::Command::new(
                format!(r"C:\Demo\{name}\uninstall.exe"),
                "",
            );
            app.uninstall = Some(command.clone());
            // These two show the other ways an application can be removed.
            app.broken = name == "Inkwell PDF";
            app.quiet = (installer != Installer::Unknown).then_some(command);
            app
        })
        .collect()
}

pub fn uninstall(job: &Job, sender: &Sender<Feed>) {
    let pause = |milliseconds| std::thread::sleep(Duration::from_millis(milliseconds));
    let mut removed = Vec::new();
    for (index, app) in job.apps.iter().enumerate() {
        if job.control.cancel.is_cancelled() {
            _ = sender.send(Feed::Uninstall(Event::Finished(index, Outcome::Skipped)));
            continue;
        }
        _ = sender.send(Feed::Uninstall(Event::Started(index)));
        pause(1_400);
        // This one shows how the next way takes over.
        if job.options.quiet && app.installer == Installer::Unknown {
            _ = sender.send(Feed::Uninstall(Event::Trying(index, Method::Direct)));
            pause(1_000);
        }
        let outcome = match app.installer {
            _ if app.broken => Outcome::NoUninstaller,
            Installer::Unknown if !job.options.quiet => Outcome::Cancelled,
            Installer::Unknown | Installer::Folder => Outcome::Recycled,
            Installer::Msi => Outcome::RestartNeeded,
            _ => Outcome::Removed,
        };
        if outcome.is_gone() {
            removed.push(app.clone());
        }
        _ = sender.send(Feed::Uninstall(Event::Finished(index, outcome)));
    }
    _ = sender.send(Feed::Scanning);
    pause(1_200);
    let mut remaining = apps();
    remaining.retain(|app| !removed.iter().any(|gone| gone.id == app.id));
    let items = removed.iter().flat_map(leftovers).collect();
    _ = sender.send(Feed::Scanned(remaining, items));
}

fn item(target: Target, app: &str, size: u64, evidence: &[Evidence]) -> Leftover {
    Leftover {
        target,
        app: app.into(),
        size,
        evidence: evidence.to_vec(),
    }
}

fn leftovers(app: &App) -> Vec<Leftover> {
    let name = app.name.as_str();
    let folder = |root: &str| Target::Folder(PathBuf::from(format!(r"C:\Demo\{root}\{name}")));
    let mut items = vec![
        item(
            folder("Program Files"),
            name,
            app.size.unwrap_or(0) / 9,
            &[Evidence::WasInstallFolder],
        ),
        item(
            folder(r"AppData\Roaming"),
            name,
            app.size.unwrap_or(0) / 23,
            &[Evidence::SameName],
        ),
        item(
            Target::Folder(PathBuf::from(format!(r"C:\Demo\ProgramData\{} Shared", app.publisher))),
            name,
            3 * MB,
            &[Evidence::SimilarName, Evidence::InsidePublisherFolder],
        ),
    ];
    // Store applications leave nothing in the registry.
    if app.source != Source::Store {
        let windows = r"SOFTWARE\Microsoft\Windows\CurrentVersion";
        let program = name.replace(' ', "");
        let user = |path: String| RegPath::new(Hive::User, path);
        let machine = |path: String| RegPath::new(Hive::Machine, path);
        items.extend([
            item(
                Target::Key(user(format!(r"Software\{}\{name}", app.publisher))),
                name,
                0,
                &[Evidence::SameName, Evidence::InsidePublisherFolder],
            ),
            item(
                Target::Key(machine(format!(r"{windows}\Uninstall\{name}"))),
                name,
                0,
                &[Evidence::UninstallEntry],
            ),
            item(
                Target::Key(machine(format!(r"{windows}\App Paths\{program}.exe"))),
                name,
                0,
                &[Evidence::PointsToRemovedApp],
            ),
            item(
                Target::Value(user(format!(r"{windows}\Run")), format!("{name} Update")),
                name,
                0,
                &[Evidence::PointsToRemovedApp],
            ),
        ]);
    }
    items
}

pub fn orphans() -> Vec<Leftover> {
    std::thread::sleep(Duration::from_millis(1_200));
    vec![
        item(
            Target::Folder(r"C:\Demo\Program Files\Old Compass".into()),
            "Old Compass",
            0,
            &[Evidence::NoPrograms, Evidence::Empty],
        ),
        item(
            Target::File(r"C:\Demo\Start Menu\Willow Reader.lnk".into()),
            "Willow Reader",
            1_730,
            &[Evidence::BrokenShortcut],
        ),
        item(
            Target::Folder(r"C:\Demo\Program Files\Tide Cache".into()),
            "Tide Cache",
            214 * MB,
            &[Evidence::NoPrograms],
        ),
    ]
}

pub fn clean(items: &[Leftover], progress: impl Fn(usize)) -> Report {
    for index in 0..items.len() {
        progress(index);
        std::thread::sleep(Duration::from_millis(120));
    }
    Report {
        removed: items.len(),
        freed: items.iter().map(|item| item.size).sum(),
        ..Default::default()
    }
}

pub fn startup() -> Vec<Entry> {
    std::thread::sleep(Duration::from_millis(700));
    [
        ("Glasswing Update", "Glasswing", true),
        ("Harbor Sync", "Harbor Cloud", true),
        ("Ripple Chat", "Ripple", false),
        ("Lantern Mail Helper", "Lantern", true),
    ]
    .map(|(name, publisher, enabled)| Entry::sample(name, publisher, enabled))
    .into()
}
