use crate::lang::Lang;
use crate::theme::{self, Palette, icon};
use cleanest_core::startup::{Entry, Kind};
use std::sync::Arc;
use windows_reactor::*;

#[derive(Clone, PartialEq)]
pub struct Input {
    pub entry: Arc<Entry>,
    pub lang: Lang,
    pub palette: Palette,
    pub on_toggle: Callback<(String, bool)>,
}

pub struct StartupRow;

impl Component for StartupRow {
    type Input = Input;
    type Message = ();

    fn create(_: &Input, _: &ComponentContext<Self>) -> Self {
        Self
    }

    fn view(&self, input: &Input, _: &mut ViewContext<Self>) -> View {
        let Input { entry, lang, palette, .. } = input;
        let (code, kind) = match entry.kind {
            Kind::Registry => (icon::POWER, lang.t("Registo", "Registry")),
            Kind::Folder => (icon::FOLDER, lang.t("Pasta de arranque", "Startup folder")),
            Kind::Task => (icon::CLOCK, lang.t("Tarefa agendada", "Scheduled task")),
            Kind::Service => (icon::SERVICE, lang.t("Serviço", "Service")),
        };
        let mut heading: Vec<View> = vec![
            theme::strong(&entry.name).into(),
            theme::badge(kind, palette.neutral(), *palette).into(),
        ];
        if entry.is_broken() {
            let text = lang.t("Ficheiro em falta", "Missing file");
            heading.push(theme::badge(text, palette.caution(), *palette).into());
        }
        let details = if entry.publisher.is_empty() {
            entry.command.clone()
        } else {
            format!("{}  ·  {}", entry.publisher, entry.command)
        };
        let on_toggle = input.on_toggle.clone();
        let id = entry.id.clone();
        theme::card()
            .height(60.0)
            .margin(Thickness::new(0.0, 0.0, 0.0, 4.0))
            .padding(Thickness::new(16.0, 0.0, 12.0, 0.0))
            .corner_radius(4.0)
            .content(
                Grid::new()
                    .columns([
                        GridLength::Pixel(40.0),
                        GridLength::STAR,
                        GridLength::Auto,
                    ])
                    .children((
                        theme::glyph(code, 18.0)
                            .opacity(0.8)
                            .horizontal_alignment(HorizontalAlignment::Left)
                            .vertical_alignment(VerticalAlignment::Center),
                        StackPanel::new()
                            .grid_column(1)
                            .spacing(1.0)
                            .vertical_alignment(VerticalAlignment::Center)
                            .opacity(if entry.enabled { 1.0 } else { 0.6 })
                            .children((
                                theme::row(8.0).children(heading),
                                theme::caption(details).tooltip(&entry.command),
                            )),
                        ToggleSwitch::new()
                            .grid_column(2)
                            .min_width(0.0)
                            // Its template keeps a gap for the label it does not have here.
                            .margin(Thickness::new(16.0, 0.0, -8.0, 0.0))
                            .vertical_alignment(VerticalAlignment::Center)
                            .automation_name(&entry.name)
                            .on_content("")
                            .off_content("")
                            .is_on(entry.enabled)
                            .on_toggled(move |on: bool| on_toggle.call((id.clone(), on))),
                    )),
            )
            .into()
    }
}
