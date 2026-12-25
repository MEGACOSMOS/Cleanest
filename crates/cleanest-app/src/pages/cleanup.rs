use super::{Context, header, placeholders};
use crate::flow::Cleanup;
use crate::shell::{Choice, Message, Shell};
use crate::theme::{self, icon};
use crate::widgets::leftover_row::{Input, LeftoverRow};
use std::sync::Arc;
use windows_reactor::*;

pub fn page(shell: &Shell, context: &Context) -> View {
    let lang = shell.lang;
    let loading = shell.orphans_loading || !shell.orphans_loaded;
    let summary = if loading {
        lang.looking_for_leftovers.to_string()
    } else {
        lang.cleanup_text.to_string()
    };
    let refresh = theme::icon_button(
        icon::REFRESH,
        lang.search_again,
        context.callback(|()| Message::FindOrphans),
    );
    let content = if loading {
        theme::animated("loading", placeholders(shell, 6))
    } else if shell.cleanup.items.is_empty() {
        theme::animated(
            "empty",
            theme::empty(icon::CHECK, lang.all_clean, lang.all_clean_text),
        )
    } else {
        theme::animated("list", list(shell, &shell.cleanup, context, None))
    };
    Grid::new()
        .rows([GridLength::Auto, GridLength::STAR])
        .children((
            header(lang.cleanup, summary, vec![refresh]),
            content.grid_row(1),
        ))
        .into()
}

/// Items to clean with their choices, used here and after an uninstallation.
pub fn list(shell: &Shell, cleanup: &Cleanup, context: &Context, extra: Option<View>) -> View {
    let lang = shell.lang;
    let keys = cleanup
        .items
        .iter()
        .map(|item| item.target.display())
        .collect::<Vec<_>>();
    let inputs = cleanup
        .items
        .iter()
        .enumerate()
        .map(|(index, item)| Input {
            index,
            item: Arc::clone(item),
            checked: cleanup.checked.contains(&index),
            lang,
            palette: shell.palette,
            on_action: context.callback(Message::Leftover),
        })
        .collect::<Vec<_>>();
    let source = VirtualSource::new(
        cleanup.revision,
        inputs.len(),
        move |index| keys[index].clone(),
        move |index| View::component::<LeftoverRow>(inputs[index].clone()),
    );

    let choose = |choice: Choice, label: &str| {
        Button::new()
            .style(ButtonStyle::Subtle)
            .is_enabled(cleanup.cleaning.is_none())
            .on_click(context.callback(move |()| Message::Choose(choice)))
            .content(label)
    };
    let count = cleanup.checked.len();
    let mut actions = Vec::from_iter(extra);
    actions.push(
        Button::new()
            .style(ButtonStyle::Accent)
            .automation_id("clean")
            .is_enabled(count > 0 && cleanup.cleaning.is_none())
            .on_click(context.callback(|()| Message::Clean))
            .content(theme::icon_label(
                icon::BROOM,
                lang.count(lang.clean_items, count),
            ))
            .into(),
    );
    let hint = if shell.settings.recycle {
        lang.files_recycled
    } else {
        lang.files_deleted
    };
    let progress = cleanup.cleaning.unwrap_or(0) as f64;
    Grid::new()
        .rows([GridLength::Auto, GridLength::STAR, GridLength::Auto])
        .children((
            theme::row(4.0)
                .margin(Thickness::new(32.0, 0.0, 32.0, 8.0))
                .children((
                    theme::caption(lang.select)
                        .margin(Thickness::new(0.0, 0.0, 6.0, 0.0))
                        .vertical_alignment(VerticalAlignment::Center),
                    choose(Choice::Safe, lang.choice_safe),
                    choose(Choice::All, lang.choice_all),
                    choose(Choice::None, lang.choice_none),
                )),
            theme::virtual_list(source, 16.0).grid_row(1),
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
                            StackPanel::new()
                                .spacing(4.0)
                                .vertical_alignment(VerticalAlignment::Center)
                                .children((
                                    theme::strong(format!(
                                        "{} · {}",
                                        lang.count(lang.items_selected, count),
                                        lang.size(cleanup.chosen_size())
                                    )),
                                    theme::caption(hint),
                                    ProgressBar::new()
                                        .maximum(count.max(1) as f64)
                                        .value(progress)
                                        .opacity(if cleanup.cleaning.is_some() {
                                            1.0
                                        } else {
                                            0.0
                                        }),
                                )),
                            theme::row(8.0)
                                .grid_column(1)
                                .vertical_alignment(VerticalAlignment::Center)
                                .children(actions),
                        )),
                ),
        ))
        .into()
}
