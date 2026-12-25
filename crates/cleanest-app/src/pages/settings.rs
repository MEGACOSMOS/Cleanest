use super::{Context, header};
use crate::lang::Lang;
use crate::shell::{Message, Page, Shell, Toggle};
use crate::theme::{self, icon};
use cleanest_core::settings::Theme;
use windows_reactor::*;

pub fn page(shell: &Shell, context: &Context) -> View {
    let lang = shell.lang;
    let settings = &shell.settings;
    let theme_index = match settings.theme {
        Theme::System => 0,
        Theme::Light => 1,
        Theme::Dark => 2,
    };
    // The first one is that of Windows.
    let languages = Vec::from_iter(
        std::iter::once(lang.use_windows_setting).chain(Lang::ALL.iter().map(|lang| lang.name)),
    );
    let language_index = Lang::from_setting(&settings.language)
        .and_then(|chosen| Lang::ALL.iter().position(|lang| *lang == chosen))
        .map_or(0, |index| index + 1);

    let sections: Vec<View> = vec![
        section(lang.appearance),
        setting(
            lang.theme,
            lang.theme_text,
            ComboBox::new()
                .min_width(170.0)
                .automation_name(lang.theme)
                .items_source([lang.use_windows_setting, lang.light, lang.dark])
                .selected_index(theme_index)
                .on_selection_changed(context.callback(Message::SetTheme)),
        ),
        setting(
            lang.language,
            lang.language_text,
            ComboBox::new()
                .min_width(170.0)
                .automation_name(lang.language)
                .items_source(languages)
                .selected_index(language_index)
                .on_selection_changed(context.callback(Message::SetLanguage)),
        ),
        section(lang.section_uninstalling),
        option(
            lang.elevate_setting,
            lang.elevate_setting_text,
            Toggle::Elevate,
            settings.elevate,
            context,
        ),
        option(
            lang.quiet_setting,
            lang.quiet_setting_text,
            Toggle::Quiet,
            settings.quiet,
            context,
        ),
        setting(
            lang.parallel_setting,
            lang.parallel_setting_text,
            ComboBox::new()
                .min_width(90.0)
                .automation_name(lang.parallel_setting)
                .items_source(["1", "2", "3", "4"])
                .selected_index(settings.parallel.clamp(1, 4) - 1)
                .on_selection_changed(context.callback(Message::SetParallel)),
        ),
        option(
            lang.restore_setting,
            lang.restore_setting_text,
            Toggle::RestorePoint,
            settings.restore_point,
            context,
        ),
        option(
            lang.leftovers_setting,
            lang.leftovers_setting_text,
            Toggle::FindLeftovers,
            settings.find_leftovers,
            context,
        ),
        option(
            lang.recycle_setting,
            lang.recycle_setting_text,
            Toggle::Recycle,
            settings.recycle,
            context,
        ),
        setting(
            lang.backups,
            lang.backups_text,
            Button::new()
                .on_click(context.callback(|()| Message::OpenBackups))
                .content(theme::icon_label(icon::FOLDER, lang.open_folder)),
        ),
        section(lang.app_list),
        option(
            "Microsoft Store",
            lang.store_text,
            Toggle::ShowStore,
            settings.show_store,
            context,
        ),
        option(
            lang.unregistered_apps,
            lang.unregistered_apps_text,
            Toggle::ShowPortable,
            settings.show_portable,
            context,
        ),
        option(
            lang.system_components,
            lang.system_components_text,
            Toggle::ShowSystem,
            settings.show_system,
            context,
        ),
        option(
            lang.updates,
            lang.updates_text,
            Toggle::ShowUpdates,
            settings.show_updates,
            context,
        ),
        section(lang.about),
        setting(
            &format!("Cleanest {}", env!("CARGO_PKG_VERSION")),
            lang.about_text,
            theme::row(8.0).children((
                Button::new()
                    .automation_id("licenses")
                    .on_click(context.callback(|()| Message::Open(Page::Licenses)))
                    .content(lang.licenses),
                Button::new()
                    .on_click(
                        context.callback(|()| Message::OpenLink(env!("CARGO_PKG_REPOSITORY"))),
                    )
                    .content(lang.source_code),
            )),
        ),
    ];

    Grid::new()
        .rows([GridLength::Auto, GridLength::STAR])
        .children((
            header(lang.settings, "", Vec::new()),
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
