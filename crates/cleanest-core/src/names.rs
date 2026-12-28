//! Comparing application names with folder and registry key names.

/// Words that say nothing about which product a name refers to.
const NOISE: &[&str] = &[
    "version", "edition", "x64", "x86", "64bit", "32bit", "64", "32", "bit", "amd64", "arm64",
    "win64", "win32", "windows", "for", "the", "en", "us", "pt", "user", "setup",
];

/// Company suffixes that differ between the registry and the names people see.
const COMPANY: &[&str] = &[
    "inc", "llc", "ltd", "gmbh", "corp", "corporation", "co", "company", "sa", "ab", "bv", "oy",
    "srl", "limited", "software", "technologies", "team", "foundation", "project", "contributors",
];

/// Lowercase words of a name, without versions, architectures or anything in parentheses.
pub fn words(name: &str) -> Vec<String> {
    let mut depth = 0_u32;
    let visible = name
        .chars()
        .map(|c| match c {
            '(' | '[' => {
                depth += 1;
                ' '
            }
            ')' | ']' => {
                depth = depth.saturating_sub(1);
                ' '
            }
            _ if depth > 0 => ' ',
            _ => c,
        })
        .collect::<String>();
    let source = if visible.trim().is_empty() { name } else { &visible };
    let all = source
        .to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || matches!(c, '+' | '#' | '.')))
        .map(|word| word.trim_matches('.').to_string())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>();
    let useful = all
        .iter()
        .filter(|word| !NOISE.contains(&word.as_str()) && !is_version(word))
        .cloned()
        .collect::<Vec<_>>();
    if useful.is_empty() { all } else { useful }
}

pub fn publisher_words(name: &str) -> Vec<String> {
    let all = words(name);
    let useful = all
        .iter()
        .filter(|word| !COMPANY.contains(&word.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    if useful.is_empty() { all } else { useful }
}

/// Joins words so that `Node.js` and `nodejs` are equal.
fn join(words: &[String]) -> String {
    words.concat().replace('.', "")
}

fn is_version(word: &str) -> bool {
    let digits = word.strip_prefix('v').unwrap_or(word);
    digits.contains('.')
        && digits.starts_with(|c: char| c.is_ascii_digit())
        && digits
            .split('.')
            .all(|part| part.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// How well a folder or key name matches an application.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Match {
    None,
    /// One name contains the other, as in `Editor` and `Editor Preview`.
    Partial,
    /// The same name once spacing, versions and the publisher are ignored.
    Same,
}

/// A name prepared for many comparisons.
#[derive(Clone, Debug, Default)]
pub struct Pattern {
    full: String,
    without_publisher: String,
    words: Vec<String>,
}

impl Pattern {
    pub fn new(name: &str, publisher: &str) -> Self {
        let words = words(name);
        let publisher = publisher_words(publisher);
        let rest = words
            .iter()
            .filter(|word| !publisher.contains(word))
            .cloned()
            .collect::<Vec<_>>();
        Self {
            full: join(&words),
            without_publisher: join(&rest),
            words: if rest.is_empty() { words } else { rest },
        }
    }

    pub fn compare(&self, candidate: &str) -> Match {
        let words = words(candidate);
        let joined = join(&words);
        // Very short names match far too much to be evidence of anything.
        if joined.chars().count() < 3 {
            return Match::None;
        }
        if joined == self.full
            || (joined == self.without_publisher && self.without_publisher.chars().count() >= 3)
        {
            return Match::Same;
        }
        let (shorter, longer) = if words.len() <= self.words.len() {
            (&words, &self.words)
        } else {
            (&self.words, &words)
        };
        let length = shorter.iter().map(|word| word.chars().count()).sum::<usize>();
        let contained = longer
            .windows(shorter.len().max(1))
            .any(|window| window == shorter.as_slice());
        // One word out of many is a coincidence, not a match.
        if contained && length >= 5 && shorter.len() * 3 > longer.len() {
            Match::Partial
        } else {
            Match::None
        }
    }
}

/// Whether a lowercase text has one of the words, or a longer one that starts with it.
pub fn mentions(text: &str, words: &[&str]) -> bool {
    // Chinese and Japanese do not separate words.
    let separated = |word: &str| word.chars().next().is_none_or(|c| u32::from(c) < 0x2e80);
    words.iter().any(|word| {
        text.match_indices(word).any(|(start, _)| {
            !separated(word)
                || !text[..start].chars().next_back().is_some_and(char::is_alphanumeric)
        })
    })
}

/// Whether `candidate` names the publisher itself rather than one product.
pub fn is_publisher(candidate: &str, publisher: &str) -> bool {
    let candidate = publisher_words(candidate).concat();
    let publisher = publisher_words(publisher).concat();
    candidate.chars().count() >= 2 && candidate == publisher
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_architectures_are_ignored() {
        assert_eq!(words("Paint Tool 5.1.2 (64-bit)"), ["paint", "tool"]);
        assert_eq!(words("7-Zip 23.01 (x64)"), ["7", "zip"]);
        assert_eq!(words("Notepad++"), ["notepad++"]);
        assert_eq!(words("(x64)"), ["x64"]);
    }

    #[test]
    fn matching() {
        let pattern = Pattern::new("Contoso Paint Studio 4.2", "Contoso Ltd.");
        assert_eq!(pattern.compare("Paint Studio"), Match::Same);
        assert_eq!(pattern.compare("PaintStudio"), Match::Same);
        assert_eq!(pattern.compare("contoso-paint-studio"), Match::Same);
        assert_eq!(pattern.compare("Paint Studio Beta"), Match::Partial);
        assert_eq!(pattern.compare("Studio"), Match::Partial);
        assert_eq!(pattern.compare("Contoso"), Match::None);
        assert_eq!(pattern.compare("Music"), Match::None);
        assert_eq!(pattern.compare("PS"), Match::None);
        assert_eq!(Pattern::new("Node.js", "").compare("nodejs"), Match::Same);
    }

    #[test]
    fn publishers() {
        assert!(is_publisher("Contoso", "Contoso Software, Inc."));
        assert!(!is_publisher("Contoso Paint", "Contoso Software, Inc."));
        assert!(!is_publisher("", ""));
    }
}
