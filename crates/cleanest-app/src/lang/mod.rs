//! The text of the interface, with one file per language. A language that misses a text does not
//! compile. To add one, copy `en.rs`, translate it and list it in `languages!`.

use cleanest_core::Date;
use cleanest_core::platform::env;
use std::fmt::Display;
use std::ops::Deref;

/// The forms of a text that depends on a count, in the order that `Lang::plural` picks them.
type Plural = &'static [&'static str];

/// Every text of the interface. `{}` is where a value goes.
pub struct Strings {
    /// The language's own name for itself.
    pub name: &'static str,
    pub decimal: char,
    pub date: &'static str,

    // Window and navigation
    pub apps_title: &'static str,
    pub startup: &'static str,
    pub cleanup: &'static str,
    pub settings: &'static str,
    pub nav_uninstalling: &'static str,
    pub nav_uninstallation: &'static str,
    pub search: &'static str,
    pub search_apps: &'static str,
    pub search_startup: &'static str,
    pub demo: &'static str,
    pub administrator: &'static str,
    pub close: &'static str,
    pub show: &'static str,
    pub back: &'static str,

    // App list
    pub looking_for_apps: &'static str,
    pub nothing_found: &'static str,
    pub nothing_found_hint: &'static str,
    pub refresh: &'static str,
    pub export: &'static str,
    pub export_csv: &'static str,
    pub export_json: &'static str,
    pub export_list: &'static str,
    pub list_saved: &'static str,
    pub sort_by: &'static str,
    pub name_label: &'static str,
    pub size_label: &'static str,
    pub install_date: &'static str,
    pub publisher: &'static str,
    pub select_all: &'static str,
    pub clear: &'static str,
    pub uninstall: &'static str,
    pub uninstall_named: &'static str,

    // Categories
    pub category_all: &'static str,
    pub programs: &'static str,
    pub packages: &'static str,
    pub unregistered: &'static str,
    pub broken: &'static str,
    pub program: &'static str,
    pub unregistered_app: &'static str,

    // App details
    pub details: &'static str,
    pub silent_removal: &'static str,
    pub no_uninstaller: &'static str,
    pub protected: &'static str,
    pub version: &'static str,
    pub installed_on: &'static str,
    pub technology: &'static str,
    pub location: &'static str,
    pub uninstall_command: &'static str,
    pub registry: &'static str,
    pub open_folder: &'static str,
    pub open_location: &'static str,
    pub website: &'static str,
    pub open_website: &'static str,

    // Reviewing an uninstallation
    pub step_review: &'static str,
    pub step_leftovers: &'static str,
    pub step_done: &'static str,
    pub elevate_title: &'static str,
    pub restart_as_admin: &'static str,
    pub needs_admin: &'static str,
    pub method_silent: &'static str,
    pub method_hidden: &'static str,
    pub method_window: &'static str,
    pub method_recycle: &'static str,
    pub method_leftovers: &'static str,
    pub no_window: &'static str,
    pub silent_mode: &'static str,
    pub restore_point: &'static str,
    pub cancel: &'static str,

    // Uninstalling
    pub uninstalling: &'static str,
    pub waiting: &'static str,
    pub follow_wizard: &'static str,
    pub skip: &'static str,
    pub preparing: &'static str,
    pub creating_restore_point: &'static str,
    pub looking_for_leftovers: &'static str,
    pub checking_leftovers: &'static str,
    pub progress: &'static str,
    pub keep_using: &'static str,
    pub stopping: &'static str,
    pub stop: &'static str,
    pub outcome_removed: &'static str,
    pub outcome_recycled: &'static str,
    pub outcome_restart: &'static str,
    pub outcome_no_uninstaller: &'static str,
    pub outcome_still_installed: &'static str,
    pub outcome_stuck: &'static str,
    pub outcome_cancelled: &'static str,
    pub outcome_skipped: &'static str,
    pub outcome_failed: &'static str,
    pub outcome_failed_code: &'static str,

    // Leftovers
    pub leftovers_title: &'static str,
    pub leftovers_text: &'static str,
    pub keep_them: &'static str,
    pub cleanup_text: &'static str,
    pub search_again: &'static str,
    pub all_clean: &'static str,
    pub all_clean_text: &'static str,
    pub files_recycled: &'static str,
    pub files_deleted: &'static str,
    pub select: &'static str,
    pub choice_safe: &'static str,
    pub choice_all: &'static str,
    pub choice_none: &'static str,
    pub safe: &'static str,
    pub likely: &'static str,
    pub unsure: &'static str,
    pub show_in_explorer: &'static str,

    // Why something is a leftover
    pub why_install_folder: &'static str,
    pub why_uninstall_entry: &'static str,
    pub why_points: &'static str,
    pub why_program_name: &'static str,
    pub why_same_name: &'static str,
    pub why_similar_name: &'static str,
    pub why_publisher_folder: &'static str,
    pub why_app_folder: &'static str,
    pub why_empty: &'static str,
    pub why_no_programs: &'static str,
    pub why_missing_target: &'static str,
    pub why_publisher_installed: &'static str,
    pub why_other_app: &'static str,

    // Finished
    pub all_done: &'static str,
    pub nothing_removed: &'static str,
    pub leftovers_cleaned: &'static str,
    pub freed: &'static str,
    pub restart_text: &'static str,
    pub restart_now: &'static str,
    pub retry: &'static str,
    pub back_to_apps: &'static str,
    pub in_recycle_bin: &'static str,
    pub backup_kept: &'static str,

    // Startup
    pub reading_startup: &'static str,
    pub startup_summary: &'static str,
    pub no_startup_match: &'static str,
    pub startup_folder: &'static str,
    pub scheduled_task: &'static str,
    pub service: &'static str,
    pub missing_file: &'static str,

    // Settings
    pub appearance: &'static str,
    pub theme: &'static str,
    pub theme_text: &'static str,
    pub use_windows_setting: &'static str,
    pub light: &'static str,
    pub dark: &'static str,
    pub language: &'static str,
    pub language_text: &'static str,
    pub section_uninstalling: &'static str,
    pub elevate_setting: &'static str,
    pub elevate_setting_text: &'static str,
    pub quiet_setting: &'static str,
    pub quiet_setting_text: &'static str,
    pub parallel_setting: &'static str,
    pub parallel_setting_text: &'static str,
    pub restore_setting: &'static str,
    pub restore_setting_text: &'static str,
    pub leftovers_setting: &'static str,
    pub leftovers_setting_text: &'static str,
    pub recycle_setting: &'static str,
    pub recycle_setting_text: &'static str,
    pub backups: &'static str,
    pub backups_text: &'static str,

    // Settings: app list and about
    pub app_list: &'static str,
    pub store_text: &'static str,
    pub unregistered_apps: &'static str,
    pub unregistered_apps_text: &'static str,
    pub system_components: &'static str,
    pub system_components_text: &'static str,
    pub updates: &'static str,
    pub updates_text: &'static str,
    pub about: &'static str,
    pub about_text: &'static str,
    pub licenses: &'static str,
    pub licenses_text: &'static str,
    pub source_code: &'static str,
    pub runtime_missing: &'static str,

    // Counts, with a form for each plural of the language
    pub apps_count: Plural,
    pub selected_count: Plural,
    pub items_selected: Plural,
    pub clean_items: Plural,
    pub elevate_text: Plural,
    pub uninstall_apps: Plural,
    pub open_wizard: Plural,
    pub apps_removed: Plural,
    pub items_removed: Plural,
    pub items_not_removed: Plural,
}

macro_rules! languages {
    ($($lang:ident $module:ident $tag:literal,)*) => {
        $(mod $module;)*

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum Lang {
            $($lang,)*
        }

        impl Lang {
            pub const ALL: &[Self] = &[$(Self::$lang,)*];

            /// What the settings file calls it.
            pub fn tag(self) -> &'static str {
                match self {
                    $(Self::$lang => $tag,)*
                }
            }
        }

        impl Deref for Lang {
            type Target = Strings;

            fn deref(&self) -> &Strings {
                match self {
                    $(Self::$lang => &$module::STRINGS,)*
                }
            }
        }
    };
}

// In the order of the list in the settings.
languages! {
    German de "de",
    English en "en",
    Spanish es "es",
    French fr "fr",
    Italian it "it",
    Dutch nl "nl",
    Polish pl "pl",
    BrazilianPortuguese pt_br "pt-br",
    Portuguese pt "pt",
    Russian ru "ru",
    Japanese ja "ja",
    Chinese zh "zh",
}

impl Lang {
    /// The language in the settings, or that of Windows if there is none.
    pub fn resolve(setting: &str) -> Self {
        Self::from_setting(setting).unwrap_or_else(|| Self::closest(&env::ui_language()))
    }

    pub fn from_setting(setting: &str) -> Option<Self> {
        match setting {
            // As version 0.1 wrote them.
            "portuguese" => Some(Self::Portuguese),
            "english" => Some(Self::English),
            tag => Self::ALL.iter().copied().find(|lang| lang.tag() == tag),
        }
    }

    /// The best match for a lowercase locale such as `pt-br` or `de-at`.
    fn closest(locale: &str) -> Self {
        let find = |tag: &str| Self::ALL.iter().copied().find(|lang| lang.tag() == tag);
        find(locale)
            .or_else(|| find(locale.split('-').next()?))
            .unwrap_or(Self::English)
    }

    /// Which form of a `Plural` goes with a count.
    fn plural(self, count: usize) -> usize {
        match self {
            Self::Japanese | Self::Chinese => 0,
            Self::French => usize::from(count > 1),
            Self::Polish | Self::Russian => match (count % 10, count % 100) {
                (1, _) if count == 1 => 0,
                (1, tens) if self == Self::Russian && tens != 11 => 0,
                (2..=4, tens) if !(12..=14).contains(&tens) => 1,
                _ => 2,
            },
            _ => usize::from(count != 1),
        }
    }

    pub fn count(self, forms: Plural, count: usize) -> String {
        fill(forms[self.plural(count)], [count])
    }

    pub fn size(self, bytes: u64) -> String {
        cleanest_core::format_size(bytes, self.decimal)
    }

    pub fn format_date(self, date: Date) -> String {
        self.date
            .replace("{y}", &date.year.to_string())
            .replace("{m}", &format!("{:02}", date.month))
            .replace("{d}", &format!("{:02}", date.day))
    }
}

/// Puts the values where the text has `{}`.
pub fn fill<const N: usize>(text: &str, values: [impl Display; N]) -> String {
    let mut parts = text.split("{}");
    let mut result = parts.next().unwrap_or_default().to_string();
    for (value, part) in values.iter().zip(parts) {
        result += &value.to_string();
        result += part;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_closest_language() {
        assert_eq!(Lang::closest("pt-pt"), Lang::Portuguese);
        assert_eq!(Lang::closest("pt-br"), Lang::BrazilianPortuguese);
        assert_eq!(Lang::closest("de-at"), Lang::German);
        assert_eq!(Lang::closest("zh-hans-cn"), Lang::Chinese);
        assert_eq!(Lang::closest("sv-se"), Lang::English);
        assert_eq!(Lang::closest(""), Lang::English);
    }

    #[test]
    fn settings_keep_working() {
        assert_eq!(Lang::from_setting("system"), None);
        assert_eq!(Lang::from_setting("portuguese"), Some(Lang::Portuguese));
        for lang in Lang::ALL {
            assert_eq!(Lang::from_setting(lang.tag()), Some(*lang));
        }
    }

    #[test]
    fn plurals_follow_each_language() {
        let forms = |lang: Lang| [0, 1, 2, 5, 11, 12, 21, 22, 101].map(|count| lang.plural(count));
        assert_eq!(forms(Lang::English), [1, 0, 1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(forms(Lang::French), [0, 0, 1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(forms(Lang::Polish), [2, 0, 1, 2, 2, 2, 2, 1, 2]);
        assert_eq!(forms(Lang::Russian), [2, 0, 1, 2, 2, 2, 0, 1, 0]);
        assert_eq!(forms(Lang::Japanese), [0; 9]);
        // Every form that can be picked exists.
        for lang in Lang::ALL {
            for count in 0..200 {
                assert!(!lang.count(lang.items_removed, count).is_empty());
            }
        }
    }

    #[test]
    fn values_go_in_order() {
        assert_eq!(fill("{} of {}", [1, 2]), "1 of 2");
        assert_eq!(fill("Uninstall {}?", ["a {} b"]), "Uninstall a {} b?");
    }
}
