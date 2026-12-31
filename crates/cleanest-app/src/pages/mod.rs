mod apps;
mod cleanup;
mod dock;
mod flow;
mod licenses;
mod settings;
mod startup;

use crate::flow::Stage;
use crate::shell::{Message, NoticeAction, Page, Shell};
use crate::theme::{self, icon};
use cleanest_core::settings::Theme;
use std::rc::Rc;
use windows_reactor::*;

type Context = ViewContext<Shell>;

/// The whole window: title bar, navigation, the current page and passing notices.
pub fn window(shell: &Shell, context: &mut Context) -> View {
    context.window_title("Cleanest");
    context.on_color_scheme(context.callback(Message::Scheme));
    context.on_window_size(context.callback(|size: WindowSize| Message::Resized(size.width)));
    let mut visuals = WindowVisuals::new()
        .backdrop(SystemBackdrop::Mica)
        .client_size(1180.0, 780.0)
        .theme(match shell.settings.theme {
            Theme::System => WindowTheme::System,
            Theme::Light => WindowTheme::Light,
            Theme::Dark => WindowTheme::Dark,
        })
        .constraints(WindowConstraints {
            min_width: Some(760.0),
            min_height: Some(520.0),
            ..Default::default()
        });
    if let Some(icon) = shell.window_icon() {
        visuals = visuals.icon(icon);
    }
    context.window_visuals(visuals);

    let lang = shell.lang;
    let page = match shell.page {
        Page::Apps => apps::page(shell, context),
        Page::Flow => flow::page(shell, context),
        Page::Startup => startup::page(shell, context),
        Page::Cleanup => cleanup::page(shell, context),
        Page::Settings => settings::page(shell, context),
        Page::Licenses => licenses::page(shell, context),
    };

    // The dock has room of its own, so it never covers what a page has at the bottom. It spans the
    // page too, or it would be cut off while it slides out.
    let dock_height = if shell.dock_open() { dock::HEIGHT } else { 0.0 };
    let content = Grid::new()
        .rows([GridLength::STAR, GridLength::Pixel(dock_height)])
        .children((
            theme::animated(shell.page.tag(), page),
            dock::dock(shell, context).grid_row_span(2),
        ));

    let escape = context.callback(|()| Message::Escape);
    let refresh = context.callback(|()| Message::Refresh);
    let root = Grid::new()
        .rows([GridLength::Auto, GridLength::STAR])
        .children((
            title_bar(shell, context),
            Grid::new().grid_row(1).children((
                NavigationView::new()
                    .pane_display_mode(NavigationViewPaneDisplayMode::Auto)
                    .open_pane_length(236.0)
                    .is_settings_visible(false)
                    .is_back_button_visible(NavigationViewBackButtonVisible::Collapsed)
                    .keyed_menu_items(navigation(shell))
                    .footer_menu_items((item(
                        Page::Settings,
                        // The licenses are a part of the settings.
                        if shell.page == Page::Licenses {
                            Page::Settings
                        } else {
                            shell.page
                        },
                        icon::SETTINGS,
                        lang.settings,
                    ),))
                    .on_selected_tag_changed(context.callback(|tag: Option<Rc<str>>| {
                        Message::Navigate(tag.map(|tag| tag.to_string()))
                    }))
                    .content(content),
                notice(shell, context),
            )),
        ));
    Border::new()
        .on_preview_key_down(RoutedCallback::new(move |info: KeyEventInfo| {
            const F5: VirtualKey = VirtualKey(0x74);
            match info.key {
                // Not marked as handled, so the search box can still clear itself.
                VirtualKey::ESCAPE => escape.call(()),
                F5 => refresh.call(()),
                _ => {}
            }
            info.key == F5
        }))
        .content(root)
        .into()
}

fn title_bar(shell: &Shell, context: &Context) -> TitleBar {
    const LOGO: &[u8] = include_bytes!("../../../../assets/cleanest-small.png");
    let lang = shell.lang;
    let mode = if shell.launch.demo {
        lang.demo
    } else if shell.elevated {
        lang.administrator
    } else {
        ""
    };
    TitleBar::new()
        .title("Cleanest")
        .subtitle(mode)
        .icon(Icon::image_data(EncodedImage::from_static(LOGO)))
        .preferred_height(WindowTitleBarHeight::Tall)
        .content(
            AutoSuggestBox::new()
                .width((shell.width * 0.36).clamp(220.0, 440.0))
                .automation_id("search")
                .automation_name(lang.search)
                .placeholder_text(match shell.page {
                    Page::Startup => lang.search_startup,
                    _ => lang.search_apps,
                })
                .query_icon(Icon::font(icon::SEARCH))
                .text(&shell.search)
                .on_text_changed(
                    context.callback(|text: Rc<str>| Message::Search(text.to_string())),
                ),
        )
}

fn item(page: Page, current: Page, code: &str, label: &str) -> NavigationViewItem {
    NavigationViewItem::new()
        .tag(page.tag())
        .automation_id(format!("nav-{}", page.tag()))
        .icon(Icon::font(code))
        .is_selected(page == current)
        .content(label)
}

fn navigation(shell: &Shell) -> Vec<KeyedView> {
    let lang = shell.lang;
    let mut items = vec![keyed(
        "apps",
        item(Page::Apps, shell.page, icon::APPS, lang.apps_title),
    )];
    // Present only while there is something to go back to.
    if let Some(flow) = &shell.flow {
        let label = match flow.stage {
            Stage::Running => format!(
                "{} ({}/{})",
                lang.nav_uninstalling,
                flow.finished(),
                flow.apps.len()
            ),
            _ => lang.nav_uninstallation.to_string(),
        };
        items.push(keyed(
            "flow",
            item(Page::Flow, shell.page, icon::DELETE, &label),
        ));
    }
    items.push(keyed(
        "startup",
        item(Page::Startup, shell.page, icon::POWER, lang.startup),
    ));
    items.push(keyed(
        "cleanup",
        item(Page::Cleanup, shell.page, icon::BROOM, lang.cleanup),
    ));
    items
}

/// A page heading with a summary under it and actions on the right.
fn header(title: &str, summary: impl AsRef<str>, actions: Vec<View>) -> Grid {
    let mut text = vec![View::from(theme::title(title))];
    if !summary.as_ref().is_empty() {
        text.push(theme::caption(summary).font_size(13.0).into());
    }
    Grid::new()
        .margin(Thickness::new(32.0, 22.0, 32.0, 14.0))
        .columns([GridLength::STAR, GridLength::Auto])
        .children((
            StackPanel::new().spacing(2.0).children(text),
            theme::row(4.0)
                .grid_column(1)
                .vertical_alignment(VerticalAlignment::Center)
                .children(actions),
        ))
}

/// Placeholder rows that breathe while the real ones load.
fn placeholders(shell: &Shell, count: usize) -> View {
    let fill = shell.palette.fill();
    let bar = |width: f64, height: f64| {
        Border::new()
            .width(width)
            .height(height)
            .corner_radius(4.0)
            .background(fill)
            .horizontal_alignment(HorizontalAlignment::Left)
    };
    let rows = (0..count)
        .map(|index| {
            // Uneven widths look like text, not like a table.
            let width = 140.0 + (index * 67 % 150) as f64;
            theme::card()
                .height(60.0)
                .corner_radius(4.0)
                .padding(Thickness::new(48.0, 0.0, 16.0, 0.0))
                .content(
                    theme::row(16.0)
                        .vertical_alignment(VerticalAlignment::Center)
                        .children((
                            bar(32.0, 32.0),
                            StackPanel::new()
                                .spacing(7.0)
                                .vertical_alignment(VerticalAlignment::Center)
                                .children((bar(width, 11.0), bar(width * 0.6, 9.0))),
                        )),
                )
                .into()
        })
        .collect::<Vec<View>>();
    Border::new()
        .margin(Thickness::xy(32.0, 0.0))
        .opacity(if shell.pulse { 1.0 } else { 0.45 })
        .opacity_transition(theme::SLOW)
        .content(StackPanel::new().spacing(4.0).children(rows))
        .into()
}

/// A message that slides in at the bottom, instead of a dialog that has to be dismissed.
fn notice(shell: &Shell, context: &Context) -> Border {
    let lang = shell.lang;
    let palette = shell.palette;
    let mut children = Vec::<View>::new();
    if let Some(notice) = &shell.notice {
        let (code, color) = match notice.severity {
            InfoBarSeverity::Success => (icon::CHECK, palette.success()),
            InfoBarSeverity::Warning => (icon::WARNING, palette.caution()),
            InfoBarSeverity::Error => (icon::ERROR, palette.critical()),
            _ => (icon::INFO, palette.neutral()),
        };
        children.push(
            theme::glyph(code, 16.0)
                .foreground(color)
                .vertical_alignment(VerticalAlignment::Center)
                .into(),
        );
        children.push(
            theme::body(&notice.text)
                .grid_column(1)
                .vertical_alignment(VerticalAlignment::Center)
                .automation_live_setting(AutomationLiveSetting::Polite)
                .into(),
        );
        if let Some(action) = &notice.action {
            children.push(
                Button::new()
                    .grid_column(2)
                    .on_click(context.callback(|()| Message::NoticeAction))
                    .content(match action {
                        NoticeAction::Reveal(_) => lang.show,
                        NoticeAction::Elevate => lang.restart_as_admin,
                    })
                    .into(),
            );
        }
        children.push(
            Border::new()
                .grid_column(3)
                .content(theme::icon_button(
                    icon::CANCEL,
                    lang.close,
                    context.callback(|()| Message::DismissNotice),
                ))
                .into(),
        );
    }
    // Keep clear of the bar that some pages have at the bottom.
    let raised = match shell.page {
        Page::Apps => !shell.selected.is_empty(),
        Page::Flow | Page::Cleanup => true,
        Page::Startup | Page::Settings | Page::Licenses => false,
    };
    let mut offset = if raised { -60.0 } else { 0.0 };
    if shell.dock_open() {
        offset -= dock::HEIGHT - 20.0;
    }
    if !shell.notice_open {
        offset = 72.0;
    }
    floating(shell, shell.notice_open)
        .translation(0.0, offset)
        .margin(Thickness::new(24.0, 0.0, 24.0, 24.0))
        .content(
            Grid::new()
                .column_spacing(12.0)
                .columns([
                    GridLength::Auto,
                    GridLength::STAR,
                    GridLength::Auto,
                    GridLength::Auto,
                ])
                .children(children),
        )
}

/// A bar above the content that slides in from below while `open`.
fn floating(shell: &Shell, open: bool) -> Border {
    Border::new()
        .horizontal_alignment(HorizontalAlignment::Center)
        .vertical_alignment(VerticalAlignment::Bottom)
        .max_width(720.0)
        .padding(Thickness::new(16.0, 10.0, 10.0, 10.0))
        .corner_radius(10.0)
        .background(shell.palette.flyout())
        .border_brush(shell.palette.flyout_stroke())
        .border_thickness(1.0)
        .is_hit_test_visible(open)
        .opacity(if open { 1.0 } else { 0.0 })
        .opacity_transition(theme::FAST)
        .translation(0.0, if open { 0.0 } else { 72.0 })
        .translation_transition(theme::NORMAL)
}
