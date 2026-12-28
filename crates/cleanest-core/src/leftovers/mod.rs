//! Finding and removing what uninstallers leave behind.
//!
//! Every item carries the evidence that led to it. The evidence adds up to a score, and the
//! score to a [`Confidence`], so people can see why something is on the list.

mod folders;
mod registry;
mod remove;

use crate::names::{Match, Pattern};
use crate::platform::reg::RegPath;
use crate::platform::{com, env, files, shell};
use crate::{App, Cancel};
use std::path::{Path, PathBuf};

pub(crate) use remove::{Backup, remove_empty_parents};
pub use remove::{Report, remove};

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Target {
    Folder(PathBuf),
    File(PathBuf),
    Key(RegPath),
    Value(RegPath, String),
}

impl Target {
    pub fn is_registry(&self) -> bool {
        matches!(self, Self::Key(_) | Self::Value(..))
    }

    pub fn display(&self) -> String {
        match self {
            Self::Folder(path) | Self::File(path) => path.display().to_string(),
            Self::Key(path) => path.to_string(),
            Self::Value(path, name) => format!("{path} → {name}"),
        }
    }

    pub fn exists(&self) -> bool {
        match self {
            Self::Folder(path) | Self::File(path) => path.exists(),
            Self::Key(path) => path.exists(),
            Self::Value(path, name) => path.open().is_ok_and(|key| key.get_type(name).is_ok()),
        }
    }
}

/// A reason to believe, or doubt, that an item belongs to a removed application.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Evidence {
    WasInstallFolder,
    UninstallEntry,
    PointsToRemovedApp,
    NamedAfterProgram,
    SameName,
    SimilarName,
    InsidePublisherFolder,
    /// It held the application, or everything of its publisher.
    AppFolder,
    Empty,
    NoPrograms,
    BrokenShortcut,
    PublisherStillInstalled,
    MatchesInstalledApp,
}

impl Evidence {
    pub fn weight(self) -> i32 {
        match self {
            Self::UninstallEntry => 90,
            Self::WasInstallFolder | Self::PointsToRemovedApp => 80,
            Self::SameName | Self::NamedAfterProgram => 70,
            Self::BrokenShortcut => 60,
            Self::Empty | Self::AppFolder => 40,
            Self::NoPrograms => 30,
            Self::SimilarName | Self::InsidePublisherFolder => 25,
            Self::PublisherStillInstalled => -30,
            Self::MatchesInstalledApp => -60,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Confidence {
    Low,
    Medium,
    High,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Leftover {
    pub target: Target,
    /// The application it belonged to, or empty when unknown.
    pub app: String,
    pub size: u64,
    pub evidence: Vec<Evidence>,
}

impl Leftover {
    fn new(target: Target, app: &str, evidence: impl IntoIterator<Item = Evidence>) -> Self {
        Self {
            target,
            app: app.to_string(),
            size: 0,
            evidence: evidence.into_iter().collect(),
        }
    }

    fn score(&self) -> i32 {
        self.evidence.iter().map(|item| item.weight()).sum()
    }

    pub fn confidence(&self) -> Confidence {
        match self.score() {
            70.. => Confidence::High,
            40..70 => Confidence::Medium,
            _ => Confidence::Low,
        }
    }
}

/// What an application looks like while it is still installed.
///
/// Capture it before uninstalling: afterwards nothing says which shortcuts and programs it had.
#[derive(Clone, Debug)]
pub struct Footprint {
    pub app: App,
    pattern: Pattern,
    /// Lowercase executable file names.
    programs: Vec<String>,
    shortcuts: Vec<PathBuf>,
}

impl Footprint {
    fn new(app: &App, shortcuts: &[(PathBuf, PathBuf)]) -> Self {
        let location = app.location.as_deref();
        let programs = location
            .map(|folder| files::find_files(folder, &["exe"], 3, 300))
            .unwrap_or_default()
            .iter()
            .filter_map(|path| Some(path.file_name()?.to_string_lossy().to_lowercase()))
            .filter(|name| !is_generic_program(name))
            .collect();
        Self {
            app: app.clone(),
            pattern: Pattern::new(&app.name, &app.publisher),
            programs,
            shortcuts: shortcuts
                .iter()
                .filter(|(_, target)| {
                    location.is_some_and(|folder| files::is_within(target, folder))
                })
                .map(|(shortcut, _)| shortcut.clone())
                .collect(),
        }
    }

    pub fn capture(apps: &[App]) -> Vec<Self> {
        let shortcuts = shortcuts();
        apps.iter().map(|app| Self::new(app, &shortcuts)).collect()
    }
}

/// Program names many applications share, which identify none of them.
fn is_generic_program(name: &str) -> bool {
    [
        "setup.exe", "install.exe", "uninstall.exe", "update.exe", "updater.exe", "launcher.exe",
        "helper.exe", "crashpad_handler.exe", "python.exe", "pythonw.exe", "node.exe", "java.exe",
        "javaw.exe", "cmd.exe", "7z.exe", "7za.exe", "ffmpeg.exe", "git.exe", "app.exe",
    ]
    .contains(&name)
        || name.starts_with("unins")
        || name.starts_with("vcredist")
        || name.starts_with("vc_redist")
}

/// Every shortcut in the usual places, with its target.
pub(crate) fn shortcuts() -> Vec<(PathBuf, PathBuf)> {
    let _com = com::Apartment::enter();
    env::shortcut_roots()
        .iter()
        .flat_map(|root| files::find_files(root, &["lnk"], 4, 5000))
        .filter_map(|path| {
            let target = shell::shortcut_target(&path)?;
            Some((path, target))
        })
        .collect()
}

/// Applications that remain installed. Nothing they use may be offered for removal.
struct Installed {
    locations: Vec<PathBuf>,
    patterns: Vec<Pattern>,
    publishers: Vec<String>,
}

impl Installed {
    fn new(apps: &[App], removed: &[Footprint]) -> Self {
        let apps = apps
            .iter()
            .filter(|app| !app.broken && !removed.iter().any(|gone| gone.app.id == app.id))
            .collect::<Vec<_>>();
        Self {
            locations: apps
                .iter()
                .flat_map(|app| {
                    let uninstaller = app
                        .uninstall
                        .as_ref()
                        .and_then(|command| command.program.parent())
                        .filter(|folder| folder.is_absolute())
                        .map(Path::to_path_buf);
                    app.location.clone().into_iter().chain(uninstaller)
                })
                .collect(),
            patterns: apps
                .iter()
                .filter(|app| !app.system)
                .map(|app| Pattern::new(&app.name, &app.publisher))
                .collect(),
            publishers: apps
                .iter()
                .filter(|app| !app.publisher.is_empty())
                .map(|app| app.publisher.clone())
                .collect(),
        }
    }

    fn uses(&self, path: &Path) -> bool {
        self.locations
            .iter()
            .any(|used| files::is_within(used, path) || files::is_within(path, used))
    }

    fn has_name(&self, name: &str) -> bool {
        self.patterns
            .iter()
            .any(|pattern| pattern.compare(name) == Match::Same)
    }

    fn has_publisher(&self, name: &str) -> bool {
        self.publishers
            .iter()
            .any(|publisher| crate::names::is_publisher(name, publisher))
    }

    /// Evidence for a name found directly in a shared place, or `None` if it does not match.
    fn judge(&self, name: &str, pattern: &Pattern) -> Option<Vec<Evidence>> {
        let mut evidence = match pattern.compare(name) {
            Match::None => return None,
            Match::Partial => vec![Evidence::SimilarName],
            Match::Same => vec![Evidence::SameName],
        };
        if self.has_name(name) {
            evidence.push(Evidence::MatchesInstalledApp);
        }
        if self.has_publisher(name) {
            evidence.push(Evidence::PublisherStillInstalled);
        }
        Some(evidence)
    }
}

/// Lists what is left of applications that were just removed.
///
/// `progress` receives the number of applications already searched.
pub fn scan(
    removed: &[Footprint],
    installed: &[App],
    cancel: &Cancel,
    progress: impl Fn(usize),
) -> Vec<Leftover> {
    let installed = Installed::new(installed, removed);
    let mut found = Vec::new();
    for (index, footprint) in removed.iter().enumerate() {
        if cancel.is_cancelled() {
            return Vec::new();
        }
        progress(index);
        folders::scan(footprint, &installed, &mut found);
        registry::scan(footprint, &installed, &mut found);
    }
    finish(found, cancel)
}

/// Lists abandoned folders, broken shortcuts and dead uninstall entries of unknown origin.
pub fn orphans(installed: &[App], cancel: &Cancel) -> Vec<Leftover> {
    let used = Installed::new(installed, &[]);
    let mut found = folders::orphans(&used, cancel);
    // While its folder exists the application may still work, so its entry is not an orphan.
    let dead = |app: &&App| {
        app.broken && !app.system && !app.location.as_ref().is_some_and(|folder| folder.exists())
    };
    for app in installed.iter().filter(dead) {
        if let Some(key) = &app.registry {
            found.push(Leftover::new(
                Target::Key(key.clone()),
                &app.name,
                [Evidence::UninstallEntry],
            ));
        }
    }
    for (shortcut, target) in shortcuts() {
        // A missing drive may only be unplugged, so its shortcuts are not broken.
        let drive_present = target.ancestors().last().is_some_and(Path::is_dir);
        if target.is_absolute() && drive_present && !target.exists() {
            let name = shortcut
                .file_stem()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            found.push(Leftover::new(
                Target::File(shortcut),
                &name,
                [Evidence::BrokenShortcut],
            ));
        }
    }
    finish(found, cancel)
}

/// Merges duplicates, drops items inside other items, measures and sorts.
fn finish(found: Vec<Leftover>, cancel: &Cancel) -> Vec<Leftover> {
    let mut merged = Vec::<Leftover>::new();
    for item in found {
        let same = merged.iter_mut().find(|known| {
            known.target.display().to_lowercase() == item.target.display().to_lowercase()
        });
        match same {
            Some(known) => {
                for evidence in item.evidence {
                    if !known.evidence.contains(&evidence) {
                        known.evidence.push(evidence);
                    }
                }
            }
            None => merged.push(item),
        }
    }
    // The doubts outweigh the evidence, so it is not worth showing.
    merged.retain(|item| item.score() > 0);
    let folders = merged
        .iter()
        .filter_map(|item| match &item.target {
            Target::Folder(path) => Some((path.clone(), item.confidence())),
            _ => None,
        })
        .collect::<Vec<_>>();
    // An item inside a less certain folder stays, so it can be removed on its own.
    merged.retain(|item| match &item.target {
        Target::Folder(path) | Target::File(path) => !folders.iter().any(|(folder, confidence)| {
            files::key(folder) != files::key(path)
                && files::is_within(path, folder)
                && *confidence >= item.confidence()
        }),
        Target::Key(_) | Target::Value(..) => true,
    });
    for item in &mut merged {
        item.size = match &item.target {
            Target::Folder(path) => files::folder_size(path, cancel).unwrap_or(0),
            Target::File(path) => path.metadata().map_or(0, |metadata| metadata.len()),
            Target::Key(_) | Target::Value(..) => 0,
        };
    }
    merged.sort_by_cached_key(|item| {
        (
            std::cmp::Reverse(item.confidence()),
            item.target.is_registry(),
            std::cmp::Reverse(item.size),
            item.target.display(),
        )
    });
    merged
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Source;

    fn app(name: &str, publisher: &str) -> App {
        let mut app = App::new(name, name, Source::Desktop);
        app.publisher = publisher.into();
        app
    }

    #[test]
    fn evidence_adds_up() {
        let item = |evidence: &[Evidence]| {
            Leftover::new(Target::File("x".into()), "", evidence.iter().copied()).confidence()
        };
        assert_eq!(item(&[Evidence::SameName]), Confidence::High);
        assert_eq!(item(&[Evidence::SimilarName]), Confidence::Low);
        assert_eq!(
            item(&[Evidence::SimilarName, Evidence::InsidePublisherFolder]),
            Confidence::Medium
        );
        assert_eq!(
            item(&[Evidence::SameName, Evidence::MatchesInstalledApp]),
            Confidence::Low
        );
    }

    #[test]
    fn installed_apps_protect_their_names_and_folders() {
        let mut other = app("Contoso Paint Pro", "Contoso");
        other.location = Some(r"C:\Program Files\Contoso\Paint Pro".into());
        let installed = Installed::new(&[other], &[]);
        assert!(installed.uses(Path::new(r"C:\Program Files\Contoso")));
        assert!(installed.uses(Path::new(r"C:\Program Files\Contoso\Paint Pro\bin")));
        assert!(!installed.uses(Path::new(r"C:\Program Files\Contoso\Paint")));

        let pattern = Pattern::new("Contoso Paint", "Contoso");
        let evidence = installed.judge("Paint Pro", &pattern).unwrap();
        assert!(evidence.contains(&Evidence::MatchesInstalledApp));
        assert_eq!(installed.judge("Paint", &pattern).unwrap(), [Evidence::SameName]);
        assert!(installed.judge("Music", &pattern).is_none());
    }

    #[test]
    fn nested_and_repeated_items_collapse() {
        let folder = Target::Folder(r"C:\x\App".into());
        let items = vec![
            Leftover::new(folder.clone(), "App", [Evidence::SameName]),
            Leftover::new(
                Target::Folder(r"c:\X\app".into()),
                "App",
                [Evidence::WasInstallFolder],
            ),
            Leftover::new(
                Target::File(r"C:\x\App\a.txt".into()),
                "App",
                [Evidence::SimilarName],
            ),
        ];
        let result = finish(items, &Cancel::new());
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].target, folder);
        assert_eq!(result[0].evidence.len(), 2);
    }
}
