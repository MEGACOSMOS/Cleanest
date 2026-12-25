use super::{Context, header, placeholders};
use crate::lang::fill;
use crate::shell::{Message, Shell};
use crate::theme::{self, icon};
use crate::widgets::startup_row::{Input, StartupRow};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use windows_reactor::*;

pub fn page(shell: &Shell, context: &Context) -> View {
    let lang = shell.lang;
    let search = shell.search.to_lowercase();
    let entries = shell
        .startup
        .iter()
        .flatten()
        .filter(|entry| {
            format!("{} {} {}", entry.name, entry.publisher, entry.command)
                .to_lowercase()
                .contains(&search)
        })
        .cloned()
        .collect::<Vec<_>>();
    let enabled = entries.iter().filter(|entry| entry.enabled).count();
    let summary = if shell.startup.is_none() {
        lang.reading_startup.to_string()
    } else {
        fill(lang.startup_summary, [enabled, entries.len()])
    };
    let refresh = theme::icon_button(
        icon::REFRESH,
        lang.refresh,
        context.callback(|()| Message::Refresh),
    );

    let content = if shell.startup.is_none() {
        theme::animated("loading", placeholders(shell, 7))
    } else if entries.is_empty() {
        theme::animated(
            "empty",
            theme::empty(icon::POWER, lang.nothing_found, lang.no_startup_match),
        )
    } else {
        let keys = entries
            .iter()
            .map(|entry| entry.id.clone())
            .collect::<Vec<_>>();
        let mut hasher = DefaultHasher::new();
        keys.hash(&mut hasher);
        let revision = hasher.finish();
        let inputs = entries
            .iter()
            .map(|entry| Input {
                entry: Arc::clone(entry),
                lang,
                palette: shell.palette,
                on_toggle: context.callback(Message::StartupToggle),
            })
            .collect::<Vec<_>>();
        let source = VirtualSource::new(
            revision,
            inputs.len(),
            move |index| keys[index].clone(),
            move |index| View::component::<StartupRow>(inputs[index].clone()),
        );
        theme::animated("list", theme::virtual_list(source, 24.0))
    };
    Grid::new()
        .rows([GridLength::Auto, GridLength::STAR])
        .children((
            header(lang.startup, summary, vec![refresh]),
            content.grid_row(1),
        ))
        .into()
}
