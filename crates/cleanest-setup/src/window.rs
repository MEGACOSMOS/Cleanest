//! The window of the installer and uninstaller: one question, its progress and how it ended.

use cleanest_core::platform::com::Apartment;
use cleanest_core::platform::{process, shell};
use cleanest_core::settings::{Settings, Theme};
use setup::install::{self, Layout};
use setup::texts::Texts;
use std::time::Duration;
use windows_reactor::*;

const LOGO: &[u8] = include_bytes!("../../../assets/cleanest-small.png");
const ICON: &[u8] = include_bytes!("../../../assets/cleanest.ico");
const WIDTH: f64 = 500.0;
const HEIGHT: f64 = 400.0;
const NORMAL: Duration = Duration::from_millis(280);

type Payload = &'static [(&'static str, &'static [u8])];

/// What this program was opened to do.
#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    layout: Layout,
    /// Nothing for the uninstaller.
    payload: Payload,
}

impl Job {
    pub fn new(layout: Layout, payload: Payload) -> Self {
        Self { layout, payload }
    }

    pub fn is_uninstall(&self) -> bool {
        self.payload.is_empty()
    }

    pub fn run(&self, forget: bool) -> Result<(), String> {
        if self.is_uninstall() {
            install::uninstall(&self.layout, forget)
        } else {
            install::install(&self.layout, self.payload)
        }
        .map_err(|error| error.to_string())
    }

    /// Opens Cleanest, with the rights this program has only if it would ask for them anyway.
    fn open(&self) {
        let program = self.layout.program();
        if Settings::load().elevate && process::is_elevated() && process::is_session_user() {
            _ = std::process::Command::new(program).spawn();
        } else {
            shell::open(program);
        }
    }
}

#[derive(Debug, PartialEq)]
enum Stage {
    Ready,
    Working,
    Done,
    Failed(String),
}

#[derive(Debug)]
pub enum Message {
    Scheme(ColorScheme),
    Forget,
    Start,
    Finished(Result<(), String>),
    Reveal,
    Open,
    Close,
}

pub struct Window {
    texts: &'static Texts,
    stage: Stage,
    /// Whether an earlier version was there when the window opened.
    update: bool,
    forget: bool,
    /// The one chosen in Cleanest.
    theme: Theme,
    dark: bool,
    /// The mark at the end slides in one moment after its page.
    revealed: Option<ComponentTimer>,
    shown: bool,
    icon: Option<IconFile>,
}

/// Windows only takes the icon of a window from a file.
struct IconFile(std::path::PathBuf);

impl IconFile {
    fn new() -> Option<Self> {
        let file = std::env::temp_dir().join(format!("cleanest-setup-{}.ico", std::process::id()));
        std::fs::write(&file, ICON).ok()?;
        Some(Self(file))
    }
}

impl Drop for IconFile {
    fn drop(&mut self) {
        _ = std::fs::remove_file(&self.0);
    }
}

impl Component for Window {
    type Input = Job;
    type Message = Message;

    fn create(job: &Job, _: &ComponentContext<Self>) -> Self {
        Self {
            texts: Texts::current(),
            stage: Stage::Ready,
            update: job.layout.is_installed(),
            forget: false,
            theme: Settings::load().theme,
            dark: false,
            revealed: None,
            shown: false,
            icon: IconFile::new(),
        }
    }

    fn update(&mut self, message: Message, context: &ComponentContext<Self>) {
        match message {
            Message::Scheme(scheme) => self.dark = scheme == ColorScheme::Dark,
            Message::Forget => self.forget = !self.forget,
            Message::Start => {
                self.stage = Stage::Working;
                let job = context.input().clone();
                let forget = self.forget;
                _ = context.spawn_background(move |_| Message::Finished(job.run(forget)));
            }
            Message::Finished(result) => {
                self.stage = result.map_or_else(Stage::Failed, |()| Stage::Done);
                self.shown = false;
                self.revealed =
                    Some(context.set_timeout(Duration::from_millis(60), Message::Reveal));
            }
            Message::Reveal => self.shown = true,
            Message::Open => {
                let job = context.input().clone();
                // On its own thread, because it initializes COM differently from the window.
                _ = std::thread::spawn(move || {
                    let _com = Apartment::enter();
                    job.open();
                })
                .join();
                _ = context.close_window();
            }
            Message::Close => {
                _ = context.close_window();
            }
        }
    }

    fn view(&self, job: &Job, context: &mut ViewContext<Self>) -> View {
        context.window_title("Cleanest");
        context.on_color_scheme(context.callback(Message::Scheme));
        let mut visuals = WindowVisuals::new()
            .backdrop(SystemBackdrop::Mica)
            .theme(match self.theme {
                Theme::System => WindowTheme::System,
                Theme::Light => WindowTheme::Light,
                Theme::Dark => WindowTheme::Dark,
            })
            .client_size(WIDTH, HEIGHT)
            .maximizable(false)
            .constraints(WindowConstraints {
                min_width: Some(WIDTH),
                min_height: Some(HEIGHT),
                max_width: Some(WIDTH),
                max_height: Some(HEIGHT),
            });
        if let Some(icon) = &self.icon {
            visuals = visuals.icon(icon.0.display().to_string());
        }
        context.window_visuals(visuals);

        let (key, content) = match &self.stage {
            Stage::Ready => ("ready", self.ready(job, context)),
            Stage::Working => ("working", self.working(job)),
            Stage::Done => ("done", self.done(job)),
            Stage::Failed(error) => ("failed", self.failed(error)),
        };
        let buttons = self.buttons(job, context);
        Grid::new()
            .rows([GridLength::Auto, GridLength::STAR, GridLength::Auto])
            .children((
                TitleBar::new()
                    .title("Cleanest")
                    .icon(Icon::image_data(EncodedImage::from_static(LOGO))),
                Grid::new()
                    .grid_row(1)
                    .children_transitions([ThemeTransition::Entrance])
                    .keyed_children([keyed(key, content)]),
                Border::new()
                    .grid_row(2)
                    .padding(Thickness::xy(24.0, 16.0))
                    .min_height(65.0)
                    .background(ThemeBrush::CardBackground)
                    .border_brush(ThemeBrush::CardStroke)
                    .border_thickness(Thickness::new(0.0, 1.0, 0.0, 0.0))
                    .content(
                        StackPanel::new()
                            .orientation(Orientation::Horizontal)
                            .horizontal_alignment(HorizontalAlignment::Right)
                            .spacing(8.0)
                            .keyed_children(buttons),
                    ),
            ))
            .into()
    }
}

impl Window {
    fn ready(&self, job: &Job, context: &ViewContext<Self>) -> StackPanel {
        let texts = self.texts;
        let mut children: Vec<View> = vec![
            Image::new()
                .source_data(EncodedImage::from_static(LOGO))
                .width(72.0)
                .height(72.0)
                .margin(Thickness::new(0.0, 0.0, 0.0, 8.0))
                .into(),
        ];
        if job.is_uninstall() {
            children.extend([
                title(texts.uninstall_title).into(),
                body(texts.uninstall_text).into(),
                CheckBox::new()
                    .margin(Thickness::new(0.0, 12.0, 0.0, 0.0))
                    .horizontal_alignment(HorizontalAlignment::Center)
                    .automation_id("forget")
                    .automation_name(texts.forget)
                    .is_checked(self.forget)
                    .on_click(context.callback(|()| Message::Forget))
                    .content(body(texts.forget).opacity(1.0))
                    .into(),
                // Always takes its place, so that nothing moves when it appears.
                Border::new()
                    .opacity(if self.forget { 1.0 } else { 0.0 })
                    .opacity_transition(NORMAL)
                    .content(caption(texts.forget_text))
                    .into(),
            ]);
        } else {
            let heading = if self.update { texts.update_title } else { texts.install_title };
            let text = texts.install_text.replace("{}", env!("CARGO_PKG_VERSION"));
            children.extend([
                title(heading).into(),
                body(text).into(),
                caption(job.layout.folder.display().to_string()).into(),
            ]);
        }
        page().children(children)
    }

    fn working(&self, job: &Job) -> StackPanel {
        let text = if job.is_uninstall() {
            self.texts.uninstalling
        } else {
            self.texts.installing
        };
        page().children((
            title(text),
            ProgressBar::new()
                .width(280.0)
                .margin(Thickness::new(0.0, 16.0, 0.0, 0.0))
                .is_indeterminate(true),
        ))
    }

    fn done(&self, job: &Job) -> StackPanel {
        let green = if self.dark { Color::rgb(108, 203, 95) } else { Color::rgb(15, 123, 15) };
        let mark = self.mark("\u{e73e}", green);
        if job.is_uninstall() {
            page().children((mark, title(self.texts.uninstalled)))
        } else {
            let text = body(self.texts.installed_text);
            page().children((mark, title(self.texts.installed), text))
        }
    }

    fn failed(&self, error: &str) -> StackPanel {
        let red = if self.dark { Color::rgb(255, 153, 164) } else { Color::rgb(196, 43, 28) };
        page().children((
            self.mark("\u{e783}", red),
            title(self.texts.failed),
            body(error).is_text_selection_enabled(true),
        ))
    }

    fn mark(&self, glyph: &str, color: Color) -> Border {
        let tint = Color::argb(if self.dark { 38 } else { 26 }, color.r, color.g, color.b);
        Border::new()
            .width(72.0)
            .height(72.0)
            .corner_radius(36.0)
            .margin(Thickness::new(0.0, 0.0, 0.0, 8.0))
            .horizontal_alignment(HorizontalAlignment::Center)
            .background(tint)
            .opacity(if self.shown { 1.0 } else { 0.0 })
            .opacity_transition(NORMAL)
            .translation(0.0, if self.shown { 0.0 } else { 24.0 })
            .translation_transition(NORMAL)
            .content(FontIcon::new().glyph(glyph).font_size(32.0).foreground(color))
    }

    fn buttons(&self, job: &Job, context: &ViewContext<Self>) -> Vec<KeyedView> {
        let texts = self.texts;
        let button = |key: &'static str, label: &str, message: fn() -> Message, accent: bool| {
            let style = if accent { ButtonStyle::Accent } else { ButtonStyle::Default };
            let button = Button::new()
                .style(style)
                .min_width(112.0)
                .automation_id(key)
                .on_click(context.callback(move |()| message()))
                .content(label);
            keyed(key, button)
        };
        let action = match (job.is_uninstall(), self.update) {
            (true, _) => texts.uninstall,
            (false, true) => texts.update,
            (false, false) => texts.install,
        };
        match &self.stage {
            Stage::Ready => vec![
                button("cancel", texts.cancel, || Message::Close, false),
                button("start", action, || Message::Start, true),
            ],
            Stage::Working => Vec::new(),
            Stage::Done if job.is_uninstall() => {
                vec![button("finish", texts.close, || Message::Close, true)]
            }
            Stage::Done => vec![
                button("close", texts.close, || Message::Close, false),
                button("open", texts.open, || Message::Open, true),
            ],
            Stage::Failed(_) => vec![
                button("close", texts.close, || Message::Close, false),
                button("retry", texts.retry, || Message::Start, true),
            ],
        }
    }
}

fn page() -> StackPanel {
    StackPanel::new()
        .spacing(6.0)
        .margin(Thickness::xy(32.0, 0.0))
        .vertical_alignment(VerticalAlignment::Center)
}

fn title(text: impl AsRef<str>) -> TextBlock {
    TextBlock::new()
        .text(text)
        .font_size(24.0)
        .font_weight(FontWeight::SEMI_BOLD)
        .text_wrapping(TextWrapping::Wrap)
        .text_alignment(TextAlignment::Center)
        .automation_heading_level(AutomationHeadingLevel::Level1)
}

fn body(text: impl AsRef<str>) -> TextBlock {
    TextBlock::new()
        .text(text)
        .opacity(0.8)
        .text_wrapping(TextWrapping::Wrap)
        .text_alignment(TextAlignment::Center)
}

fn caption(text: impl AsRef<str>) -> TextBlock {
    body(text).font_size(12.0).opacity(0.68)
}
