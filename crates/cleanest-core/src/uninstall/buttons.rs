//! Decides what to press in the window of an uninstaller, as someone who wants the application gone
//! and nothing else would.
//!
//! It moves the uninstallation forward, but never agrees to restart Windows, to delete the user's
//! own data, to remove files that other applications share or to take up an offer. When in doubt it
//! presses nothing, and the next way of removing the application takes over.

use crate::names::mentions;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Kind {
    Button,
    Radio,
    Check,
    Text,
    Progress,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Control {
    pub kind: Kind,
    pub label: String,
    pub enabled: bool,
    pub checked: bool,
}

/// What can be read in one window.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct Dialog {
    pub title: String,
    pub controls: Vec<Control>,
}

impl Dialog {
    /// Whether it waits for an answer, instead of showing how the work is going.
    pub fn asks(&self) -> bool {
        let any = |kind| self.controls.iter().any(|control| control.kind == kind && control.enabled);
        any(Kind::Button) && !any(Kind::Progress)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Choice {
    /// The control to use, as an index.
    pub control: Option<usize>,
    /// It wanted to restart Windows.
    pub restart: bool,
}

/// What pressing a button means.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Answer {
    Uninstall,
    Yes,
    Next,
    Ok,
    Ignore,
    Finish,
    No,
    NoToAll,
}

/// From the most to the least specific way to move forward.
const FORWARD: [Answer; 6] = [
    Answer::Uninstall, Answer::Yes, Answer::Next, Answer::Ok, Answer::Ignore, Answer::Finish,
];

// The words below are lowercase, in English, German, Spanish, French, Italian, Dutch, Polish,
// Portuguese, Russian, Japanese and Chinese. Several are the start of a longer word.

const UNINSTALL: &[&str] = &[
    "uninstall", "remove", "delete", "deinstall", "entfern", "lösch", "desinstal", "elimin",
    "quitar", "borrar", "désinstall", "supprim", "disinstall", "rimuov", "rimozion", "elimina",
    "verwijder", "de-install", "deïnstall", "odinstal", "deinstal", "usuń", "remov", "apagar",
    "excluir", "удал", "деинсталл", "アンインストール", "削除", "卸载", "卸載", "解除安装",
    "解除安裝", "移除", "删除", "刪除",
];

const YES: &[&str] = &["yes", "ja", "sí", "si", "oui", "sì", "tak", "sim", "да", "はい", "是"];

const NO: &[&str] = &[
    "no", "nein", "non", "nee", "nie", "não", "нет", "いいえ", "否", "keep", "behalten",
    "conservar", "mantener", "conserver", "garder", "mantieni", "conserva", "behouden", "zachowaj",
    "manter", "сохранить", "保持", "保留",
];

const LATER: &[&str] = &[
    "later", "später", "más tarde", "luego", "plus tard", "più tardi", "później", "mais tarde",
    "depois", "позже", "позднее", "後で", "あとで", "稍后", "稍後", "以后",
];

const ALL: &[&str] = &["all", "alle", "todo", "tout", "tutti", "wszystk", "всех", "すべて", "全"];

const NEXT: &[&str] = &[
    "next", "continue", "proceed", "weiter", "fortfahren", "fortsetzen", "siguiente", "continuar",
    "suivant", "continuer", "avanti", "continua", "volgende", "doorgaan", "verder", "dalej",
    "kontynuuj", "seguinte", "próximo", "avançar", "далее", "продолжить", "次へ", "続行", "続ける",
    "下一步", "继续", "繼續",
];

const OK: &[&str] = &["ok", "okay", "aceptar", "ок", "确定", "確定"];

const IGNORE: &[&str] = &[
    "ignore", "skip", "ignorieren", "überspringen", "omitir", "ignorer", "passer", "ignora",
    "salta", "negeren", "overslaan", "ignoruj", "zignoruj", "pomiń", "ignorar", "saltar", "пропустить",
    "無視", "スキップ", "忽略", "跳过", "略過",
];

const FINISH: &[&str] = &[
    "finish", "done", "close", "exit", "quit", "fertig", "fertigstellen", "fertig stellen",
    "schließen", "beenden", "finalizar", "terminar", "cerrar", "salir", "terminer", "fermer",
    "quitter", "fine", "termina", "chiudi", "esci", "voltooien", "sluiten", "afsluiten", "gereed",
    "zakończ", "zamknij", "gotowe", "concluir", "fechar", "sair", "готово", "завершить", "закрыть",
    "выход", "完了", "閉じる", "終了", "完成", "关闭", "關閉", "退出",
];

/// In a label, these turn everything else around.
const AGAINST: &[&str] = &[
    "cancel", "abbrechen", "annul", "anuluj", "отмена", "отменить", "キャンセル", "取消", "not",
    "don't", "don’t", "nicht", "ne pas", "niet", "не", "repair", "repar", "répar", "ripara", "napraw",
    "исправ", "восстанов", "修復", "修复", "modify", "change", "ändern", "modific", "modifi",
    "wijzig", "zmień", "изменить", "変更", "更改",
];

const RESTART: &[&str] = &[
    "restart", "reboot", "neu start", "neustart", "neu zu start", "reinici", "redémarr", "riavvi",
    "opnieuw op", "herstart", "uruchom ponownie", "ponowne uruchom", "ponownego uruchom",
    "ponownie uruchom", "перезагру", "再起動", "重新启动", "重启", "重新啟動", "重新開機",
];

const OWN_DATA: &[&str] = &[
    "settings", "preferences", "data", "personal", "profile", "configuration", "saved", "saves",
    "documents", "einstellung", "daten", "benutzerdaten", "persönlich", "spielst", "konfiguration",
    "configura", "datos", "preferencias", "partidas", "paramètres", "données", "préférences",
    "sauvegardes", "impostazioni", "dati", "preferenze", "salvatagg", "instellingen", "gegevens",
    "voorkeuren", "ustawie", "dane", "danych", "preferencje", "definições", "dados", "preferências",
    "guardad", "настройк", "данны", "сохранен", "設定", "データ", "セーブ", "设置", "設置", "数据",
    "數據", "资料", "存档", "配置",
];

const KEEP: &[&str] = &[
    "keep", "preserve", "retain", "behalten", "beibehalten", "conserv", "manten", "garder",
    "mantien", "mantener", "behouden", "bewaren", "zachowa", "manter", "сохранить", "оставить",
    "残", "保持", "保留",
];

const SHARED: &[&str] = &[
    "shared", "gemeinsam", "compartid", "partagé", "condivis", "gedeeld", "współdziel", "współuży",
    "partilhad", "compartilhad", "общий", "общие", "共有", "共享", "共用",
];

const OFFER: &[&str] = &[
    "survey", "feedback", "website", "web site", "web page", "questionnaire", "reinstall",
    "instead", "discount", "offer", "umfrage", "webseite", "encuesta", "sitio web", "sondage",
    "site web", "sondaggio", "sito", "enquête", "ankiet", "stron", "inquérito", "pesquisa",
    "página", "опрос", "сайт", "アンケート", "调查", "調查", "网站",
];

/// A label without its access key and arrows, in lowercase.
fn plain(label: &str) -> String {
    let label = label.replace('&', "").to_lowercase();
    let mut label = label.trim();
    // Where letters are not on the keyboard, the access key follows the text, as in `はい(Y)`.
    if let Some((text, key)) = label.rsplit_once('(')
        && key.trim_end_matches([')', '>', ' ']).chars().count() == 1
        && !text.trim().is_empty()
    {
        label = text;
    }
    label
        .trim_matches(|c: char| c.is_whitespace() || "<>«»‹›→←.…:!".contains(c))
        .to_string()
}

fn answer(label: &str) -> Option<Answer> {
    let label = plain(label);
    let is = |words: &[&str]| words.contains(&label.as_str());
    let words = label
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>();
    let first = *words.first()?;
    if NO.contains(&first) || mentions(&label, LATER) {
        return Some(if mentions(&label, ALL) { Answer::NoToAll } else { Answer::No });
    }
    // Long texts are explanations, not answers.
    if words.len() > 6 || mentions(&label, AGAINST) || mentions(&label, RESTART) {
        return None;
    }
    if mentions(&label, UNINSTALL) {
        Some(Answer::Uninstall)
    } else if YES.contains(&first) {
        Some(Answer::Yes)
    } else if is(NEXT) {
        Some(Answer::Next)
    } else if is(OK) {
        Some(Answer::Ok)
    } else if is(IGNORE) {
        Some(Answer::Ignore)
    } else if is(FINISH) {
        Some(Answer::Finish)
    } else {
        None
    }
}

/// Chooses what to use next in a window. While the uninstaller is `busy`, the buttons that would
/// close the window are left alone.
pub fn choose(dialog: &Dialog, busy: bool) -> Choice {
    let find = |kind: Kind, wanted: &dyn Fn(&Control) -> bool| {
        dialog
            .controls
            .iter()
            .position(|control| control.kind == kind && control.enabled && wanted(control))
    };
    let mut text = String::new();
    let mut readable = false;
    for control in &dialog.controls {
        if control.kind != Kind::Button {
            text.push_str(&control.label.to_lowercase());
            text.push('\n');
        }
        readable |= control.kind == Kind::Text && !control.label.trim().is_empty();
    }

    let restart = mentions(&text, RESTART);
    let postpones = |control: &Control| {
        matches!(answer(&control.label), Some(Answer::No | Answer::NoToAll))
    };
    let restarts = |control: &Control| {
        mentions(&control.label.to_lowercase(), RESTART) && !postpones(control)
    };
    if restart {
        let ticked = find(Kind::Check, &|check| check.checked && restarts(check));
        let postpone = find(Kind::Radio, &|radio| !radio.checked && postpones(radio));
        if let Some(control) = ticked.or(postpone) {
            return Choice { control: Some(control), restart: true };
        }
    }
    // Of the options to modify, repair or remove.
    let removes = |radio: &Control| answer(&radio.label) == Some(Answer::Uninstall);
    if find(Kind::Radio, &|radio| radio.checked && removes(radio)).is_none()
        && let Some(control) = find(Kind::Radio, &|radio| removes(radio))
    {
        return Choice { control: Some(control), restart: false };
    }

    let button = |wanted: Answer| {
        find(Kind::Button, &|button| answer(&button.label) == Some(wanted))
    };
    let unwanted = restart
        || mentions(&text, SHARED)
        || mentions(&text, OFFER)
        || (mentions(&text, OWN_DATA) && !mentions(&text, KEEP));
    if unwanted && let Some(control) = button(Answer::NoToAll).or_else(|| button(Answer::No)) {
        return Choice { control: Some(control), restart };
    }
    // The restart was put off in the page itself.
    let postponed = dialog.controls.iter().any(|control| match control.kind {
        Kind::Radio => control.checked && postpones(control),
        Kind::Check => !control.checked && restarts(control),
        _ => false,
    });
    for wanted in FORWARD {
        let Some(control) = button(wanted) else {
            continue;
        };
        let agreed = match wanted {
            // Text about a restart is common in the first pages, as advice.
            Answer::Uninstall | Answer::Next | Answer::Ignore => true,
            Answer::Yes => readable && !unwanted,
            Answer::Ok => !restart || postponed,
            _ => !busy && (!restart || postponed),
        };
        return Choice {
            control: agreed.then_some(control),
            restart: restart && !agreed,
        };
    }
    let only_restarts = find(Kind::Button, &|button| restarts(button)).is_some();
    Choice { control: None, restart: restart && only_restarts }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a window from its texts. Buttons are in brackets, as in `[Yes]`, and disabled ones
    /// have a minus, as in `[-Next]`. Options are `( )` or `(x)`, and check boxes `{ }` or `{x}`.
    fn dialog(parts: &[&str]) -> Dialog {
        let control = |part: &&str| {
            let (kind, label, checked) = if let Some(rest) = part.strip_prefix('[') {
                (Kind::Button, rest.trim_end_matches(']'), false)
            } else if let Some(rest) = part.strip_prefix("( )").or(part.strip_prefix("(x)")) {
                (Kind::Radio, rest, part.starts_with("(x)"))
            } else if let Some(rest) = part.strip_prefix("{ }").or(part.strip_prefix("{x}")) {
                (Kind::Check, rest, part.starts_with("{x}"))
            } else {
                (Kind::Text, *part, false)
            };
            Control {
                kind,
                label: label.trim().trim_start_matches('-').into(),
                enabled: !label.starts_with('-'),
                checked,
            }
        };
        Dialog { title: "Setup".into(), controls: parts.iter().map(control).collect() }
    }

    fn pressed(parts: &[&str]) -> Option<String> {
        let choice = choose(&dialog(parts), false);
        choice.control.map(|control| parts[control].to_string())
    }

    #[test]
    fn moves_forward_in_every_language() {
        for (text, buttons) in [
            ("Remove Foo from your computer?", ["[&Yes]", "[&No]"]),
            ("Möchten Sie Foo vollständig entfernen?", ["[&Ja]", "[&Nein]"]),
            ("¿Desea quitar Foo?", ["[&Sí]", "[&No]"]),
            ("Voulez-vous vraiment désinstaller Foo ?", ["[&Oui]", "[&Non]"]),
            ("Rimuovere Foo?", ["[&Sì]", "[&No]"]),
            ("Wilt u Foo verwijderen?", ["[&Ja]", "[&Nee]"]),
            ("Czy na pewno usunąć Foo?", ["[&Tak]", "[&Nie]"]),
            ("Tem a certeza de que quer remover o Foo?", ["[&Sim]", "[&Não]"]),
            ("Удалить Foo?", ["[&Да]", "[&Нет]"]),
            ("Foo を削除しますか?", ["[はい(&Y)]", "[いいえ(&N)]"]),
            ("确实要卸载 Foo 吗？", ["[是(&Y)]", "[否(&N)]"]),
            ("Ready", ["[&Next >]", "[Cancel]"]),
            ("Bereit", ["[&Weiter >]", "[Abbrechen]"]),
            ("Pronto", ["[&Seguinte >]", "[Cancelar]"]),
            ("Pronto", ["[&Avançar >]", "[Cancelar]"]),
            ("Prêt", ["[Suivant >]", "[Annuler]"]),
            ("準備完了", ["[次へ(&N) >]", "[キャンセル]"]),
            ("准备就绪", ["[下一步(&N) >]", "[取消]"]),
            ("Ready", ["[Uninstall Foo]", "[Close]"]),
            ("Pronto", ["[&Desinstalar]", "[Fechar]"]),
            ("Gotowe", ["[Odinstaluj]", "[Zamknij]"]),
            ("Foo was removed.", ["[&Finish]", "[-Cancel]"]),
        ] {
            assert_eq!(pressed(&[text, buttons[1], buttons[0]]).as_deref(), Some(buttons[0]));
        }
    }

    #[test]
    fn never_restarts_windows() {
        let question = "You must restart your computer. Do you want to restart it now?";
        assert_eq!(pressed(&[question, "[Yes]", "[No]"]).as_deref(), Some("[No]"));
        assert_eq!(
            pressed(&["O computador tem de ser reiniciado.", "[Reiniciar agora]", "[Mais tarde]"])
                .as_deref(),
            Some("[Mais tarde]")
        );
        for parts in [
            &[question, "[Yes]"][..],
            &["Setup will restart Windows.", "[OK]", "[Cancel]"],
            &["Setup will restart Windows.", "[Restart now]"],
        ] {
            let choice = choose(&dialog(parts), false);
            assert_eq!(choice, Choice { control: None, restart: true }, "{parts:?}");
        }

        let page = |now, later| ["Done", now, later, "[Finish]"];
        let choice = pressed(&page("(x)Reboot now", "( )I want to manually reboot later"));
        assert_eq!(choice.as_deref(), Some("( )I want to manually reboot later"));
        let choice = pressed(&page("( )Reboot now", "(x)I want to manually reboot later"));
        assert_eq!(choice.as_deref(), Some("[Finish]"));
        assert_eq!(
            pressed(&["Done", "{x}Restart the computer now", "[Finish]"]).as_deref(),
            Some("{x}Restart the computer now")
        );
        assert_eq!(
            pressed(&["Done", "{ }Restart the computer now", "[Finish]"]).as_deref(),
            Some("[Finish]")
        );
        // In the first page of many wizards.
        let advice = "Close other programs to avoid having to reboot your computer.";
        assert_eq!(pressed(&[advice, "[Next >]", "[Cancel]"]).as_deref(), Some("[Next >]"));
    }

    #[test]
    fn keeps_what_is_not_only_of_the_application() {
        for (text, wanted) in [
            ("Do you also want to delete your settings?", "[No]"),
            ("Do you want to keep your settings?", "[Yes]"),
            ("The shared file x.dll is no longer used. Remove it?", "[No]"),
            ("Would you like to take a short survey?", "[No]"),
            ("Are you sure you want to remove Foo and all of its components?", "[Yes]"),
        ] {
            assert_eq!(pressed(&[text, "[Yes]", "[No]"]).as_deref(), Some(wanted), "{text}");
        }
        assert_eq!(
            pressed(&["Shared file. Remove it?", "[Yes]", "[Yes to All]", "[No]", "[No to All]"])
                .as_deref(),
            Some("[No to All]")
        );
    }

    #[test]
    fn does_nothing_when_in_doubt() {
        for parts in [
            &["Foo is running.", "[Retry]", "[Cancel]"][..],
            &["Working", "[-Next >]", "[Cancel]"],
            &["Choose", "[Repair]", "[Modify]"],
            &["Do not close this window", "[Don't uninstall]"],
            // Nothing says what the question is.
            &["[Yes]", "[No]"],
        ] {
            assert_eq!(pressed(parts), None, "{parts:?}");
        }
        let working = dialog(&["Removing files", "[Close]"]);
        assert_eq!(choose(&working, true).control, None);
        assert_eq!(choose(&working, false).control, Some(1));
    }

    #[test]
    fn picks_removal_among_the_options() {
        let page = |remove| ["Welcome", "(x)Modify", "( )Repair", remove, "[Next >]"];
        assert_eq!(pressed(&page("( )Remove")).as_deref(), Some("( )Remove"));
        let mut chosen = page("(x)Remove");
        chosen[1] = "( )Modify";
        assert_eq!(pressed(&chosen).as_deref(), Some("[Next >]"));
    }
}
