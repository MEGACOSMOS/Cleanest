//! Background work and the events it streams back to the interface.

use crate::demo;
use crate::shell::{Message, Shell};
use cleanest_core::leftovers::{self, Footprint, Leftover, Report};
use cleanest_core::platform::env;
use cleanest_core::settings::Settings;
use cleanest_core::uninstall::{self, Control, Event, Options, Outcome};
use cleanest_core::{App, Cancel, discover, icon};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows_reactor::ComponentContext;

/// Something a background thread has to say.
#[derive(Debug)]
pub enum Feed {
    Size(String, u64),
    Icon(String, Vec<u8>),
    Uninstall(Event),
    /// Looking for leftovers has started.
    Scanning,
    /// The applications that remain, and what the removed ones left behind.
    Scanned(Vec<App>, Vec<Leftover>),
    CleanProgress(usize),
    Cleaned(Report),
}

/// Waits for events and delivers them in batches, so that a burst causes a single redraw.
pub fn listen(feed: Receiver<Feed>, context: &ComponentContext<Shell>) {
    _ = context.spawn_background(move |_| {
        let Ok(first) = feed.recv() else {
            return Message::Idle;
        };
        std::thread::sleep(Duration::from_millis(50));
        let mut batch = vec![first];
        batch.extend(feed.try_iter().take(400));
        Message::Feed(feed, batch)
    });
}

pub fn scan_options(settings: &Settings) -> discover::Options {
    discover::Options {
        store: settings.show_store,
        portable: settings.show_portable,
    }
}

pub fn scan(demo: bool, settings: &Settings, context: &ComponentContext<Shell>) {
    let options = scan_options(settings);
    _ = context.spawn_background(move |_| {
        Message::Scanned(if demo {
            demo::apps()
        } else {
            discover::scan(options, &Cancel::new())
        })
    });
}

/// Loads icons and measures folders for applications that lack them.
pub fn enrich(apps: &[Arc<App>], cancel: &Cancel, context: &ComponentContext<Shell>) {
    let icons = apps
        .iter()
        .filter_map(|app| Some((app.id.clone(), app.icon.clone()?)))
        .collect::<Vec<_>>();
    let sizes = apps
        .iter()
        .filter(|app| app.size.is_none())
        .filter_map(|app| Some((app.id.clone(), app.location.clone()?)))
        .collect::<Vec<(String, PathBuf)>>();
    let (sender, receiver) = channel();
    let measure = sender.clone();
    let measure_cancel = cancel.clone();
    let icon_cancel = cancel.clone();
    std::thread::spawn(move || {
        for (id, reference) in icons {
            if icon_cancel.is_cancelled() {
                return;
            }
            if let Some(data) = icon::load(&reference, 48) {
                _ = sender.send(Feed::Icon(id, data));
            }
        }
    });
    std::thread::spawn(move || {
        discover::measure(&sizes, &measure_cancel, |id, size| {
            _ = measure.send(Feed::Size(id.to_string(), size));
        });
    });
    listen(receiver, context);
}

pub struct Job {
    pub apps: Vec<App>,
    pub options: Options,
    pub find_leftovers: bool,
    pub scan: discover::Options,
    pub control: Arc<Control>,
    pub demo: bool,
}

/// Uninstalls, then looks for what was left behind.
pub fn uninstall(job: Job, context: &ComponentContext<Shell>) {
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        if job.demo {
            demo::uninstall(&job, &sender);
        } else {
            run(&job, &sender);
        }
    });
    listen(receiver, context);
}

fn run(job: &Job, sender: &Sender<Feed>) {
    let footprints = Footprint::capture(&job.apps);
    let gone = Mutex::new(vec![false; job.apps.len()]);
    uninstall::run(&job.apps, job.options, &job.control, |event| {
        if let Event::Finished(index, outcome) = &event {
            gone.lock().unwrap()[*index] = Outcome::is_gone(outcome);
        }
        _ = sender.send(Feed::Uninstall(event));
    });
    _ = sender.send(Feed::Scanning);
    let gone = gone.into_inner().unwrap();
    let removed = footprints
        .into_iter()
        .zip(gone)
        .filter_map(|(footprint, gone)| gone.then_some(footprint))
        .collect::<Vec<_>>();
    let cancel = Cancel::new();
    let installed = discover::scan(job.scan, &cancel);
    let items = if job.find_leftovers && !removed.is_empty() {
        leftovers::scan(&removed, &installed, &cancel, |_| {})
    } else {
        Vec::new()
    };
    _ = sender.send(Feed::Scanned(installed, items));
}

pub fn orphans(demo: bool, apps: Vec<App>, context: &ComponentContext<Shell>) {
    _ = context.spawn_background(move |_| {
        Message::OrphansFound(if demo {
            demo::orphans()
        } else {
            leftovers::orphans(&apps, &Cancel::new())
        })
    });
}

pub fn clean(demo: bool, items: Vec<Leftover>, recycle: bool, context: &ComponentContext<Shell>) {
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        let progress = |index| _ = sender.send(Feed::CleanProgress(index));
        let report = if demo {
            demo::clean(&items, progress)
        } else {
            leftovers::remove(&items, recycle, progress)
        };
        _ = sender.send(Feed::Cleaned(report));
    });
    listen(receiver, context);
}

/// Remembers a selection across the restart as administrator.
///
/// Only identifiers are kept, and the new instance does no more than select them: the file is
/// writable by any program of this user, so it must not be able to cause anything by itself.
pub fn save_selection(ids: &[String]) -> std::io::Result<()> {
    let folder = env::app_dir();
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("resume.txt"), ids.join("\n"))
}

pub fn take_selection() -> Vec<String> {
    let file = env::app_dir().join("resume.txt");
    let ids = std::fs::read_to_string(&file)
        .map(|text| text.lines().map(str::to_string).collect())
        .unwrap_or_default();
    _ = std::fs::remove_file(file);
    ids
}
