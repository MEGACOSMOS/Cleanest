use super::{Context, floating, header, placeholders};
use crate::lang::Lang;
use crate::shell::{Category, Message, Shell, Sort};
use crate::theme::{self, icon};
use crate::widgets::app_row::{self, Action, AppRow};
use cleanest_core::App;
use std::rc::Rc;
use std::sync::Arc;
use windows_reactor::*;

const PANEL: f64 = 348.0;

pub fn page(shell: &Shell, context: &Context) -> View {
    // The panel gets its own column only when there is room for it.
    let docked = shell.width >= 980.0;
    let panel_column = if docked && shell.details_open {
        PANEL
    } else {
        0.0
    };
    Grid::new()
        .columns([GridLength::STAR, GridLength::Pixel(panel_column)])
        .children((
            Grid::new()
                .rows([GridLength::Auto, GridLength::Auto, GridLength::STAR])
                .children((
                    heading(shell, context),
                    filters(shell, context).grid_row(1),
                    Grid::new().grid_row(2).children((
                        theme::animated(
                            if shell.is_loading() && shell.apps.is_empty() {
                                "loading"
                            } else {
                                shell.category.label(Lang::English)
                            },
                            list(shell, context),
                        ),
                        selection_bar(shell, context),
                    )),
                )),
            details(shell, context).grid_column_span(2),
        ))
        .into()
}

fn heading(shell: &Shell, context: &Context) -> Grid {
    let lang = shell.lang;
    let summary = if shell.scanning && shell.apps.is_empty() {
        lang.looking_for_apps.to_string()
    } else {
        let size = shell.visible.iter().filter_map(|app| app.size).sum();
        format!(
            "{} · {}",
            lang.count(lang.apps_count, shell.visible.len()),
            lang.size(size)
        )
    };
    let export = Button::new()
        .style(ButtonStyle::Subtle)
        .width(36.0)
        .height(32.0)
        .padding(0.0)
        .automation_name(lang.export)
        .content(theme::glyph(icon::SAVE, 15.0))
        .menu(Menu::new(
            [
                MenuItem::item("csv", lang.export_csv),
                MenuItem::item("json", lang.export_json),
            ],
            context.callback(|key: Key| Message::Export(key.as_str() == Some("json"))),
        ))
        .tooltip(lang.export_list);
    let refresh: View = if shell.scanning {
        ProgressRing::new()
            .width(18.0)
            .height(18.0)
            .margin(Thickness::xy(9.0, 0.0))
            .is_active(true)
            .into()
    } else {
        theme::icon_button(
            icon::REFRESH,
            lang.refresh,
            context.callback(|()| Message::Refresh),
        )
    };
    let sort = ComboBox::new()
        .min_width(170.0)
        .margin(Thickness::new(0.0, 0.0, 6.0, 0.0))
        .vertical_alignment(VerticalAlignment::Center)
        .automation_name(lang.sort_by)
        .items_source(Sort::ALL.map(|sort| sort.label(lang)))
        .selected_index(Sort::ALL.iter().position(|&sort| sort == shell.sort))
        .on_selection_changed(context.callback(Message::Sort));
    header(lang.apps_title, summary, vec![sort.into(), refresh, export])
}

fn filters(shell: &Shell, context: &Context) -> ScrollViewer {
    let lang = shell.lang;
    let categories = Category::ALL
        .into_iter()
        .filter(|&category| {
            category == Category::All
                || shell
                    .apps
                    .iter()
                    .any(|app| shell.is_listed(app) && category.accepts(app))
        })
        .map(|category| {
            keyed(
                category.label(Lang::English),
                SelectorBarItem::new()
                    .text(category.label(lang))
                    .is_selected(category == shell.category),
            )
        });
    let bar = SelectorBar::new()
        .automation_id("categories")
        .keyed_items(categories)
        .on_selected_text_changed(context.callback(|text: Option<Rc<str>>| {
            Message::Category(text.map(|text| text.to_string()))
        }));
    // In some languages they do not all fit next to the details.
    ScrollViewer::new()
        .horizontal_scroll_bar_visibility(ScrollBarVisibility::Hidden)
        .vertical_scroll_bar_visibility(ScrollBarVisibility::Disabled)
        .margin(Thickness::new(20.0, 0.0, 32.0, 10.0))
        .content(bar)
}

fn list(shell: &Shell, context: &Context) -> View {
    let lang = shell.lang;
    if shell.apps.is_empty() && shell.scanning {
        return placeholders(shell, 9);
    }
    if shell.visible.is_empty() {
        return theme::empty(icon::SEARCH, lang.nothing_found, lang.nothing_found_hint).into();
    }
    let largest = shell
        .visible
        .iter()
        .filter_map(|app| app.size)
        .max()
        .unwrap_or(1)
        .max(1) as f64;
    let keys = Rc::clone(&shell.visible);
    let inputs = shell
        .visible
        .iter()
        .map(|app| app_row::Input {
            app: Arc::clone(app),
            icon: shell.source_icon(app).cloned(),
            selected: shell.selected.contains(&app.id),
            active: shell.details_open
                && shell.details.as_ref().is_some_and(|open| open.id == app.id),
            // Square root, or one huge game would flatten every other bar.
            share: (app.size.unwrap_or(0) as f64 / largest).sqrt(),
            compact: shell.width < 900.0 || (shell.details_open && shell.width < 1300.0),
            lang,
            palette: shell.palette,
            on_action: context.callback(Message::App),
        })
        .collect::<Vec<_>>();
    let source = VirtualSource::new(
        shell.revision,
        inputs.len(),
        move |index| keys[index].id.clone(),
        move |index| View::component::<AppRow>(inputs[index].clone()),
    );
    let bottom = if shell.selected.is_empty() {
        24.0
    } else {
        88.0
    };
    theme::virtual_list(source, bottom).into()
}

/// Appears once something is selected, and is the only way to start removing it.
fn selection_bar(shell: &Shell, context: &Context) -> Border {
    let lang = shell.lang;
    let count = shell.selected_apps().count();
    let size = shell.selected_apps().filter_map(|app| app.size).sum();
    let text = lang.count(lang.selected_count, count);
    floating(shell, count > 0)
        .margin(Thickness::new(24.0, 0.0, 24.0, 20.0))
        .content(
            Grid::new()
                .column_spacing(8.0)
                // The size gives way first, and the button that uninstalls never does.
                .columns([
                    GridLength::Auto,
                    GridLength::STAR,
                    GridLength::Auto,
                    GridLength::Auto,
                    GridLength::Auto,
                ])
                .children((
                    theme::strong(text).vertical_alignment(VerticalAlignment::Center),
                    theme::caption(lang.size(size))
                        .grid_column(1)
                        .margin(Thickness::new(0.0, 0.0, 16.0, 0.0))
                        .vertical_alignment(VerticalAlignment::Center),
                    Button::new()
                        .grid_column(2)
                        .style(ButtonStyle::Subtle)
                        .on_click(context.callback(|()| Message::SelectVisible))
                        .content(lang.select_all),
                    Button::new()
                        .grid_column(3)
                        .style(ButtonStyle::Subtle)
                        .on_click(context.callback(|()| Message::ClearSelection))
                        .content(lang.clear),
                    Button::new()
                        .grid_column(4)
                        .style(ButtonStyle::Accent)
                        .automation_id("review")
                        .on_click(context.callback(|()| Message::Review))
                        .content(theme::icon_label(icon::DELETE, lang.uninstall)),
                )),
        )
}

/// Everything known about one application, in a panel that slides in next to the list.
fn details(shell: &Shell, context: &Context) -> Border {
    let content = match &shell.details {
        Some(app) => describe(shell, app, context),
        None => View::from(""),
    };
    let open = shell.details_open;
    Border::new()
        .width(PANEL)
        .horizontal_alignment(HorizontalAlignment::Right)
        .background(shell.palette.panel())
        .border_brush(ThemeBrush::CardStroke)
        .border_thickness(Thickness::new(1.0, 0.0, 0.0, 0.0))
        .is_hit_test_visible(open)
        .opacity(if open { 1.0 } else { 0.0 })
        .opacity_transition(theme::FAST)
        .translation(if open { 0.0 } else { 80.0 }, 0.0)
        .translation_transition(theme::NORMAL)
        .content(content)
}

fn describe(shell: &Shell, app: &Arc<App>, context: &Context) -> View {
    let lang = shell.lang;
    let palette = shell.palette;
    let send = |make: fn(String) -> Action| {
        let id = app.id.clone();
        context.callback(move |()| Message::App(make(id.clone())))
    };

    let mut badges = vec![
        theme::badge(
            app_row::source_label(app.source, lang),
            palette.neutral(),
            palette,
        )
        .into(),
    ];
    if app.broken {
        let text = lang.no_uninstaller;
        badges.push(theme::badge(text, palette.caution(), palette).into());
    } else if app.is_quiet() {
        let text = lang.silent_removal;
        badges.push(theme::badge(text, palette.success(), palette).into());
    }
    if app.protected {
        let text = lang.protected;
        badges.push(theme::badge(text, palette.caution(), palette).into());
    }

    let fields = [
        (lang.publisher, Some(app.publisher.clone())),
        (lang.version, Some(app.version.clone())),
        (lang.size_label, app.size.map(|size| lang.size(size))),
        (
            lang.installed_on,
            app.installed.map(|date| lang.format_date(date)),
        ),
        (
            lang.technology,
            (!app.installer.label().starts_with('-')).then(|| app.installer.label().to_string()),
        ),
        (
            lang.location,
            app.location.as_ref().map(|path| path.display().to_string()),
        ),
        (
            lang.uninstall_command,
            app.uninstall.as_ref().map(|command| command.display()),
        ),
        (
            lang.registry,
            app.registry.as_ref().map(|key| key.to_string()),
        ),
    ];
    let fields = fields
        .into_iter()
        .filter_map(|(label, value)| Some((label, value.filter(|value| !value.is_empty())?)))
        .map(|(label, value)| {
            StackPanel::new()
                .spacing(2.0)
                .children((
                    theme::caption(label),
                    theme::body(value).is_text_selection_enabled(true),
                ))
                .into()
        })
        .collect::<Vec<View>>();

    let mut links = Vec::<View>::new();
    if app.location.is_some() {
        links.push(
            Button::new()
                .on_click(send(Action::Reveal))
                .content(theme::icon_label(icon::FOLDER, lang.open_folder))
                .into(),
        );
    }
    if app.website.is_some() {
        links.push(
            Button::new()
                .on_click(send(Action::Website))
                .content(theme::icon_label(icon::GLOBE, lang.website))
                .into(),
        );
    }

    Grid::new()
        .rows([GridLength::Auto, GridLength::STAR, GridLength::Auto])
        .children((
            Grid::new()
                .margin(Thickness::new(20.0, 18.0, 12.0, 12.0))
                .columns([GridLength::Auto, GridLength::STAR, GridLength::Auto])
                .column_spacing(14.0)
                .children((
                    app_row::app_icon(shell.source_icon(app), 44.0),
                    theme::subtitle(&app.name)
                        .grid_column(1)
                        .font_size(18.0)
                        .text_wrapping(TextWrapping::Wrap)
                        .max_lines(3)
                        .vertical_alignment(VerticalAlignment::Center),
                    Border::new()
                        .grid_column(2)
                        .vertical_alignment(VerticalAlignment::Top)
                        .content(theme::icon_button(
                            icon::CANCEL,
                            lang.close,
                            context.callback(|()| Message::CloseDetails),
                        )),
                )),
            theme::animated(
                app.id.as_str(),
                ScrollViewer::new().content(
                    StackPanel::new()
                        .spacing(14.0)
                        .margin(Thickness::new(20.0, 4.0, 20.0, 20.0))
                        .children((
                            theme::row(6.0).children(badges),
                            theme::row(8.0).children(links),
                            StackPanel::new().spacing(12.0).children(fields),
                        )),
                ),
            )
            .grid_row(1),
            Border::new()
                .grid_row(2)
                .padding(16.0)
                .border_brush(ThemeBrush::CardStroke)
                .border_thickness(Thickness::new(0.0, 1.0, 0.0, 0.0))
                .content(
                    Button::new()
                        .style(ButtonStyle::Accent)
                        .automation_id("uninstall-one")
                        .horizontal_alignment(HorizontalAlignment::Stretch)
                        .is_enabled(!app.protected)
                        .on_click(send(Action::Uninstall))
                        .content(theme::icon_label(icon::DELETE, lang.uninstall)),
                ),
        ))
        .into()
}
