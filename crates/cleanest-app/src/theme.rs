//! Shared look: type ramp, spacing, colours and motion, following the Windows 11 guidelines.

use std::time::Duration;
use windows_reactor::*;

/// Small state changes, such as a selection mark.
pub const FAST: Duration = Duration::from_millis(167);
/// Surfaces that slide in and out.
pub const NORMAL: Duration = Duration::from_millis(280);
/// Slow, repeating or celebratory motion.
pub const SLOW: Duration = Duration::from_millis(600);

/// Glyphs of the Segoe Fluent Icons font.
pub mod icon {
    pub const APPS: &str = "\u{e71d}";
    pub const APP: &str = "\u{ecaa}";
    pub const BROOM: &str = "\u{ea99}";
    pub const CANCEL: &str = "\u{e711}";
    pub const CHECK: &str = "\u{e73e}";
    pub const CLOCK: &str = "\u{e823}";
    pub const DELETE: &str = "\u{e74d}";
    pub const DOCUMENT: &str = "\u{e8a5}";
    pub const ERROR: &str = "\u{e783}";
    pub const FOLDER: &str = "\u{e8b7}";
    pub const GLOBE: &str = "\u{e774}";
    pub const INFO: &str = "\u{e946}";
    pub const OPEN: &str = "\u{e8a7}";
    pub const POWER: &str = "\u{e7e8}";
    pub const REFRESH: &str = "\u{e72c}";
    pub const REGISTRY: &str = "\u{e8f1}";
    pub const RESTART: &str = "\u{e777}";
    pub const SAVE: &str = "\u{e74e}";
    pub const SEARCH: &str = "\u{e721}";
    pub const SERVICE: &str = "\u{e912}";
    pub const SETTINGS: &str = "\u{e713}";
    pub const SHIELD: &str = "\u{ea18}";
    pub const SKIP: &str = "\u{e893}";
    pub const WARNING: &str = "\u{e7ba}";
}

/// Colours the theme resources do not expose, for the active scheme.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Palette {
    pub dark: bool,
}

impl Palette {
    pub fn success(self) -> Color {
        if self.dark { Color::rgb(108, 203, 95) } else { Color::rgb(15, 123, 15) }
    }

    pub fn caution(self) -> Color {
        if self.dark { Color::rgb(252, 225, 0) } else { Color::rgb(157, 93, 0) }
    }

    pub fn critical(self) -> Color {
        if self.dark { Color::rgb(255, 153, 164) } else { Color::rgb(196, 43, 28) }
    }

    pub fn neutral(self) -> Color {
        if self.dark { Color::rgb(160, 160, 160) } else { Color::rgb(110, 110, 110) }
    }

    /// A faint fill, for badges and tracks.
    pub fn tint(self, color: Color) -> Color {
        Color::argb(if self.dark { 38 } else { 26 }, color.r, color.g, color.b)
    }

    pub fn fill(self) -> Color {
        if self.dark { Color::argb(21, 255, 255, 255) } else { Color::argb(15, 0, 0, 0) }
    }

    /// An opaque surface next to the content.
    pub fn panel(self) -> Color {
        if self.dark { Color::rgb(44, 44, 44) } else { Color::rgb(252, 252, 252) }
    }

    /// An opaque surface that floats above the content.
    pub fn flyout(self) -> Color {
        if self.dark { Color::rgb(58, 58, 58) } else { Color::rgb(255, 255, 255) }
    }

    pub fn flyout_stroke(self) -> Color {
        if self.dark { Color::argb(40, 255, 255, 255) } else { Color::argb(46, 0, 0, 0) }
    }
}

pub fn glyph(code: &str, size: f64) -> FontIcon {
    FontIcon::new().glyph(code).font_size(size)
}

pub fn title(text: impl AsRef<str>) -> TextBlock {
    TextBlock::new()
        .text(text)
        .font_size(28.0)
        .font_weight(FontWeight::SEMI_BOLD)
        .automation_heading_level(AutomationHeadingLevel::Level1)
}

pub fn subtitle(text: impl AsRef<str>) -> TextBlock {
    TextBlock::new()
        .text(text)
        .font_size(20.0)
        .font_weight(FontWeight::SEMI_BOLD)
}

pub fn strong(text: impl AsRef<str>) -> TextBlock {
    TextBlock::new()
        .text(text)
        .font_weight(FontWeight::SEMI_BOLD)
        .text_trimming(TextTrimming::CharacterEllipsis)
        .max_lines(1)
}

/// Body text that may take several lines.
pub fn body(text: impl AsRef<str>) -> TextBlock {
    TextBlock::new().text(text).text_wrapping(TextWrapping::Wrap)
}

/// Secondary text on a single line.
pub fn caption(text: impl AsRef<str>) -> TextBlock {
    TextBlock::new()
        .text(text)
        .font_size(12.0)
        .opacity(0.68)
        .text_trimming(TextTrimming::CharacterEllipsis)
        .max_lines(1)
}

pub fn card() -> Border {
    Border::new()
        .background(ThemeBrush::CardBackground)
        .border_brush(ThemeBrush::CardStroke)
        .border_thickness(1.0)
        .corner_radius(8.0)
        .padding(Thickness::xy(16.0, 14.0))
}

pub fn row(spacing: f64) -> StackPanel {
    StackPanel::new()
        .orientation(Orientation::Horizontal)
        .spacing(spacing)
}

/// A small coloured label.
pub fn badge(text: impl AsRef<str>, color: Color, palette: Palette) -> Border {
    Border::new()
        .background(palette.tint(color))
        .corner_radius(4.0)
        .padding(Thickness::new(6.0, 1.0, 6.0, 2.0))
        .vertical_alignment(VerticalAlignment::Center)
        .content(TextBlock::new().text(text).font_size(11.0).foreground(color))
}

/// The content of a button with an icon in front of its text.
pub fn icon_label(code: &str, text: impl AsRef<str>) -> StackPanel {
    row(8.0).children((
        glyph(code, 14.0).vertical_alignment(VerticalAlignment::Center),
        TextBlock::new()
            .text(text)
            .vertical_alignment(VerticalAlignment::Center),
    ))
}

/// A square button that shows only an icon. The label is its tooltip and accessible name.
pub fn icon_button(code: &str, label: &str, on_click: impl IntoUnitCallback) -> View {
    Button::new()
        .style(ButtonStyle::Subtle)
        .width(36.0)
        .height(32.0)
        .padding(0.0)
        .automation_name(label)
        .on_click(on_click)
        .content(glyph(code, 15.0))
        .tooltip(label)
}

/// A centred message for pages with nothing to list.
pub fn empty(code: &str, heading: &str, text: &str) -> StackPanel {
    StackPanel::new()
        .spacing(8.0)
        .vertical_alignment(VerticalAlignment::Center)
        .horizontal_alignment(HorizontalAlignment::Center)
        .margin(Thickness::new(0.0, 0.0, 0.0, 60.0))
        .children((
            glyph(code, 40.0).opacity(0.5),
            subtitle(heading)
                .horizontal_alignment(HorizontalAlignment::Center)
                .margin(Thickness::new(0.0, 12.0, 0.0, 0.0)),
            body(text)
                .opacity(0.68)
                .max_width(420.0)
                .text_alignment(TextAlignment::Center),
        ))
}

/// A scrolling list that only creates the rows in view.
pub fn virtual_list(source: VirtualSource, bottom: f64) -> ScrollViewer {
    ScrollViewer::new()
        .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
        .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
        .content(
            ItemsRepeater::new()
                .margin(Thickness::new(32.0, 0.0, 32.0, bottom))
                .virtual_source(source),
        )
}

/// Content that fades and slides in whenever `key` changes.
pub fn animated(key: impl Into<Key>, content: impl Into<View>) -> Grid {
    Grid::new()
        .children_transitions([ThemeTransition::Entrance])
        .keyed_children([keyed(key, content)])
}
