//! One uninstallation, from the first click to the final summary.

use cleanest_core::leftovers::{Confidence, Evidence, Leftover, Report};
use cleanest_core::App;
use cleanest_core::uninstall::{Control, Event, Method, Outcome};
use std::collections::BTreeSet;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Stage {
    Running,
    Leftovers,
    Done,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum ItemState {
    #[default]
    Waiting,
    Running,
    Finished(Outcome),
}

/// A list of items to clean, and which of them are chosen.
#[derive(Default)]
pub struct Cleanup {
    pub items: Vec<Arc<Leftover>>,
    pub checked: BTreeSet<usize>,
    /// How many items were processed, while cleaning.
    pub cleaning: Option<usize>,
    pub revision: u64,
}

impl Cleanup {
    /// Shows new items, with only the safe ones chosen.
    pub fn replace(&mut self, items: Vec<Leftover>) {
        self.items = items.into_iter().map(Arc::new).collect();
        self.cleaning = None;
        self.revision += 1;
        self.choose(|item| item.confidence() == Confidence::High);
    }

    pub fn choose(&mut self, accept: impl Fn(&Leftover) -> bool) {
        self.checked = (0..self.items.len())
            .filter(|&index| accept(&self.items[index]))
            .collect();
    }

    pub fn toggle(&mut self, index: usize) {
        if !self.checked.remove(&index) && index < self.items.len() {
            self.checked.insert(index);
        }
    }

    pub fn chosen(&self) -> Vec<Leftover> {
        self.checked
            .iter()
            .map(|&index| self.items[index].as_ref().clone())
            .collect()
    }

    pub fn chosen_size(&self) -> u64 {
        self.checked.iter().map(|&index| self.items[index].size).sum()
    }

    /// Drops the items that no longer exist after cleaning.
    pub fn retain_failed(&mut self, report: &Report) {
        let checked = std::mem::take(&mut self.checked);
        let mut index = 0;
        self.items.retain(|item| {
            let keep = !checked.contains(&index)
                || report.failed.iter().any(|(target, _)| *target == item.target);
            index += 1;
            keep
        });
        self.cleaning = None;
        self.revision += 1;
    }
}

pub struct Flow {
    pub stage: Stage,
    pub apps: Vec<Arc<App>>,
    pub states: Vec<ItemState>,
    pub control: Arc<Control>,
    /// How each application is being removed. It changes when one way fails and the next begins.
    pub methods: Vec<Method>,
    /// Creating the restore point, before the first uninstaller starts.
    pub preparing: bool,
    pub searching: bool,
    pub cleanup: Cleanup,
    pub report: Report,
    /// How much of the removed applications was still in their folders afterwards.
    left_behind: u64,
    /// Set shortly after the last stage appears, to animate it.
    pub celebrated: bool,
    /// Whether the summary was seen, or its place in the dock was closed.
    pub seen: bool,
}

impl Flow {
    pub fn new(apps: Vec<Arc<App>>, quiet: bool) -> Self {
        Self {
            stage: Stage::Running,
            states: vec![ItemState::Waiting; apps.len()],
            methods: apps.iter().map(|app| Method::of(app, quiet)).collect(),
            apps,
            control: Arc::default(),
            preparing: false,
            searching: false,
            cleanup: Cleanup::default(),
            report: Report::default(),
            left_behind: 0,
            celebrated: false,
            seen: false,
        }
    }

    /// Whether something remains that could go with administrator rights.
    pub fn needs_admin(&self) -> bool {
        self.remaining().any(|(app, outcome)| match outcome {
            Outcome::Skipped => false,
            Outcome::NeedsAdmin => true,
            _ => app.needs_admin(),
        })
    }

    /// Whether an uninstaller is waiting for the user.
    pub fn follows_wizard(&self) -> bool {
        self.states
            .iter()
            .zip(&self.methods)
            .any(|(state, method)| *state == ItemState::Running && *method == Method::Window)
    }

    pub fn is_busy(&self) -> bool {
        self.stage == Stage::Running || self.cleanup.cleaning.is_some()
    }

    /// Whether it is worth following from the other pages: from the start until the summary is
    /// seen.
    pub fn is_docked(&self) -> bool {
        match self.stage {
            Stage::Running | Stage::Leftovers => true,
            Stage::Done => !self.seen,
        }
    }

    pub fn apply(&mut self, event: Event) {
        match event {
            Event::RestorePointStarted => self.preparing = true,
            Event::RestorePointFinished(_) => self.preparing = false,
            Event::Started(index) => self.states[index] = ItemState::Running,
            Event::Trying(index, method) => self.methods[index] = method,
            Event::Postponed(index) => self.states[index] = ItemState::Waiting,
            Event::Finished(index, outcome) => self.states[index] = ItemState::Finished(outcome),
        }
    }

    pub fn finished(&self) -> usize {
        self.states
            .iter()
            .filter(|state| matches!(state, ItemState::Finished(_)))
            .count()
    }

    /// Applications whose uninstaller is at work. The silent ones can be several.
    pub fn running(&self) -> impl Iterator<Item = &Arc<App>> {
        self.apps
            .iter()
            .zip(&self.states)
            .filter(|(_, state)| **state == ItemState::Running)
            .map(|(app, _)| app)
    }

    pub fn removed(&self) -> impl Iterator<Item = &Arc<App>> {
        self.finished_as(Outcome::is_gone)
    }

    fn finished_as(&self, wanted: impl Fn(&Outcome) -> bool) -> impl Iterator<Item = &Arc<App>> {
        self.apps
            .iter()
            .zip(&self.states)
            .filter(move |(_, state)| matches!(state, ItemState::Finished(end) if wanted(end)))
            .map(|(app, _)| app)
    }

    /// Applications that are still there, with the reason.
    pub fn remaining(&self) -> impl Iterator<Item = (&Arc<App>, &Outcome)> {
        self.apps
            .iter()
            .zip(&self.states)
            .filter_map(|(app, state)| match state {
                ItemState::Finished(outcome) if !outcome.is_gone() => Some((app, outcome)),
                _ => None,
            })
    }

    pub fn needs_restart(&self) -> bool {
        self.states
            .contains(&ItemState::Finished(Outcome::RestartNeeded))
    }

    /// Shows what the uninstallers left behind.
    pub fn found(&mut self, items: Vec<Leftover>) {
        self.left_behind = items
            .iter()
            .filter(|item| item.evidence.contains(&Evidence::WasInstallFolder))
            .filter(|item| self.uninstalled().any(|app| app.name == item.app))
            .map(|item| item.size)
            .sum();
        self.cleanup.replace(items);
    }

    /// Applications removed by their own uninstaller, which deletes files for good.
    fn uninstalled(&self) -> impl Iterator<Item = &Arc<App>> {
        self.finished_as(|outcome| matches!(outcome, Outcome::Removed | Outcome::RestartNeeded))
    }

    /// Space available again, without what is still in the Recycle Bin.
    pub fn freed(&self, recycle: bool) -> u64 {
        let apps = self.uninstalled().filter_map(|app| app.size).sum::<u64>();
        apps.saturating_sub(self.left_behind) + if recycle { 0 } else { self.report.freed }
    }

    /// Space that comes back once the Recycle Bin is emptied.
    pub fn recycled(&self, recycle: bool) -> u64 {
        let folders = self
            .finished_as(|outcome| *outcome == Outcome::Recycled)
            .filter_map(|app| app.size)
            .sum::<u64>();
        folders + if recycle { self.report.freed } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cleanest_core::{Scope, Source};
    use cleanest_core::leftovers::{Evidence, Target};

    fn item(name: &str, evidence: Evidence, size: u64) -> Leftover {
        Leftover {
            target: Target::Folder(name.into()),
            app: String::new(),
            size,
            evidence: vec![evidence],
        }
    }

    #[test]
    fn only_safe_items_are_chosen_and_failures_stay() {
        let mut cleanup = Cleanup::default();
        cleanup.replace(vec![
            item("a", Evidence::SameName, 1),
            item("b", Evidence::SimilarName, 2),
            item("c", Evidence::SameName, 4),
        ]);
        assert_eq!(cleanup.chosen_size(), 5);
        cleanup.toggle(1);
        cleanup.toggle(0);
        cleanup.toggle(9);
        assert_eq!(cleanup.chosen_size(), 6);

        let failed = cleanup.items[2].target.clone();
        let report = Report {
            failed: vec![(failed.clone(), "in use".into())],
            ..Default::default()
        };
        cleanup.retain_failed(&report);
        let left = cleanup.items.iter().map(|item| item.target.display()).collect::<Vec<_>>();
        assert_eq!(left, ["a", "c"]);
        assert!(cleanup.checked.is_empty());
    }

    #[test]
    fn leftovers_are_not_counted_twice() {
        let mut app = App::new("1", "First", Source::Desktop);
        app.size = Some(100);
        let mut flow = Flow::new(vec![Arc::new(app)], true);
        flow.apply(Event::Finished(0, Outcome::Removed));
        let mut left = item("a", Evidence::WasInstallFolder, 30);
        left.app = "First".into();
        flow.found(vec![left, item("b", Evidence::SameName, 5)]);
        flow.report.freed = 35;
        assert_eq!((flow.freed(true), flow.recycled(true)), (70, 35));
        assert_eq!((flow.freed(false), flow.recycled(false)), (105, 0));

        // Without its uninstaller, the folder is in the Recycle Bin whatever the preference.
        flow.apply(Event::Finished(0, Outcome::Recycled));
        flow.found(Vec::new());
        assert_eq!((flow.freed(false), flow.recycled(false)), (35, 100));
    }

    #[test]
    fn docked_from_the_start_until_the_summary_is_seen() {
        let app = |id: &str| Arc::new(App::new(id, id, Source::Desktop));
        let mut flow = Flow::new(vec![app("1"), app("2")], true);
        assert!(flow.is_docked());
        assert_eq!(flow.running().count(), 0);
        flow.apply(Event::Started(1));
        assert_eq!(flow.running().map(|app| app.id.as_str()).collect::<Vec<_>>(), ["2"]);
        assert!(flow.is_docked());
        flow.stage = Stage::Leftovers;
        assert!(flow.is_docked());
        flow.stage = Stage::Done;
        assert!(flow.is_docked());
        flow.seen = true;
        assert!(!flow.is_docked());
    }

    #[test]
    fn follows_each_way_of_removing() {
        let mut app = App::new("1", "First", Source::Desktop);
        app.scope = Scope::Machine;
        let mut flow = Flow::new(vec![Arc::new(app)], true);
        flow.apply(Event::Started(0));
        flow.apply(Event::Trying(0, Method::Hidden));
        assert!(!flow.follows_wizard());
        // Everything failed, so its wizard waits for the others to end.
        flow.apply(Event::Postponed(0));
        assert_eq!((flow.finished(), flow.running().count()), (0, 0));
        flow.apply(Event::Started(0));
        flow.apply(Event::Trying(0, Method::Window));
        assert!(flow.follows_wizard());
        flow.apply(Event::Finished(0, Outcome::Skipped));
        assert!(!flow.needs_admin());
        flow.apply(Event::Finished(0, Outcome::StillInstalled));
        assert!(flow.needs_admin());
    }

    #[test]
    fn progress_and_summary() {
        let mut first = App::new("1", "First", Source::Desktop);
        first.size = Some(100);
        let second = App::new("2", "Second", Source::Desktop);
        let mut flow = Flow::new(vec![Arc::new(first), Arc::new(second)], true);
        flow.apply(Event::Started(0));
        flow.apply(Event::Finished(0, Outcome::RestartNeeded));
        flow.apply(Event::Finished(1, Outcome::Cancelled));
        assert_eq!(flow.finished(), 2);
        assert_eq!(flow.removed().count(), 1);
        assert_eq!(flow.remaining().count(), 1);
        assert!(flow.needs_restart());
        assert_eq!(flow.freed(true), 100);
    }
}
