use super::{Context, header};
use crate::shell::{Message, Shell, Toggle};
use crate::theme::{self, icon};
use cleanest_core::settings::{Language, Theme};
use windows_reactor::*;

pub fn page(shell: &Shell, context: &Context) -> View {
    let lang = shell.lang;
    let settings = &shell.settings;
    let theme_index = match settings.theme {
        Theme::System => 0,
        Theme::Light => 1,
        Theme::Dark => 2,
    };
    let language_index = match settings.language {
        Language::System => 0,
        Language::Portuguese => 1,
        Language::English => 2,
    };

    let sections: Vec<View> = vec![
        section(lang.t("Aspeto", "Appearance")),
        setting(
            lang.t("Tema", "Theme"),
            lang.t("Claro, escuro ou igual ao Windows.", "Light, dark or the same as Windows."),
            ComboBox::new()
                .min_width(170.0)
                .automation_name(lang.t("Tema", "Theme"))
                .items_source([
                    lang.t("Usar o do Windows", "Use Windows setting"),
                    lang.t("Claro", "Light"),
                    lang.t("Escuro", "Dark"),
                ])
                .selected_index(theme_index)
                .on_selection_changed(context.callback(Message::SetTheme)),
        ),
        setting(
            lang.t("Idioma", "Language"),
            lang.t("Idioma dos textos da aplicação.", "Language of the app's text."),
            ComboBox::new()
                .min_width(170.0)
                .automation_name(lang.t("Idioma", "Language"))
                .items_source([
                    lang.t("Usar o do Windows", "Use Windows setting"),
                    "Português",
                    "English",
                ])
                .selected_index(language_index)
                .on_selection_changed(context.callback(Message::SetLanguage)),
        ),
        section(lang.t("Desinstalação", "Uninstalling")),
        option(
            lang.t("Abrir sempre como administrador", "Always open as administrator"),
            lang.t(
                "O Windows pergunta uma vez ao abrir, e não por cada aplicação que removes.",
                "Windows asks once when opening, not for each app you remove.",
            ),
            Toggle::Elevate,
            settings.elevate,
            context,
        ),
        option(
            lang.t("Preferir modo silencioso", "Prefer silent mode"),
            lang.t(
                "Remove sem abrir assistentes sempre que o desinstalador o permita.",
                "Removes without opening wizards whenever the uninstaller allows it.",
            ),
            Toggle::Quiet,
            settings.quiet,
            context,
        ),
        setting(
            lang.t("Desinstalações em simultâneo", "Simultaneous uninstalls"),
            lang.t(
                "Só as silenciosas correm em paralelo.",
                "Only silent ones run in parallel.",
            ),
            ComboBox::new()
                .min_width(90.0)
                .automation_name(lang.t("Desinstalações em simultâneo", "Simultaneous uninstalls"))
                .items_source(["1", "2", "3", "4"])
                .selected_index(settings.parallel.clamp(1, 4) - 1)
                .on_selection_changed(context.callback(Message::SetParallel)),
        ),
        option(
            lang.t("Criar ponto de restauro", "Create a restore point"),
            lang.t(
                "Antes de cada desinstalação. Precisa de permissões de administrador.",
                "Before each uninstallation. Needs administrator rights.",
            ),
            Toggle::RestorePoint,
            settings.restore_point,
            context,
        ),
        option(
            lang.t("Procurar restos no fim", "Look for leftovers afterwards"),
            lang.t(
                "Pastas, atalhos e registo que ficaram para trás.",
                "Folders, shortcuts and registry keys left behind.",
            ),
            Toggle::FindLeftovers,
            settings.find_leftovers,
            context,
        ),
        option(
            lang.t("Enviar restos para a Reciclagem", "Send leftovers to the Recycle Bin"),
            lang.t(
                "Desliga para apagar os ficheiros de vez.",
                "Turn off to delete files for good.",
            ),
            Toggle::Recycle,
            settings.recycle,
            context,
        ),
        setting(
            lang.t("Cópias do registo", "Registry backups"),
            lang.t(
                "Tudo o que é removido do registo fica guardado aqui.",
                "Everything removed from the registry is kept here.",
            ),
            Button::new()
                .on_click(context.callback(|()| Message::OpenBackups))
                .content(theme::icon_label(icon::FOLDER, lang.t("Abrir pasta", "Open folder"))),
        ),
        section(lang.t("Lista de aplicações", "App list")),
        option(
            "Microsoft Store",
            lang.t("Aplicações instaladas pela loja.", "Apps installed from the store."),
            Toggle::ShowStore,
            settings.show_store,
            context,
        ),
        option(
            lang.t("Aplicações não registadas", "Unregistered apps"),
            lang.t(
                "Programas nas pastas habituais que o Windows não conhece.",
                "Programs in the usual folders that Windows does not know about.",
            ),
            Toggle::ShowPortable,
            settings.show_portable,
            context,
        ),
        option(
            lang.t("Componentes do sistema", "System components"),
            lang.t(
                "Normalmente escondidos. Remove-os só se souberes o que são.",
                "Normally hidden. Remove them only if you know what they are.",
            ),
            Toggle::ShowSystem,
            settings.show_system,
            context,
        ),
        option(
            lang.t("Atualizações", "Updates"),
            lang.t("Correções de outros programas.", "Patches for other programs."),
            Toggle::ShowUpdates,
            settings.show_updates,
            context,
        ),
        section(lang.t("Acerca", "About")),
        theme::card()
            .content(StackPanel::new().spacing(4.0).children((
                theme::strong(format!("Cleanest {}", env!("CARGO_PKG_VERSION"))),
                theme::body(lang.t(
                    "Escrito em Rust com WinUI 3. Inspirado no Bulk Crap Uninstaller, de Marcin Szeniak.",
                    "Written in Rust with WinUI 3. Inspired by Bulk Crap Uninstaller, by Marcin Szeniak.",
                ))
                .opacity(0.68),
            )))
            .into(),
    ];

    Grid::new()
        .rows([GridLength::Auto, GridLength::STAR])
        .children((
            header(lang.t("Definições", "Settings"), "", Vec::new()),
            ScrollViewer::new().grid_row(1).content(
                StackPanel::new()
                    .spacing(4.0)
                    .max_width(1000.0)
                    .margin(Thickness::new(32.0, 0.0, 32.0, 32.0))
                    .children(sections),
            ),
        ))
        .into()
}

fn section(text: &str) -> View {
    theme::strong(text)
        .margin(Thickness::new(0.0, 16.0, 0.0, 4.0))
        .into()
}

/// A setting that is either on or off.
fn option(name: &str, description: &str, toggle: Toggle, on: bool, context: &Context) -> View {
    setting(
        name,
        description,
        ToggleSwitch::new()
            .min_width(0.0)
            // Its template keeps a gap for the label it does not have here.
            .margin(Thickness::new(0.0, 0.0, -12.0, 0.0))
            .automation_name(name)
            .on_content("")
            .off_content("")
            .is_on(on)
            .on_toggled(context.callback(move |on: bool| Message::Set(toggle, on))),
    )
}

fn setting(name: &str, description: &str, control: impl Into<View>) -> View {
    theme::card()
        .min_height(68.0)
        .content(
            Grid::new()
                .columns([GridLength::STAR, GridLength::Auto])
                .column_spacing(24.0)
                .children((
                    StackPanel::new()
                        .spacing(1.0)
                        .vertical_alignment(VerticalAlignment::Center)
                        .children((
                            theme::body(name),
                            theme::body(description).font_size(12.0).opacity(0.68),
                        )),
                    Border::new()
                        .grid_column(1)
                        .vertical_alignment(VerticalAlignment::Center)
                        .content(control),
                )),
        )
        .into()
}
