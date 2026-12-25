use super::{Context, header, placeholders};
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
        lang.t("A ler programas de arranque…", "Reading startup programs…").to_string()
    } else {
        format!(
            "{} {} {} {}",
            enabled,
            lang.t("de", "of"),
            entries.len(),
            lang.t("arrancam com o Windows", "start with Windows")
        )
    };
    let refresh = theme::icon_button(
        icon::REFRESH,
        lang.t("Atualizar", "Refresh"),
        context.callback(|()| Message::Refresh),
    );

    let content = if shell.startup.is_none() {
        theme::animated("loading", placeholders(shell, 7))
    } else if entries.is_empty() {
        theme::animated(
            "empty",
            theme::empty(
                icon::POWER,
                lang.t("Nada encontrado", "Nothing found"),
                lang.t(
                    "Nenhum programa de arranque corresponde à pesquisa.",
                    "No startup program matches the search.",
                ),
            ),
        )
    } else {
        let keys = entries.iter().map(|entry| entry.id.clone()).collect::<Vec<_>>();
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
            header(lang.t("Arranque", "Startup"), summary, vec![refresh]),
            content.grid_row(1),
        ))
        .into()
}
