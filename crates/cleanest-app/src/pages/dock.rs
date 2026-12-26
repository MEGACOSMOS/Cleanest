//! The uninstallation at a glance, below the other pages while its own is not open.

use super::{Context, floating};
use crate::flow::{Flow, Method, Stage};
use crate::lang::fill;
use crate::shell::{Message, Page, Shell};
use crate::theme::{self, icon};
use crate::widgets::app_row::app_icon;
use cleanest_core::App;
use std::sync::Arc;
use windows_reactor::*;

/// The room it takes below a page.
pub const HEIGHT: f64 = 92.0;

/// What the dock says about the current stage.
struct Status {
    /// Changes with the content, to animate it.
    key: String,
    mark: View,
    title: String,
    text: String,
    /// How far it is, or `None` if that is unknown.
    progress: Option<f64>,
    /// Whether something is running, rather than waiting for the user.
    busy: bool,
}

pub fn dock(shell: &Shell, context: &Context) -> Border {
    let open = shell.dock_open();
    let content = match &shell.flow {
        Some(flow) if flow.stage != Stage::Review => describe(shell, flow, open, context),
        _ => View::from(""),
    };
    floating(shell, open)
        .automation_id("dock")
        // As wide as it may be, so that it does not change size with every name.
        .horizontal_alignment(HorizontalAlignment::Stretch)
        .max_width(640.0)
        .height(HEIGHT - 28.0)
        .margin(Thickness::new(24.0, 8.0, 24.0, 20.0))
        .padding(Thickness::new(16.0, 0.0, 12.0, 0.0))
        .content(content)
}

fn describe(shell: &Shell, flow: &Flow, open: bool, context: &Context) -> View {
    let lang = shell.lang;
    let status = status(shell, flow);
    let stopping = flow.control.cancel.is_cancelled();
    // Keyed by their style too: a button that goes back to the default style loses its corners.
    let mut actions = Vec::<KeyedView>::new();
    if flow.stage == Stage::Running && !flow.searching {
        actions.push(keyed(
            "stop",
            Button::new()
                .style(ButtonStyle::Subtle)
                .automation_id("dock-stop")
                .is_enabled(open && !stopping)
                .on_click(context.callback(|()| Message::Stop))
                .content(if stopping { lang.stopping } else { lang.stop }),
        ));
    }
    // Stands out once there is something to decide.
    let (key, style) = if flow.stage == Stage::Leftovers && !status.busy {
        ("decide", ButtonStyle::Accent)
    } else {
        ("show", ButtonStyle::Default)
    };
    actions.push(keyed(
        key,
        Button::new()
            .style(style)
            .automation_id("dock-show")
            .is_enabled(open)
            .on_click(context.callback(|()| Message::Open(Page::Flow)))
            .content(lang.show),
    ));
    if flow.stage == Stage::Done {
        let close = context.callback(|()| Message::CloseDock);
        actions.push(keyed("close", theme::icon_button(icon::CANCEL, lang.close, close)));
    }
    Grid::new()
        .children((
            Grid::new()
                .columns([GridLength::STAR, GridLength::Auto])
                .column_spacing(16.0)
                .children((
                    theme::animated(
                        status.key,
                        Grid::new()
                            .columns([GridLength::Pixel(44.0), GridLength::STAR])
                            .children((
                                Border::new()
                                    .width(28.0)
                                    .height(28.0)
                                    .horizontal_alignment(HorizontalAlignment::Left)
                                    .vertical_alignment(VerticalAlignment::Center)
                                    .content(status.mark),
                                StackPanel::new()
                                    .grid_column(1)
                                    .spacing(1.0)
                                    .vertical_alignment(VerticalAlignment::Center)
                                    .children((
                                        theme::strong(status.title)
                                            .automation_live_setting(AutomationLiveSetting::Polite),
                                        theme::caption(status.text),
                                    )),
                            )),
                    ),
                    theme::row(4.0)
                        .grid_column(1)
                        .vertical_alignment(VerticalAlignment::Center)
                        .keyed_children(actions),
                )),
            Border::new()
                .vertical_alignment(VerticalAlignment::Bottom)
                .margin(Thickness::new(0.0, 0.0, 4.0, 3.0))
                .opacity(if status.busy { 1.0 } else { 0.0 })
                .opacity_transition(theme::NORMAL)
                .content(
                    ProgressBar::new()
                        .maximum(1.0)
                        .value(status.progress.unwrap_or(0.0))
                        .is_indeterminate(open && status.busy && status.progress.is_none()),
                ),
        ))
        .into()
}

fn status(shell: &Shell, flow: &Flow) -> Status {
    let lang = shell.lang;
    let palette = shell.palette;
    let glyph = |code: &str| theme::glyph(code, 20.0);
    let total = flow.apps.len();
    let share = |done: usize, total: usize| (done > 0).then(|| done as f64 / total.max(1) as f64);
    match flow.stage {
        Stage::Review | Stage::Running if flow.preparing => Status {
            key: "preparing".into(),
            mark: glyph(icon::SHIELD).into(),
            title: lang.preparing.into(),
            text: lang.creating_restore_point.into(),
            progress: None,
            busy: true,
        },
        Stage::Review | Stage::Running if flow.searching => Status {
            key: "searching".into(),
            mark: glyph(icon::SEARCH).into(),
            title: lang.looking_for_leftovers.into(),
            text: lang.checking_leftovers.into(),
            progress: None,
            busy: true,
        },
        Stage::Review | Stage::Running => {
            let running = flow.running().collect::<Vec<_>>();
            let position = fill(lang.progress, [flow.finished(), total]);
            // The one thing here that waits for the user.
            let wizard = running
                .iter()
                .any(|app| Method::of(app, flow.quiet) == Method::Window);
            let doing = if wizard { lang.follow_wizard } else { lang.uninstalling };
            Status {
                key: running.first().map_or("waiting", |app| app.id.as_str()).into(),
                mark: match running.first() {
                    Some(app) => app_icon(shell.source_icon(app), 28.0),
                    None => glyph(icon::DELETE).into(),
                },
                title: if running.is_empty() {
                    lang.uninstalling.into()
                } else {
                    names(running)
                },
                text: format!("{doing}  ·  {position}"),
                progress: share(flow.finished(), total),
                busy: true,
            }
        }
        Stage::Leftovers => {
            let count = flow.cleanup.checked.len();
            match flow.cleanup.cleaning {
                Some(done) => Status {
                    key: "cleaning".into(),
                    mark: glyph(icon::BROOM).into(),
                    title: lang.cleanup.into(),
                    text: fill(lang.progress, [done, count]),
                    progress: share(done, count),
                    busy: true,
                },
                None => Status {
                    key: "leftovers".into(),
                    mark: glyph(icon::BROOM).foreground(ThemeBrush::AccentText).into(),
                    title: lang.leftovers_title.into(),
                    text: format!(
                        "{}  ·  {}",
                        lang.count(lang.items_selected, count),
                        lang.size(flow.cleanup.chosen_size())
                    ),
                    progress: None,
                    busy: false,
                },
            }
        }
        Stage::Done => {
            let removed = flow.removed().collect::<Vec<_>>();
            let (code, color, title, text) = if removed.is_empty() {
                let remaining = flow.remaining().map(|(app, _)| app).collect();
                (icon::INFO, palette.neutral(), lang.nothing_removed, names(remaining))
            } else {
                (icon::CHECK, palette.success(), lang.all_done, names(removed))
            };
            Status {
                key: "done".into(),
                mark: glyph(code).foreground(color).into(),
                title: title.into(),
                text,
                progress: None,
                busy: false,
            }
        }
    }
}

fn names(apps: Vec<&Arc<App>>) -> String {
    apps.iter().map(|app| app.name.as_str()).collect::<Vec<_>>().join(", ")
}
