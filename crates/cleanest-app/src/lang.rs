use cleanest_core::Date;
use cleanest_core::platform::env;
use cleanest_core::settings::Language;

/// The interface language. Text sits next to the code that shows it, in both languages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Lang {
    Pt,
    En,
}

impl Lang {
    pub fn resolve(setting: Language) -> Self {
        match setting {
            Language::Portuguese => Self::Pt,
            Language::English => Self::En,
            Language::System if env::ui_language().starts_with("pt") => Self::Pt,
            Language::System => Self::En,
        }
    }

    pub fn t(self, pt: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::Pt => pt,
            Self::En => en,
        }
    }

    /// A count with its noun, as in `1 item` and `2 items`.
    pub fn count(self, count: usize, pt: [&'static str; 2], en: [&'static str; 2]) -> String {
        let plural = usize::from(count != 1);
        format!("{count} {}", self.t(pt[plural], en[plural]))
    }

    pub fn apps(self, count: usize) -> String {
        self.count(count, ["aplicação", "aplicações"], ["app", "apps"])
    }

    pub fn items(self, count: usize) -> String {
        self.count(count, ["item", "itens"], ["item", "items"])
    }

    pub fn size(self, bytes: u64) -> String {
        cleanest_core::format_size(bytes, if self == Self::Pt { ',' } else { '.' })
    }

    pub fn date(self, date: Date) -> String {
        match self {
            Self::Pt => format!("{:02}/{:02}/{}", date.day, date.month, date.year),
            Self::En => date.to_string(),
        }
    }
}
