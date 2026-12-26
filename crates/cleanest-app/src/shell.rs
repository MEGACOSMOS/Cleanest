//! The window: its state, and how messages change it.

use crate::flow::{Cleanup, Flow, ItemState, Stage};
use crate::lang::{Lang, fill};
use crate::theme::{self, Palette};
use crate::widgets::{app_row, leftover_row};
use crate::work::{self, Feed, Job};
use crate::{demo, pages};
use cleanest_core::leftovers::{Confidence, Leftover, Target};
use cleanest_core::platform::{env, process, shell as explorer};
use cleanest_core::settings::{Settings, Theme};
use cleanest_core::startup::{self, Entry};
use cleanest_core::{App, Cancel, Source, export, uninstall};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::Duration;
use windows_reactor::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Launch {
    /// Show made-up data and change nothing on the computer.
    pub demo: bool,
    /// Continue with the selection made before restarting as administrator.
    pub resume: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Page {
    Apps,
    Flow,
    Startup,
    Cleanup,
    Settings,
    /// Opens from the settings.
    Licenses,
}

impl Page {
    pub fn tag(self) -> &'static str {
        match self {
            Self::Apps => "apps",
            Self::Flow => "flow",
            Self::Startup => "startup",
            Self::Cleanup => "cleanup",
            Self::Settings => "settings",
            Self::Licenses => "licenses",
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        [
            Self::Apps,
            Self::Flow,
            Self::Startup,
            Self::Cleanup,
            Self::Settings,
        ]
        .into_iter()
        .find(|page| page.tag() == tag)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Category {
    All,
    Programs,
    Store,
    Games,
    Packages,
    Unregistered,
    Broken,
}

impl Category {
    pub const ALL: [Self; 7] = [
        Self::All,
        Self::Programs,
        Self::Store,
        Self::Games,
        Self::Packages,
        Self::Unregistered,
        Self::Broken,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::All => lang.category_all,
            Self::Programs => lang.programs,
            Self::Store => "Store",
            Self::Games => "Steam",
            Self::Packages => lang.packages,
            Self::Unregistered => lang.unregistered,
            Self::Broken => lang.broken,
        }
    }

    pub fn accepts(self, app: &App) -> bool {
        match self {
            Self::All => true,
            Self::Programs => app.source == Source::Desktop,
            Self::Store => app.source == Source::Store,
            Self::Games => app.source == Source::Steam,
            Self::Packages => matches!(app.source, Source::Scoop | Source::Chocolatey),
            Self::Unregistered => app.source == Source::Portable,
            Self::Broken => app.broken,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sort {
    Name,
    Size,
    Date,
    Publisher,
}

impl Sort {
    pub const ALL: [Self; 4] = [Self::Name, Self::Size, Self::Date, Self::Publisher];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::Name => lang.name_label,
            Self::Size => lang.size_label,
            Self::Date => lang.install_date,
            Self::Publisher => lang.publisher,
        }
    }
}

/// What the button in a notice does.
#[derive(Clone, Debug, PartialEq)]
pub enum NoticeAction {
    Reveal(std::path::PathBuf),
    Elevate,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub severity: InfoBarSeverity,
    pub text: String,
    pub action: Option<NoticeAction>,
}

#[derive(Clone, Copy, Debug)]
pub enum Choice {
    Safe,
    All,
    None,
}

#[derive(Clone, Copy, Debug)]
pub enum Toggle {
    Elevate,
    Quiet,
    RestorePoint,
    Recycle,
    FindLeftovers,
    ShowSystem,
    ShowUpdates,
    ShowStore,
    ShowPortable,
}

#[derive(Debug)]
pub enum Message {
    Idle,
    Navigate(Option<String>),
    Search(String),
    Scheme(ColorScheme),
    Resized(f64),
    Pulse,

    Refresh,
    Scanned(Vec<App>),
    Feed(Receiver<Feed>, Vec<Feed>),
    Category(Option<String>),
    Sort(Option<usize>),
    App(app_row::Action),
    CloseDetails,
    SelectVisible,
    ClearSelection,
    Escape,
    Export(bool),

    Review,
    FlowQuiet(bool),
    Start,
    Skip(usize),
    Stop,
    Retry,
    Finish,
    Celebrate,
    CloseDock,
    Elevate,
    RestartWindows,

    Leftover(leftover_row::Action),
    Choose(Choice),
    Clean,
    Ignore,
    FindOrphans,
    OrphansFound(Vec<Leftover>),

    StartupLoaded(Vec<Entry>),
    StartupToggle((String, bool)),
    StartupChanged(String, bool, Result<(), String>),

    SetTheme(Option<usize>),
    SetLanguage(Option<usize>),
    SetParallel(Option<usize>),
    Set(Toggle, bool),
    OpenBackups,
    Open(Page),
    OpenLink(&'static str),

    NoticeAction,
    DismissNotice,
}

pub struct Shell {
    pub launch: Launch,
    pub settings: Settings,
    pub lang: Lang,
    pub palette: Palette,
    pub elevated: bool,
    pub width: f64,
    pub page: Page,

    pub scanning: bool,
    /// Alternates while loading, to make the placeholders breathe.
    pub pulse: bool,
    pub apps: Vec<Arc<App>>,
    pub icons: HashMap<String, EncodedImage>,
    pub visible: Rc<Vec<Arc<App>>>,
    pub revision: u64,
    pub search: String,
    pub category: Category,
    pub sort: Sort,
    pub selected: BTreeSet<String>,
    pub details_open: bool,
    /// Kept while the panel slides out, so it does not go blank on the way.
    pub details: Option<Arc<App>>,

    pub flow: Option<Flow>,
    pub cleanup: Cleanup,
    pub orphans_loaded: bool,
    pub orphans_loading: bool,
    pub startup: Option<Vec<Arc<Entry>>>,

    pub notice: Option<Notice>,
    pub notice_open: bool,

    enrich: Cancel,
    resume: Vec<String>,
    pulse_timer: Option<ComponentTimer>,
    notice_timer: Option<ComponentTimer>,
    celebrate_timer: Option<ComponentTimer>,
    window_icon: Option<String>,
}

impl Component for Shell {
    type Input = Launch;
    type Message = Message;

    fn create(launch: &Launch, context: &ComponentContext<Self>) -> Self {
        let settings = Settings::load();
        let mut shell = Self {
            launch: *launch,
            lang: Lang::resolve(&settings.language),
            settings,
            palette: Palette::default(),
            elevated: process::is_elevated(),
            width: 1180.0,
            page: Page::Apps,
            scanning: false,
            pulse: false,
            apps: Vec::new(),
            icons: HashMap::new(),
            visible: Rc::default(),
            revision: 0,
            search: String::new(),
            category: Category::All,
            sort: Sort::Name,
            selected: BTreeSet::new(),
            details_open: false,
            details: None,
            flow: None,
            cleanup: Cleanup::default(),
            orphans_loaded: false,
            orphans_loading: false,
            startup: None,
            notice: None,
            notice_open: false,
            enrich: Cancel::new(),
            resume: if launch.resume {
                work::take_selection()
            } else {
                Vec::new()
            },
            pulse_timer: None,
            notice_timer: None,
            celebrate_timer: None,
            window_icon: window_icon(),
        };
        shell.refresh(context);
        shell
    }

    fn update(&mut self, message: Message, context: &ComponentContext<Self>) {
        match message {
            Message::Idle => {}
            Message::Navigate(tag) => {
                if let Some(page) = tag.as_deref().and_then(Page::from_tag) {
                    self.open_page(page, context);
                }
            }
            Message::Search(text) => {
                if self.search != text {
                    self.search = text;
                    if !matches!(self.page, Page::Apps | Page::Startup) {
                        self.page = Page::Apps;
                    }
                    self.arrange();
                }
            }
            Message::Scheme(scheme) => self.palette.dark = scheme == ColorScheme::Dark,
            Message::Resized(width) => self.width = width,
            Message::Pulse => {
                self.pulse = !self.pulse;
                self.pulse_timer = self
                    .is_loading()
                    .then(|| context.set_timeout(theme::SLOW, Message::Pulse));
            }

            Message::Refresh => match self.page {
                Page::Startup => self.load_startup(context),
                Page::Cleanup => self.find_orphans(context),
                Page::Apps => self.refresh(context),
                Page::Flow | Page::Settings | Page::Licenses => {}
            },
            Message::Scanned(apps) => {
                self.scanning = false;
                self.set_apps(apps, context);
                let resume = std::mem::take(&mut self.resume);
                if !resume.is_empty() {
                    self.selected = self
                        .apps
                        .iter()
                        .filter(|app| !app.protected && resume.contains(&app.id))
                        .map(|app| app.id.clone())
                        .collect();
                    self.review();
                }
                self.reload_orphans(context);
            }
            Message::Feed(feed, batch) => {
                for item in batch {
                    self.receive(item, context);
                }
                work::listen(feed, context);
            }
            Message::Category(label) => {
                let category = Category::ALL
                    .into_iter()
                    .find(|category| Some(category.label(self.lang)) == label.as_deref());
                if let Some(category) = category
                    && category != self.category
                {
                    self.category = category;
                    self.arrange();
                }
            }
            Message::Sort(index) => {
                if let Some(&sort) = index.and_then(|index| Sort::ALL.get(index))
                    && sort != self.sort
                {
                    self.sort = sort;
                    self.arrange();
                }
            }
            Message::App(action) => self.app_action(action),
            Message::CloseDetails => self.details_open = false,
            Message::SelectVisible => {
                self.selected.extend(
                    self.visible
                        .iter()
                        .filter(|app| !app.protected)
                        .map(|app| app.id.clone()),
                );
            }
            Message::ClearSelection => self.selected.clear(),
            Message::Escape => {
                if self.notice_open {
                    self.notice_open = false;
                } else if self.details_open {
                    self.details_open = false;
                } else if self.page == Page::Licenses {
                    self.page = Page::Settings;
                } else {
                    self.selected.clear();
                }
            }
            Message::Export(json) => self.export(json, context),

            Message::Review => self.review(),
            Message::FlowQuiet(on) => {
                if let Some(flow) = &mut self.flow {
                    flow.quiet = on;
                }
            }
            Message::Start => self.start(context),
            Message::Skip(index) => {
                if let Some(flow) = &self.flow {
                    flow.control.skip(index);
                }
            }
            Message::Stop => {
                if let Some(flow) = &self.flow {
                    flow.control.cancel.cancel();
                }
            }
            Message::Retry => {
                if let Some(flow) = self.flow.take() {
                    let apps = flow.remaining().map(|(app, _)| Arc::clone(app)).collect();
                    // The silent attempt failed, so let the uninstallers show what is wrong.
                    self.flow = Some(Flow::new(apps, false));
                }
            }
            Message::Finish => {
                self.flow = None;
                self.page = Page::Apps;
            }
            Message::Celebrate => {
                if let Some(flow) = &mut self.flow {
                    flow.celebrated = true;
                }
            }
            Message::CloseDock => {
                if let Some(flow) = &mut self.flow {
                    flow.seen = true;
                }
            }
            Message::Elevate => self.elevate(context),
            Message::RestartWindows => {
                if !self.launch.demo {
                    _ = explorer::restart_windows();
                }
            }

            Message::Leftover(action) => {
                let cleanup = self.active_cleanup();
                match action {
                    leftover_row::Action::Toggle(index) => cleanup.toggle(index),
                    leftover_row::Action::Reveal(index) => {
                        if let Some(Target::Folder(path) | Target::File(path)) =
                            cleanup.items.get(index).map(|item| &item.target)
                        {
                            explorer::reveal(path);
                        }
                    }
                }
            }
            Message::Choose(choice) => self.active_cleanup().choose(|item| match choice {
                Choice::Safe => item.confidence() == Confidence::High,
                Choice::All => true,
                Choice::None => false,
            }),
            Message::Clean => {
                let (demo, recycle) = (self.launch.demo, self.settings.recycle);
                let cleanup = self.active_cleanup();
                let items = cleanup.chosen();
                if cleanup.cleaning.is_none() && !items.is_empty() {
                    cleanup.cleaning = Some(0);
                    work::clean(demo, items, recycle, context);
                }
            }
            Message::Ignore => self.complete_flow(context),
            Message::FindOrphans => self.find_orphans(context),
            Message::OrphansFound(items) => {
                self.orphans_loading = false;
                self.orphans_loaded = true;
                self.cleanup.replace(items);
            }

            Message::StartupLoaded(entries) => {
                self.startup = Some(entries.into_iter().map(Arc::new).collect());
            }
            Message::StartupToggle((id, enabled)) => self.toggle_startup(id, enabled, context),
            Message::StartupChanged(id, enabled, result) => {
                if let Err(error) = result {
                    self.set_startup(&id, !enabled);
                    let needs_admin = !self.elevated;
                    let text = if needs_admin {
                        self.lang.needs_admin.to_string()
                    } else {
                        error
                    };
                    let action = needs_admin.then_some(NoticeAction::Elevate);
                    self.notify(InfoBarSeverity::Warning, text, action, context);
                }
            }

            Message::SetTheme(index) => {
                self.settings.theme = match index {
                    Some(1) => Theme::Light,
                    Some(2) => Theme::Dark,
                    _ => Theme::System,
                };
                self.save();
            }
            Message::SetLanguage(index) => {
                // The first one is that of Windows.
                let chosen = index
                    .unwrap_or(0)
                    .checked_sub(1)
                    .and_then(|index| Lang::ALL.get(index));
                self.settings.language = chosen.map_or("system", |lang| lang.tag()).into();
                self.lang = Lang::resolve(&self.settings.language);
                self.save();
            }
            Message::SetParallel(index) => {
                self.settings.parallel = index.unwrap_or(1) + 1;
                self.save();
            }
            Message::Set(toggle, on) => self.set(toggle, on, context),
            Message::OpenBackups => {
                let folder = env::app_dir().join("Backups");
                _ = std::fs::create_dir_all(&folder);
                explorer::open(&folder);
            }
            Message::Open(page) => self.open_page(page, context),
            Message::OpenLink(url) => explorer::open(url),

            Message::NoticeAction => {
                self.notice_open = false;
                match self
                    .notice
                    .as_ref()
                    .and_then(|notice| notice.action.clone())
                {
                    Some(NoticeAction::Reveal(path)) => explorer::reveal(&path),
                    Some(NoticeAction::Elevate) => self.elevate(context),
                    None => {}
                }
            }
            Message::DismissNotice => self.notice_open = false,
        }
    }

    fn view(&self, _: &Launch, context: &mut ViewContext<Self>) -> View {
        pages::window(self, context)
    }
}

impl Shell {
    /// Whether something is loading that the page shows placeholders for.
    pub fn is_loading(&self) -> bool {
        self.scanning
            || self.orphans_loading
            || (self.page == Page::Startup && self.startup.is_none())
    }

    /// Whether the dock shows the uninstallation, because its own page is not open.
    pub fn dock_open(&self) -> bool {
        self.page != Page::Flow && self.flow.as_ref().is_some_and(Flow::is_docked)
    }

    pub fn window_icon(&self) -> Option<&str> {
        self.window_icon.as_deref()
    }

    pub fn is_listed(&self, app: &App) -> bool {
        (self.settings.show_system || !app.system) && (self.settings.show_updates || !app.update)
    }

    pub fn selected_apps(&self) -> impl Iterator<Item = &Arc<App>> {
        self.apps
            .iter()
            .filter(|app| self.selected.contains(&app.id))
    }

    /// Whether restarting as administrator would avoid prompts for the current uninstallation.
    pub fn should_elevate(&self) -> bool {
        !self.elevated
            && self
                .flow
                .as_ref()
                .is_some_and(|flow| flow.apps.iter().any(|app| app.needs_admin() && !app.broken))
    }

    fn animate_loading(&mut self, context: &ComponentContext<Self>) {
        if self.pulse_timer.is_none() {
            self.pulse_timer = Some(context.set_timeout(Duration::from_millis(30), Message::Pulse));
        }
    }

    fn open_page(&mut self, page: Page, context: &ComponentContext<Self>) {
        if page == Page::Flow && self.flow.is_none() {
            return;
        }
        self.page = page;
        if page == Page::Flow
            && let Some(flow) = &mut self.flow
        {
            flow.seen = flow.stage == Stage::Done;
        }
        if page == Page::Startup && self.startup.is_none() {
            self.load_startup(context);
        }
        if page == Page::Cleanup && !self.orphans_loaded && !self.scanning {
            self.find_orphans(context);
        }
    }

    fn refresh(&mut self, context: &ComponentContext<Self>) {
        if !self.scanning {
            self.scanning = true;
            self.animate_loading(context);
            work::scan(self.launch.demo, &self.settings, context);
        }
    }

    /// Replaces the applications, keeping what was already learned about them.
    fn set_apps(&mut self, apps: Vec<App>, context: &ComponentContext<Self>) {
        let sizes = self
            .apps
            .iter()
            .filter_map(|app| Some((app.id.clone(), app.size?)))
            .collect::<HashMap<_, _>>();
        self.apps = apps
            .into_iter()
            .map(|mut app| {
                app.size = app.size.or_else(|| sizes.get(&app.id).copied());
                Arc::new(app)
            })
            .collect();
        let apps = &self.apps;
        self.selected
            .retain(|id| apps.iter().any(|app| app.id == *id));
        if let Some(details) = &self.details
            && !apps.iter().any(|app| app.id == details.id)
        {
            self.details_open = false;
        }
        self.arrange();

        self.enrich.cancel();
        self.enrich = Cancel::new();
        let listed = self
            .apps
            .iter()
            .filter(|app| self.is_listed(app))
            .filter(|app| app.size.is_none() || !self.icons.contains_key(&app.id))
            .cloned()
            .collect::<Vec<_>>();
        if !self.launch.demo {
            work::enrich(&listed, &self.enrich, context);
        }
    }

    /// Applies the search, category and order.
    fn arrange(&mut self) {
        let words = self
            .search
            .to_lowercase()
            .split_whitespace()
            .map(str::to_string)
            .collect::<Vec<_>>();
        if self.category != Category::All
            && !self
                .apps
                .iter()
                .any(|app| self.is_listed(app) && self.category.accepts(app))
        {
            self.category = Category::All;
        }
        let mut visible = self
            .apps
            .iter()
            .filter(|app| self.is_listed(app) && self.category.accepts(app))
            .filter(|app| {
                let text = format!("{} {}", app.name, app.publisher).to_lowercase();
                words.iter().all(|word| text.contains(word))
            })
            .cloned()
            .collect::<Vec<_>>();
        // The list is already in name order and sorting is stable, so equal items stay in it.
        match self.sort {
            Sort::Name => {}
            Sort::Size => visible.sort_by_key(|app| std::cmp::Reverse(app.size)),
            Sort::Date => visible.sort_by_key(|app| std::cmp::Reverse(app.installed)),
            Sort::Publisher => visible
                .sort_by_cached_key(|app| (app.publisher.is_empty(), app.publisher.to_lowercase())),
        }
        self.visible = Rc::new(visible);
        self.revision += 1;
    }

    fn receive(&mut self, item: Feed, context: &ComponentContext<Self>) {
        match item {
            Feed::Size(id, size) => {
                if let Some(app) = self.apps.iter_mut().find(|app| app.id == id) {
                    Arc::make_mut(app).size = Some(size);
                    let app = Arc::clone(app);
                    if let Some(details) = &mut self.details
                        && details.id == id
                    {
                        *details = Arc::clone(&app);
                    }
                    if let Some(flow) = &mut self.flow
                        && let Some(known) = flow.apps.iter_mut().find(|known| known.id == id)
                    {
                        *known = Arc::clone(&app);
                    }
                    // Sorted lists settle once, below, instead of jumping for every result.
                    let visible = Rc::make_mut(&mut self.visible);
                    if let Some(known) = visible.iter_mut().find(|known| known.id == id) {
                        *known = app;
                    }
                }
                if self.sort == Sort::Size {
                    self.arrange();
                }
            }
            Feed::Icon(id, data) => {
                self.icons.insert(id, EncodedImage::new(data));
            }
            Feed::Uninstall(event) => {
                if let Some(flow) = &mut self.flow {
                    flow.apply(event);
                }
            }
            Feed::Scanning => {
                if let Some(flow) = &mut self.flow {
                    flow.searching = true;
                }
            }
            Feed::Scanned(apps, items) => {
                self.set_apps(apps, context);
                self.orphans_loaded = false;
                self.reload_orphans(context);
                if let Some(flow) = &mut self.flow {
                    flow.searching = false;
                    let any = !items.is_empty();
                    flow.found(items);
                    if any {
                        flow.stage = Stage::Leftovers;
                    } else {
                        self.complete_flow(context);
                    }
                }
            }
            Feed::CleanProgress(index) => {
                let cleanup = self.active_cleanup();
                if cleanup.cleaning.is_some() {
                    cleanup.cleaning = Some(index);
                }
            }
            Feed::Cleaned(report) => {
                let in_flow = self
                    .flow
                    .as_ref()
                    .is_some_and(|flow| flow.cleanup.cleaning.is_some());
                if in_flow {
                    if let Some(flow) = &mut self.flow {
                        flow.cleanup.retain_failed(&report);
                        flow.report = report;
                    }
                    self.complete_flow(context);
                } else {
                    self.cleanup.retain_failed(&report);
                    self.report_cleanup(&report, context);
                    self.reload_orphans(context);
                }
            }
        }
    }

    fn report_cleanup(
        &mut self,
        report: &cleanest_core::leftovers::Report,
        context: &ComponentContext<Self>,
    ) {
        let lang = self.lang;
        let removed = format!(
            "{} · {}",
            lang.count(lang.items_removed, report.removed),
            lang.size(report.freed)
        );
        if report.failed.is_empty() {
            let action = report.backup.clone().map(NoticeAction::Reveal);
            self.notify(InfoBarSeverity::Success, removed, action, context);
        } else {
            let failed = lang.count(lang.items_not_removed, report.failed.len());
            let action = (!self.elevated).then_some(NoticeAction::Elevate);
            self.notify(
                InfoBarSeverity::Warning,
                format!("{removed}. {failed}."),
                action,
                context,
            );
        }
    }

    /// The list the current page shows: that of the uninstallation or that of the cleanup page.
    fn active_cleanup(&mut self) -> &mut Cleanup {
        match &mut self.flow {
            // While cleaning, progress belongs to the flow whichever page is open.
            Some(flow) if self.page == Page::Flow || flow.cleanup.cleaning.is_some() => {
                &mut flow.cleanup
            }
            _ => &mut self.cleanup,
        }
    }

    fn app_action(&mut self, action: app_row::Action) {
        use app_row::Action;
        let (Action::Toggle(id)
        | Action::Open(id)
        | Action::Uninstall(id)
        | Action::Reveal(id)
        | Action::Website(id)) = &action;
        let Some(app) = self.apps.iter().find(|app| app.id == *id).cloned() else {
            return;
        };
        match action {
            Action::Toggle(id) => {
                if !app.protected && !self.selected.remove(&id) {
                    self.selected.insert(id);
                }
            }
            Action::Open(_) => {
                let same = self.details.as_ref().is_some_and(|open| open.id == app.id);
                self.details_open = !(self.details_open && same);
                self.details = Some(app);
            }
            Action::Uninstall(id) => {
                if !app.protected {
                    self.selected = BTreeSet::from([id]);
                    self.review();
                }
            }
            Action::Reveal(_) => {
                if let Some(location) = &app.location {
                    explorer::open(location);
                }
            }
            Action::Website(_) => {
                if let Some(website) = &app.website {
                    explorer::open(website);
                }
            }
        }
    }

    /// Opens the review step for the selection. Nothing runs until it is confirmed there.
    fn review(&mut self) {
        if self.flow.as_ref().is_some_and(Flow::is_busy) {
            self.page = Page::Flow;
            return;
        }
        let apps = self.selected_apps().cloned().collect::<Vec<_>>();
        if !apps.is_empty() {
            self.details_open = false;
            self.flow = Some(Flow::new(apps, self.settings.quiet));
            self.page = Page::Flow;
        }
    }

    fn start(&mut self, context: &ComponentContext<Self>) {
        let scan = work::scan_options(&self.settings);
        let Some(flow) = &mut self.flow else {
            return;
        };
        if flow.stage != Stage::Review {
            return;
        }
        flow.stage = Stage::Running;
        flow.states = vec![ItemState::Waiting; flow.apps.len()];
        self.selected.clear();
        let job = Job {
            apps: flow.apps.iter().map(|app| app.as_ref().clone()).collect(),
            options: uninstall::Options {
                quiet: flow.quiet,
                parallel: self.settings.parallel,
                restore_point: self.settings.restore_point && self.elevated,
            },
            find_leftovers: self.settings.find_leftovers,
            scan,
            control: Arc::clone(&flow.control),
            demo: self.launch.demo,
        };
        work::uninstall(job, context);
    }

    fn complete_flow(&mut self, context: &ComponentContext<Self>) {
        if let Some(flow) = &mut self.flow {
            flow.stage = Stage::Done;
            flow.celebrated = false;
            flow.seen = self.page == Page::Flow;
            self.celebrate_timer =
                Some(context.set_timeout(Duration::from_millis(80), Message::Celebrate));
        }
    }

    fn elevate(&mut self, context: &ComponentContext<Self>) {
        if self.launch.demo {
            return;
        }
        let ids = self
            .flow
            .as_ref()
            .filter(|flow| flow.stage == Stage::Review)
            .map(|flow| {
                flow.apps
                    .iter()
                    .map(|app| app.id.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let args = if ids.is_empty() || work::save_selection(&ids).is_err() {
            ""
        } else {
            "--resume"
        };
        // Declining the prompt just keeps this window open.
        if process::restart_elevated(args).is_ok() {
            _ = context.close_window();
        }
    }

    /// Looks again if the open page shows a list that an uninstallation made out of date.
    fn reload_orphans(&mut self, context: &ComponentContext<Self>) {
        if self.page == Page::Cleanup && !self.orphans_loaded {
            self.find_orphans(context);
        }
    }

    fn find_orphans(&mut self, context: &ComponentContext<Self>) {
        if self.orphans_loading || self.cleanup.cleaning.is_some() {
            return;
        }
        self.orphans_loading = true;
        self.animate_loading(context);
        let apps = self.apps.iter().map(|app| app.as_ref().clone()).collect();
        work::orphans(self.launch.demo, apps, context);
    }

    fn load_startup(&mut self, context: &ComponentContext<Self>) {
        self.startup = None;
        self.animate_loading(context);
        let demo = self.launch.demo;
        _ = context.spawn_background(move |_| {
            Message::StartupLoaded(if demo {
                demo::startup()
            } else {
                startup::scan()
            })
        });
    }

    fn set_startup(&mut self, id: &str, enabled: bool) -> Option<Entry> {
        let entry = self
            .startup
            .as_mut()?
            .iter_mut()
            .find(|entry| entry.id == id)?;
        Arc::make_mut(entry).enabled = enabled;
        Some(entry.as_ref().clone())
    }

    fn toggle_startup(&mut self, id: String, enabled: bool, context: &ComponentContext<Self>) {
        let unchanged = self
            .startup
            .iter()
            .flatten()
            .any(|entry| entry.id == id && entry.enabled == enabled);
        // Setting the switch from code raises the same event as clicking it.
        if unchanged {
            return;
        }
        // Show the new state at once, and take it back if Windows refuses.
        let Some(entry) = self.set_startup(&id, enabled) else {
            return;
        };
        if self.launch.demo {
            return;
        }
        _ = context.spawn_background(move |_| {
            let result = startup::set_enabled(&entry, enabled);
            Message::StartupChanged(id, enabled, result)
        });
    }

    fn export(&mut self, json: bool, context: &ComponentContext<Self>) {
        let apps = self
            .visible
            .iter()
            .map(|app| app.as_ref().clone())
            .collect::<Vec<_>>();
        let (text, extension) = if json {
            (export::json(&apps), "json")
        } else {
            (export::csv(&apps), "csv")
        };
        let folder = env::var("USERPROFILE")
            .map(|profile| profile.join("Downloads"))
            .filter(|folder| folder.is_dir())
            .unwrap_or_else(env::app_dir);
        // Never overwrite an earlier export.
        let file = (1..)
            .map(|number| {
                folder.join(if number == 1 {
                    format!("Cleanest.{extension}")
                } else {
                    format!("Cleanest ({number}).{extension}")
                })
            })
            .find(|file| !file.exists());
        let Some(file) = file else {
            return;
        };
        match std::fs::write(&file, text) {
            Ok(()) => {
                let text = fill(self.lang.list_saved, [file.display()]);
                let action = Some(NoticeAction::Reveal(file));
                self.notify(InfoBarSeverity::Success, text, action, context);
            }
            Err(error) => {
                self.notify(InfoBarSeverity::Error, error.to_string(), None, context);
            }
        }
    }

    fn set(&mut self, toggle: Toggle, on: bool, context: &ComponentContext<Self>) {
        let settings = &mut self.settings;
        let field = match toggle {
            Toggle::Elevate => &mut settings.elevate,
            Toggle::Quiet => &mut settings.quiet,
            Toggle::RestorePoint => &mut settings.restore_point,
            Toggle::Recycle => &mut settings.recycle,
            Toggle::FindLeftovers => &mut settings.find_leftovers,
            Toggle::ShowSystem => &mut settings.show_system,
            Toggle::ShowUpdates => &mut settings.show_updates,
            Toggle::ShowStore => &mut settings.show_store,
            Toggle::ShowPortable => &mut settings.show_portable,
        };
        if *field == on {
            return;
        }
        *field = on;
        self.save();
        match toggle {
            Toggle::ShowSystem | Toggle::ShowUpdates => self.arrange(),
            Toggle::ShowStore | Toggle::ShowPortable => self.refresh(context),
            _ => {}
        }
    }

    fn save(&self) {
        if !self.launch.demo {
            _ = self.settings.save();
        }
    }

    /// Shows a message that goes away by itself and never blocks the window.
    fn notify(
        &mut self,
        severity: InfoBarSeverity,
        text: String,
        action: Option<NoticeAction>,
        context: &ComponentContext<Self>,
    ) {
        self.notice = Some(Notice {
            severity,
            text,
            action,
        });
        self.notice_open = true;
        self.notice_timer =
            Some(context.set_timeout(Duration::from_secs(8), Message::DismissNotice));
    }

    pub fn source_icon(&self, app: &App) -> Option<&EncodedImage> {
        self.icons.get(&app.id)
    }
}

/// The window API only takes an icon from a file, so unpack the embedded one.
fn window_icon() -> Option<String> {
    const ICON: &[u8] = include_bytes!("../../../assets/cleanest.ico");
    let file = env::app_dir().join("cleanest.ico");
    if std::fs::read(&file).ok().as_deref() != Some(ICON) {
        std::fs::create_dir_all(file.parent()?).ok()?;
        std::fs::write(&file, ICON).ok()?;
    }
    Some(file.display().to_string())
}
