//! The uninstallation, step by step on a single page.

use super::Context;
use crate::flow::{Flow, ItemState, Stage};
use crate::lang::{Lang, fill};
use crate::shell::{Message, Shell, Toggle};
use crate::theme::{self, icon};
use crate::widgets::app_row::app_icon;
use cleanest_core::App;
use cleanest_core::uninstall::{Method, Outcome};
use std::sync::Arc;
use windows_reactor::*;

pub fn page(shell: &Shell, context: &Context) -> View {
    let Some(flow) = &shell.flow else {
        return View::from("");
    };
    let (key, content) = match flow.stage {
        Stage::Review => ("review", review(shell, flow, context)),
        Stage::Running => ("running", running(shell, flow, context)),
        Stage::Leftovers => ("leftovers", leftovers(shell, flow, context)),
        Stage::Done => ("done", done(shell, flow, context)),
    };
    Grid::new()
        .rows([GridLength::Auto, GridLength::STAR])
        .children((
            steps(shell, flow),
            theme::animated(key, content).grid_row(1),
        ))
        .into()
}

/// Where the process is, and what is still to come.
fn steps(shell: &Shell, flow: &Flow) -> StackPanel {
    let lang = shell.lang;
    let labels = [
        (Stage::Review, lang.step_review),
        (Stage::Running, lang.uninstall),
        (Stage::Leftovers, lang.step_leftovers),
        (Stage::Done, lang.step_done),
    ];
    let mut children = Vec::<View>::new();
    for (index, (stage, label)) in labels.into_iter().enumerate() {
        let current = stage == flow.stage;
        let past = stage < flow.stage || flow.stage == Stage::Done;
        if index > 0 {
            children.push(
                Border::new()
                    .width(36.0)
                    .height(2.0)
                    .corner_radius(1.0)
                    .background(shell.palette.fill())
                    .vertical_alignment(VerticalAlignment::Center)
                    .content(
                        Border::new()
                            .background(ThemeBrush::Accent)
                            .corner_radius(1.0)
                            .opacity(if past || current { 1.0 } else { 0.0 })
                            .opacity_transition(theme::NORMAL),
                    )
                    .into(),
            );
        }
        let mark: View = if past {
            theme::glyph(icon::CHECK, 11.0)
                .foreground(ThemeBrush::SolidBackground)
                .into()
        } else {
            TextBlock::new()
                .text((index + 1).to_string())
                .font_size(11.0)
                .horizontal_alignment(HorizontalAlignment::Center)
                .vertical_alignment(VerticalAlignment::Center)
                .into()
        };
        children.push(
            theme::row(8.0)
                .children((
                    Grid::new().width(24.0).height(24.0).children((
                        Border::new()
                            .corner_radius(12.0)
                            .background(shell.palette.fill()),
                        Border::new()
                            .corner_radius(12.0)
                            .border_brush(ThemeBrush::Accent)
                            .border_thickness(2.0)
                            .opacity(if current && !past { 1.0 } else { 0.0 })
                            .opacity_transition(theme::NORMAL),
                        Border::new()
                            .corner_radius(12.0)
                            .background(ThemeBrush::Accent)
                            .opacity(if past { 1.0 } else { 0.0 })
                            .opacity_transition(theme::NORMAL),
                        mark,
                    )),
                    TextBlock::new()
                        .text(label)
                        .font_weight(if current {
                            FontWeight::SEMI_BOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .opacity(if current || past { 1.0 } else { 0.6 })
                        .vertical_alignment(VerticalAlignment::Center),
                ))
                .into(),
        );
    }
    theme::row(12.0)
        .margin(Thickness::new(32.0, 24.0, 32.0, 8.0))
        .children(children)
}

fn heading(title: impl AsRef<str>, text: impl AsRef<str>) -> StackPanel {
    StackPanel::new()
        .spacing(2.0)
        .margin(Thickness::new(32.0, 12.0, 32.0, 14.0))
        .children((theme::title(title), theme::body(text).opacity(0.68)))
}

/// The bottom row of a step: a note on the left and what to do next on the right.
fn footer(note: impl Into<View>, actions: Vec<View>) -> Border {
    Border::new()
        .grid_row(2)
        .padding(Thickness::new(32.0, 12.0, 32.0, 16.0))
        .border_brush(ThemeBrush::CardStroke)
        .border_thickness(Thickness::new(0.0, 1.0, 0.0, 0.0))
        .content(
            Grid::new()
                .columns([GridLength::STAR, GridLength::Auto])
                .column_spacing(16.0)
                .children((
                    Border::new()
                        .vertical_alignment(VerticalAlignment::Center)
                        .content(note),
                    theme::row(8.0)
                        .grid_column(1)
                        .vertical_alignment(VerticalAlignment::Center)
                        .children(actions),
                )),
        )
}

fn app_card(shell: &Shell, app: &Arc<App>, detail: impl AsRef<str>, end: Vec<View>) -> View {
    theme::card()
        .corner_radius(4.0)
        .height(56.0)
        .padding(Thickness::new(16.0, 0.0, 16.0, 0.0))
        .content(
            Grid::new()
                .columns([GridLength::Pixel(44.0), GridLength::STAR, GridLength::Auto])
                .children((
                    Border::new()
                        .width(28.0)
                        .height(28.0)
                        .horizontal_alignment(HorizontalAlignment::Left)
                        .vertical_alignment(VerticalAlignment::Center)
                        .content(app_icon(shell.source_icon(app), 28.0)),
                    StackPanel::new()
                        .grid_column(1)
                        .spacing(1.0)
                        .vertical_alignment(VerticalAlignment::Center)
                        .children((theme::strong(&app.name), theme::caption(detail))),
                    theme::row(10.0)
                        .grid_column(2)
                        .vertical_alignment(VerticalAlignment::Center)
                        .children(end),
                )),
        )
        .into()
}

fn cards(children: Vec<KeyedView>) -> ScrollViewer {
    ScrollViewer::new().grid_row(1).content(
        StackPanel::new()
            .spacing(4.0)
            .margin(Thickness::new(32.0, 0.0, 32.0, 20.0))
            .children_transitions([ThemeTransition::Entrance, ThemeTransition::Reposition])
            .keyed_children(children),
    )
}

fn review(shell: &Shell, flow: &Flow, context: &Context) -> View {
    let lang = shell.lang;
    let palette = shell.palette;
    let size = flow.apps.iter().filter_map(|app| app.size).sum();
    let windows = flow
        .methods
        .iter()
        .filter(|method| **method == Method::Window)
        .count();

    let mut children = Vec::new();
    if shell.should_elevate() {
        let count = flow.needing_admin();
        children.push(keyed(
            "elevate",
            theme::card()
                .margin(Thickness::new(0.0, 0.0, 0.0, 8.0))
                .content(
                    Grid::new()
                        .columns([GridLength::Auto, GridLength::STAR, GridLength::Auto])
                        .column_spacing(16.0)
                        .children((
                            theme::glyph(icon::SHIELD, 22.0)
                                .foreground(ThemeBrush::AccentText)
                                .vertical_alignment(VerticalAlignment::Center),
                            StackPanel::new().grid_column(1).spacing(1.0).children((
                                theme::strong(lang.elevate_title),
                                theme::body(lang.count(lang.elevate_text, count))
                                    .font_size(12.0)
                                    .opacity(0.68),
                            )),
                            Button::new()
                                .grid_column(2)
                                .automation_id("elevate")
                                .vertical_alignment(VerticalAlignment::Center)
                                .on_click(context.callback(|()| Message::Elevate))
                                .content(lang.restart_as_admin),
                        )),
                ),
        ));
    }
    children.extend(flow.apps.iter().zip(&flow.methods).map(|(app, method)| {
        let (text, color) = match method {
            Method::Silent => (lang.method_silent, palette.success()),
            Method::Window => (lang.method_window, palette.caution()),
            Method::Hidden => (lang.method_hidden, palette.success()),
            Method::Direct => (lang.method_recycle, palette.neutral()),
            Method::LeftoversOnly => (lang.method_leftovers, palette.neutral()),
        };
        keyed(
            app.id.as_str(),
            app_card(
                shell,
                app,
                app.size
                    .map(|size| lang.size(size))
                    .unwrap_or_else(|| app.publisher.clone()),
                vec![theme::badge(text, color, palette).into()],
            ),
        )
    }));

    let title = match flow.apps.as_slice() {
        [app] => fill(lang.uninstall_named, [&app.name]),
        apps => lang.count(lang.uninstall_apps, apps.len()),
    };
    let text = match windows {
        0 => lang.no_window.to_string(),
        count => lang.count(lang.open_wizard, count),
    };
    let options =
        theme::row(20.0).children((
            CheckBox::new()
                .is_checked(flow.quiet)
                .on_is_checked_changed(
                    context.callback(|on: Option<bool>| Message::FlowQuiet(on == Some(true))),
                )
                .content(lang.silent_mode),
            CheckBox::new()
                .is_checked(shell.settings.restore_point && shell.elevated)
                .is_enabled(shell.elevated)
                .on_is_checked_changed(context.callback(|on: Option<bool>| {
                    Message::Set(Toggle::RestorePoint, on == Some(true))
                }))
                .content(lang.restore_point),
        ));
    Grid::new()
        .rows([GridLength::Auto, GridLength::STAR, GridLength::Auto])
        .children((
            heading(
                title,
                if size > 0 {
                    format!("{} · {text}", lang.size(size))
                } else {
                    text
                },
            ),
            cards(children),
            footer(
                options,
                vec![
                    Button::new()
                        .on_click(context.callback(|()| Message::Finish))
                        .content(lang.cancel)
                        .into(),
                    Button::new()
                        .style(ButtonStyle::Accent)
                        .automation_id("start")
                        .on_click(context.callback(|()| Message::Start))
                        .content(theme::icon_label(icon::DELETE, lang.uninstall))
                        .into(),
                ],
            ),
        ))
        .into()
}

fn outcome_text(outcome: &Outcome, lang: Lang) -> String {
    match outcome {
        Outcome::Removed => lang.outcome_removed.into(),
        Outcome::Recycled => lang.outcome_recycled.into(),
        Outcome::RestartNeeded => lang.outcome_restart.into(),
        Outcome::NoUninstaller => lang.outcome_no_uninstaller.into(),
        Outcome::StillInstalled => lang.outcome_still_installed.into(),
        Outcome::Stuck => lang.outcome_stuck.into(),
        Outcome::NeedsAdmin => lang.needs_admin.into(),
        Outcome::Cancelled => lang.outcome_cancelled.into(),
        Outcome::Skipped => lang.outcome_skipped.into(),
        Outcome::Failed(error) => fill(lang.outcome_failed, [error]),
        Outcome::FailedWithCode(code) => fill(lang.outcome_failed_code, [code]),
        Outcome::Protected => fill(lang.outcome_failed, [lang.protected]),
    }
}

fn running(shell: &Shell, flow: &Flow, context: &Context) -> View {
    let lang = shell.lang;
    let palette = shell.palette;
    let total = flow.apps.len();
    let finished = flow.finished();
    let children = flow
        .apps
        .iter()
        .zip(&flow.states)
        .enumerate()
        .map(|(index, (app, state))| {
            let (detail, end): (String, Vec<View>) = match state {
                ItemState::Waiting => (
                    lang.waiting.into(),
                    vec![theme::glyph(icon::CLOCK, 16.0).opacity(0.5).into()],
                ),
                ItemState::Running => (
                    if flow.methods[index] == Method::Window {
                        lang.follow_wizard
                    } else {
                        lang.uninstalling
                    }
                    .into(),
                    vec![
                        Button::new()
                            .style(ButtonStyle::Subtle)
                            .on_click(context.callback(move |()| Message::Skip(index)))
                            .content(theme::icon_label(icon::SKIP, lang.skip))
                            .into(),
                        ProgressRing::new()
                            .width(20.0)
                            .height(20.0)
                            .is_active(true)
                            .into(),
                    ],
                ),
                ItemState::Finished(outcome) => {
                    let (code, color) = match outcome {
                        outcome if outcome.is_gone() => (icon::CHECK, palette.success()),
                        Outcome::Failed(_) | Outcome::FailedWithCode(_) => {
                            (icon::ERROR, palette.critical())
                        }
                        _ => (icon::WARNING, palette.caution()),
                    };
                    (
                        outcome_text(outcome, lang),
                        vec![theme::glyph(code, 18.0).foreground(color).into()],
                    )
                }
            };
            keyed(app.id.as_str(), app_card(shell, app, detail, end))
        })
        .collect();
    let (title, text) = if flow.preparing {
        (lang.preparing, lang.creating_restore_point.to_string())
    } else if flow.searching {
        (
            lang.looking_for_leftovers,
            lang.checking_leftovers.to_string(),
        )
    } else {
        (lang.uninstalling, fill(lang.progress, [finished, total]))
    };
    let stopping = flow.control.cancel.is_cancelled();
    Grid::new()
        .rows([GridLength::Auto, GridLength::STAR, GridLength::Auto])
        .children((
            StackPanel::new().children((
                heading(title, text),
                ProgressBar::new()
                    .margin(Thickness::new(32.0, 0.0, 32.0, 18.0))
                    .maximum(total.max(1) as f64)
                    .value(finished as f64)
                    .is_indeterminate(flow.preparing || flow.searching),
            )),
            cards(children),
            footer(
                theme::caption(lang.keep_using),
                vec![
                    Button::new()
                        .is_enabled(!stopping && !flow.searching)
                        .on_click(context.callback(|()| Message::Stop))
                        .content(if stopping { lang.stopping } else { lang.stop })
                        .into(),
                ],
            ),
        ))
        .into()
}

fn leftovers(shell: &Shell, flow: &Flow, context: &Context) -> View {
    let lang = shell.lang;
    let ignore = Button::new()
        .is_enabled(flow.cleanup.cleaning.is_none())
        .on_click(context.callback(|()| Message::Ignore))
        .content(lang.keep_them);
    Grid::new()
        .rows([GridLength::Auto, GridLength::STAR])
        .children((
            heading(lang.leftovers_title, lang.leftovers_text),
            Border::new().grid_row(1).content(super::cleanup::list(
                shell,
                &flow.cleanup,
                context,
                Some(ignore.into()),
            )),
        ))
        .into()
}

fn done(shell: &Shell, flow: &Flow, context: &Context) -> View {
    let lang = shell.lang;
    let palette = shell.palette;
    let removed = flow.removed().count();
    let remaining = flow.remaining().collect::<Vec<_>>();
    let shown = flow.celebrated;
    let recycle = shell.settings.recycle;
    let (code, color, title) = if removed > 0 {
        (icon::CHECK, palette.success(), lang.all_done)
    } else {
        (icon::INFO, palette.neutral(), lang.nothing_removed)
    };

    let fact = |value: String, label: &str| -> View {
        theme::card()
            .min_width(150.0)
            .content(StackPanel::new().children((
                theme::subtitle(value).horizontal_alignment(HorizontalAlignment::Center),
                theme::caption(label).horizontal_alignment(HorizontalAlignment::Center),
            )))
            .into()
    };
    let mut children = vec![
        keyed(
            "mark",
            Border::new()
                .width(72.0)
                .height(72.0)
                .corner_radius(36.0)
                .margin(Thickness::new(0.0, 20.0, 0.0, 4.0))
                .horizontal_alignment(HorizontalAlignment::Center)
                .background(palette.tint(color))
                .opacity(if shown { 1.0 } else { 0.0 })
                .opacity_transition(theme::NORMAL)
                .translation(0.0, if shown { 0.0 } else { 24.0 })
                .translation_transition(theme::NORMAL)
                .content(theme::glyph(code, 32.0).foreground(color)),
        ),
        keyed(
            "title",
            theme::title(title).horizontal_alignment(HorizontalAlignment::Center),
        ),
        keyed(
            "facts",
            theme::row(8.0)
                .horizontal_alignment(HorizontalAlignment::Center)
                .margin(Thickness::new(0.0, 8.0, 0.0, 12.0))
                .children(vec![
                    fact(removed.to_string(), &lang.count(lang.apps_removed, removed)),
                    fact(flow.report.removed.to_string(), lang.leftovers_cleaned),
                    fact(lang.size(flow.freed(recycle)), lang.freed),
                ]),
        ),
    ];
    if flow.needs_restart() {
        children.push(keyed(
            "restart",
            theme::card().content(
                Grid::new()
                    .columns([GridLength::Auto, GridLength::STAR, GridLength::Auto])
                    .column_spacing(16.0)
                    .children((
                        theme::glyph(icon::RESTART, 20.0)
                            .vertical_alignment(VerticalAlignment::Center),
                        theme::body(lang.restart_text)
                            .grid_column(1)
                            .vertical_alignment(VerticalAlignment::Center),
                        Button::new()
                            .grid_column(2)
                            .on_click(context.callback(|()| Message::RestartWindows))
                            .content(lang.restart_now),
                    )),
            ),
        ));
    }
    children.extend(remaining.iter().map(|(app, outcome)| {
        keyed(
            app.id.as_str(),
            app_card(
                shell,
                app,
                outcome_text(outcome, lang),
                vec![
                    theme::glyph(icon::WARNING, 16.0)
                        .foreground(palette.caution())
                        .into(),
                ],
            ),
        )
    }));
    children.extend(flow.report.failed.iter().map(|(target, error)| {
        keyed(
            target.display(),
            theme::card().corner_radius(4.0).content(
                StackPanel::new()
                    .spacing(1.0)
                    .children((theme::strong(target.display()), theme::caption(error))),
            ),
        )
    }));

    let mut actions = Vec::<View>::new();
    if !remaining.is_empty() {
        actions.push(
            Button::new()
                .on_click(context.callback(|()| Message::Retry))
                .content(lang.retry)
                .into(),
        );
    }
    actions.push(
        Button::new()
            .style(ButtonStyle::Accent)
            .automation_id("finish")
            .on_click(context.callback(|()| Message::Finish))
            .content(lang.back_to_apps)
            .into(),
    );
    let mut notes = Vec::<View>::new();
    let recycled = flow.recycled(recycle);
    if recycled > 0 {
        notes.push(theme::caption(fill(lang.in_recycle_bin, [lang.size(recycled)])).into());
    }
    if flow.report.backup.is_some() {
        notes.push(
            theme::caption(fill(
                lang.backup_kept,
                [format!("{} › {}", lang.settings, lang.backups)],
            ))
            .into(),
        );
    }
    Grid::new()
        .rows([GridLength::Auto, GridLength::STAR, GridLength::Auto])
        .children((
            cards(children),
            footer(StackPanel::new().spacing(2.0).children(notes), actions),
        ))
        .into()
}
