use crate::lang::Lang;
use crate::theme::{self, Palette, icon};
use cleanest_core::{App, Source};
use std::sync::Arc;
use windows_reactor::*;

pub const HEIGHT: f64 = 60.0;

#[derive(Clone, Debug)]
pub enum Action {
    Toggle(String),
    Open(String),
    Uninstall(String),
    Reveal(String),
    Website(String),
    Search(String),
}

#[derive(Clone, PartialEq)]
pub struct Input {
    pub app: Arc<App>,
    pub icon: Option<EncodedImage>,
    pub selected: bool,
    pub active: bool,
    /// Size relative to the largest application, from 0 to 1.
    pub share: f64,
    pub compact: bool,
    pub lang: Lang,
    pub palette: Palette,
    pub on_action: Callback<Action>,
}

pub struct AppRow;

pub fn app_icon(image: Option<&EncodedImage>, size: f64) -> View {
    match image {
        Some(image) => Image::new()
            .source_data(image.clone())
            .width(size)
            .height(size)
            .into(),
        None => theme::glyph(icon::APP, size * 0.75).opacity(0.45).into(),
    }
}

pub fn source_label(source: Source, lang: Lang) -> &'static str {
    match source {
        Source::Desktop => lang.program,
        Source::Store => "Microsoft Store",
        Source::Steam => "Steam",
        Source::Scoop => "Scoop",
        Source::Chocolatey => "Chocolatey",
        Source::Portable => lang.unregistered_app,
    }
}

impl Component for AppRow {
    type Input = Input;
    type Message = ();

    fn create(_: &Input, _: &ComponentContext<Self>) -> Self {
        Self
    }

    fn view(&self, input: &Input, _: &mut ViewContext<Self>) -> View {
        let app = &input.app;
        let lang = input.lang;
        let palette = input.palette;
        let act = |make: fn(String) -> Action| {
            let on_action = input.on_action.clone();
            let id = app.id.clone();
            move || on_action.call(make(id.clone()))
        };

        let mut heading = vec![theme::strong(&app.name).into()];
        if app.broken {
            let text = lang.no_uninstaller;
            heading.push(theme::badge(text, palette.caution(), palette).into());
        } else if app.source != Source::Desktop {
            let text = source_label(app.source, lang);
            heading.push(theme::badge(text, palette.neutral(), palette).into());
        }
        let details = match (app.publisher.is_empty(), app.version.is_empty()) {
            (false, false) => format!("{}  ·  {}", app.publisher, app.version),
            (false, true) => app.publisher.clone(),
            (true, false) => app.version.clone(),
            (true, true) => source_label(app.source, lang).to_string(),
        };
        let size = app
            .size
            .map_or_else(|| "–".to_string(), |size| lang.size(size));

        let content = Grid::new()
            .columns([
                GridLength::Pixel(48.0),
                GridLength::STAR,
                GridLength::Pixel(if input.compact { 0.0 } else { 110.0 }),
                GridLength::Pixel(96.0),
            ])
            .children((
                Border::new()
                    .width(32.0)
                    .height(32.0)
                    .horizontal_alignment(HorizontalAlignment::Left)
                    .vertical_alignment(VerticalAlignment::Center)
                    .content(app_icon(input.icon.as_ref(), 32.0)),
                StackPanel::new()
                    .grid_column(1)
                    .spacing(1.0)
                    .vertical_alignment(VerticalAlignment::Center)
                    .children((theme::row(8.0).children(heading), theme::caption(details))),
                theme::caption(
                    app.installed
                        .map(|date| lang.format_date(date))
                        .unwrap_or_default(),
                )
                .grid_column(2)
                .vertical_alignment(VerticalAlignment::Center),
                StackPanel::new()
                    .grid_column(3)
                    .spacing(5.0)
                    .vertical_alignment(VerticalAlignment::Center)
                    .children((
                        TextBlock::new()
                            .text(size)
                            .font_size(12.0)
                            .horizontal_alignment(HorizontalAlignment::Right),
                        Border::new()
                            .width(72.0)
                            .height(3.0)
                            .corner_radius(1.5)
                            .background(palette.fill())
                            .horizontal_alignment(HorizontalAlignment::Right)
                            .content(
                                Border::new()
                                    .width((72.0 * input.share).clamp(0.0, 72.0))
                                    .corner_radius(1.5)
                                    .horizontal_alignment(HorizontalAlignment::Left)
                                    .background(ThemeBrush::Accent),
                            ),
                    )),
            ));

        let mut menu = Vec::new();
        if !app.protected {
            menu.push(MenuItem::item("uninstall", lang.uninstall));
            menu.push(MenuItem::separator("line"));
        }
        menu.push(MenuItem::item("details", lang.details));
        if app.location.is_some() {
            menu.push(MenuItem::item("reveal", lang.open_location));
        }
        if app.website.is_some() {
            menu.push(MenuItem::item("website", lang.open_website));
        }
        menu.push(MenuItem::item("search", lang.search_online));
        let on_action = input.on_action.clone();
        let id = app.id.clone();
        let on_menu = move |key: Key| {
            let make = match key.as_str() {
                Some("uninstall") => Action::Uninstall,
                Some("details") => Action::Open,
                Some("reveal") => Action::Reveal,
                Some("website") => Action::Website,
                Some("search") => Action::Search,
                _ => return,
            };
            on_action.call(make(id.clone()));
        };

        let marked = input.selected || input.active;
        Grid::new()
            .height(HEIGHT)
            .margin(Thickness::new(0.0, 0.0, 0.0, 4.0))
            .children((
                Button::new()
                    .height(HEIGHT)
                    .padding(Thickness::new(48.0, 0.0, 16.0, 0.0))
                    .horizontal_alignment(HorizontalAlignment::Stretch)
                    .horizontal_content_alignment(HorizontalAlignment::Stretch)
                    .automation_name(&app.name)
                    .on_click(act(Action::Open))
                    .content(content),
                // On top of the button, not in it: a button passes its state on to the animated
                // icons it contains, and hovering over the row would draw the check mark.
                CheckBox::new()
                    .min_width(0.0)
                    .width(28.0)
                    .margin(Thickness::new(13.0, 0.0, 0.0, 0.0))
                    .horizontal_alignment(HorizontalAlignment::Left)
                    .vertical_alignment(VerticalAlignment::Center)
                    .automation_name(&app.name)
                    .is_enabled(!app.protected)
                    .is_checked(input.selected)
                    .on_click(act(Action::Toggle)),
                Border::new()
                    .width(3.0)
                    .height(24.0)
                    .corner_radius(1.5)
                    .horizontal_alignment(HorizontalAlignment::Left)
                    .vertical_alignment(VerticalAlignment::Center)
                    .is_hit_test_visible(false)
                    .background(ThemeBrush::Accent)
                    .opacity(if marked { 1.0 } else { 0.0 })
                    .opacity_transition(theme::FAST),
            ))
            .menu(Menu::new(menu, on_menu))
    }
}
