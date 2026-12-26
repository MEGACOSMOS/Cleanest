use crate::lang::Lang;
use crate::theme::{self, Palette, icon};
use cleanest_core::leftovers::{Confidence, Evidence, Leftover, Target};
use std::sync::Arc;
use windows_reactor::*;

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Toggle(usize),
    Reveal(usize),
}

#[derive(Clone, PartialEq)]
pub struct Input {
    pub index: usize,
    pub item: Arc<Leftover>,
    pub checked: bool,
    pub lang: Lang,
    pub palette: Palette,
    pub on_action: Callback<Action>,
}

pub struct LeftoverRow;

pub fn reason(evidence: Evidence, lang: Lang) -> &'static str {
    match evidence {
        Evidence::WasInstallFolder => lang.why_install_folder,
        Evidence::UninstallEntry => lang.why_uninstall_entry,
        Evidence::PointsToRemovedApp => lang.why_points,
        Evidence::NamedAfterProgram => lang.why_program_name,
        Evidence::SameName => lang.why_same_name,
        Evidence::SimilarName => lang.why_similar_name,
        Evidence::InsidePublisherFolder => lang.why_publisher_folder,
        Evidence::AppFolder => lang.why_app_folder,
        Evidence::Empty => lang.why_empty,
        Evidence::NoPrograms => lang.why_no_programs,
        Evidence::BrokenShortcut => lang.why_missing_target,
        Evidence::PublisherStillInstalled => lang.why_publisher_installed,
        Evidence::MatchesInstalledApp => lang.why_other_app,
    }
}

pub fn confidence_badge(confidence: Confidence, lang: Lang, palette: Palette) -> Border {
    let (text, color) = match confidence {
        Confidence::High => (lang.safe, palette.success()),
        Confidence::Medium => (lang.likely, palette.caution()),
        Confidence::Low => (lang.unsure, palette.critical()),
    };
    theme::badge(text, color, palette)
}

/// The last part of the target and where it is.
fn describe(item: &Leftover) -> (String, String) {
    let split = |path: &std::path::Path| {
        (
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            path.parent()
                .map(|parent| parent.display().to_string())
                .unwrap_or_default(),
        )
    };
    match &item.target {
        // These are often named after a GUID, which says nothing to anyone.
        Target::Key(path) if item.evidence.contains(&Evidence::UninstallEntry) => {
            (item.app.clone(), path.to_string())
        }
        Target::Folder(path) | Target::File(path) => split(path),
        Target::Key(path) => (
            path.leaf().to_string(),
            path.parent()
                .map(|parent| parent.to_string())
                .unwrap_or_default(),
        ),
        Target::Value(path, name) => (name.clone(), path.to_string()),
    }
}

impl Component for LeftoverRow {
    type Input = Input;
    type Message = ();

    fn create(_: &Input, _: &ComponentContext<Self>) -> Self {
        Self
    }

    fn view(&self, input: &Input, _: &mut ViewContext<Self>) -> View {
        let Input {
            index,
            item,
            lang,
            palette,
            ..
        } = input;
        let (index, lang, palette) = (*index, *lang, *palette);
        let (name, place) = describe(item);
        let reasons = item
            .evidence
            .iter()
            .map(|evidence| reason(*evidence, lang))
            .collect::<Vec<_>>()
            .join(", ");
        let code = match &item.target {
            Target::Folder(_) => icon::FOLDER,
            Target::File(_) => icon::DOCUMENT,
            Target::Key(_) | Target::Value(..) => icon::REGISTRY,
        };
        let act = |action: Action| {
            let on_action = input.on_action.clone();
            move || on_action.call(action)
        };

        let mut children: Vec<View> = vec![
            CheckBox::new()
                .min_width(0.0)
                .width(28.0)
                .vertical_alignment(VerticalAlignment::Center)
                .automation_name(&name)
                .is_checked(input.checked)
                .on_click(act(Action::Toggle(index)))
                .into(),
            theme::glyph(code, 18.0)
                .grid_column(1)
                .opacity(0.8)
                .horizontal_alignment(HorizontalAlignment::Left)
                .vertical_alignment(VerticalAlignment::Center)
                .into(),
            StackPanel::new()
                .grid_column(2)
                .spacing(1.0)
                .vertical_alignment(VerticalAlignment::Center)
                .children((theme::strong(name), theme::caption(&place)))
                .tooltip(format!("{}\n{reasons}", item.target.display())),
            confidence_badge(item.confidence(), lang, palette)
                .grid_column(3)
                .horizontal_alignment(HorizontalAlignment::Right)
                .tooltip(&reasons),
            theme::caption(if item.target.is_registry() {
                lang.registry.to_string()
            } else {
                lang.size(item.size)
            })
            .grid_column(4)
            .horizontal_alignment(HorizontalAlignment::Right)
            .vertical_alignment(VerticalAlignment::Center)
            .into(),
        ];
        if !item.target.is_registry() {
            children.push(
                Border::new()
                    .grid_column(5)
                    .horizontal_alignment(HorizontalAlignment::Right)
                    .vertical_alignment(VerticalAlignment::Center)
                    .content(theme::icon_button(
                        icon::OPEN,
                        lang.show_in_explorer,
                        act(Action::Reveal(index)),
                    ))
                    .into(),
            );
        }
        theme::card()
            .height(56.0)
            .margin(Thickness::new(0.0, 0.0, 0.0, 4.0))
            .padding(Thickness::new(12.0, 0.0, 10.0, 0.0))
            .corner_radius(4.0)
            .content(
                Grid::new()
                    .columns([
                        GridLength::Pixel(36.0),
                        GridLength::Pixel(34.0),
                        GridLength::STAR,
                        GridLength::Pixel(104.0),
                        GridLength::Pixel(84.0),
                        GridLength::Pixel(48.0),
                    ])
                    .children(children),
            )
            .into()
    }
}
