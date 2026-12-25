use super::{Context, header};
use crate::shell::{Message, Page, Shell};
use crate::theme::{self, icon};
use windows_reactor::*;

/// Embedded, so that every notice comes along with a lone executable.
const NOTICE: &str = include_str!("../../../../NOTICE");
/// Written by `scripts/licenses.ps1`.
const THIRD_PARTY: &str = include_str!("../../../../THIRD-PARTY.txt");

/// A part of a program that someone else made.
struct Component {
    name: &'static str,
    license: &'static str,
    url: &'static str,
}

/// The lines such as `serde 1.0 | MIT | https://…` before the first text.
fn components() -> impl Iterator<Item = Component> {
    let list = THIRD_PARTY.split("\n=== ").next().unwrap_or_default();
    list.lines().filter_map(|line| {
        let mut fields = line.split(" | ");
        Some(Component {
            name: fields.next()?,
            license: fields.next()?,
            url: fields.next()?,
        })
    })
}

/// The texts that follow, each under a line such as `=== MIT License`.
fn texts() -> impl Iterator<Item = (&'static str, &'static str)> {
    let texts = THIRD_PARTY.split("\n=== ").skip(1);
    texts.filter_map(|text| text.split_once('\n'))
}

pub fn page(shell: &Shell, context: &Context) -> View {
    let lang = shell.lang;
    let back = Button::new()
        .automation_id("back")
        .on_click(context.callback(|()| Message::Open(Page::Settings)))
        .content(lang.back);

    let mut children = vec![document("Cleanest", NOTICE)];
    children.extend(components().map(|component| {
        let url = component.url;
        theme::card()
            .padding(Thickness::xy(16.0, 8.0))
            .content(
                Grid::new()
                    .columns([GridLength::STAR, GridLength::Auto])
                    .column_spacing(16.0)
                    .children((
                        StackPanel::new()
                            .vertical_alignment(VerticalAlignment::Center)
                            .children((
                                theme::body(component.name),
                                theme::caption(component.license),
                            )),
                        Border::new()
                            .grid_column(1)
                            .vertical_alignment(VerticalAlignment::Center)
                            .content(theme::icon_button(
                                icon::GLOBE,
                                lang.open_website,
                                context.callback(move |()| Message::OpenLink(url)),
                            )),
                    )),
            )
            .into()
    }));
    children.extend(texts().map(|(title, text)| document(title, text)));

    Grid::new()
        .rows([GridLength::Auto, GridLength::STAR])
        .children((
            header(lang.licenses, lang.licenses_text, vec![back.into()]),
            ScrollViewer::new().grid_row(1).content(
                StackPanel::new()
                    .spacing(4.0)
                    .max_width(1000.0)
                    .margin(Thickness::new(32.0, 0.0, 32.0, 32.0))
                    .children(children),
            ),
        ))
        .into()
}

/// A text that stays folded until someone wants to read it.
fn document(title: &str, text: &str) -> View {
    Expander::new()
        .horizontal_alignment(HorizontalAlignment::Stretch)
        .horizontal_content_alignment(HorizontalAlignment::Left)
        .header(theme::strong(title))
        .content(
            theme::body(text.trim())
                .font_family("Consolas")
                .font_size(12.0)
                .is_text_selection_enabled(true),
        )
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_license_has_its_text() {
        let titles = Vec::from_iter(texts().map(|(title, _)| title.trim()));
        assert!(titles.contains(&"Apache License 2.0"));
        assert!(texts().all(|(_, text)| text.len() > 500));
        let mut count = 0;
        for component in components() {
            count += 1;
            assert!(component.url.starts_with("https://"), "{}", component.name);
            let name = component.name.split(' ').next().unwrap();
            match component.license {
                "Apache-2.0" => {}
                "MIT" => assert!(titles.contains(&format!("MIT License: {name}").as_str())),
                _ => assert!(titles.contains(&component.name), "{}", component.name),
            }
        }
        assert!(count > 10);
    }
}
