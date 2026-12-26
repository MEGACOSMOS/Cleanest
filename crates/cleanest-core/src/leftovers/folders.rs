use super::{Evidence, Footprint, Installed, Leftover, Target};
use crate::names::is_publisher;
use crate::platform::{env, files};
use crate::{Cancel, Source};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub fn scan(footprint: &Footprint, installed: &Installed, found: &mut Vec<Leftover>) {
    let app = &footprint.app;
    if let Some(location) = &app.location
        && location.is_dir()
        && !files::is_protected(location)
        && !installed.uses(location)
    {
        found.push(Leftover::new(
            Target::Folder(location.clone()),
            &app.name,
            [Evidence::WasInstallFolder],
        ));
    }
    // Windows removes the data of Store applications by itself.
    if app.source != Source::Store {
        let roots = env::leftover_roots();
        scan_roots(&roots, footprint, installed, found);
        scan_emptied(&roots, footprint, installed, found);
    }
    scan_shortcuts(footprint, found);
    scan_crash_dumps(footprint, found);
}

/// Matches folders directly inside the roots, and inside a folder named after the publisher.
fn scan_roots(
    roots: &[PathBuf],
    footprint: &Footprint,
    installed: &Installed,
    found: &mut Vec<Leftover>,
) {
    let app = &footprint.app;
    let mut consider = |folder: &Path, extra: Option<Evidence>| {
        let name = folder_name(folder);
        if files::is_protected(folder) || installed.uses(folder) {
            return;
        }
        if let Some(mut evidence) = installed.judge(&name, &footprint.pattern) {
            evidence.extend(extra);
            found.push(Leftover::new(
                Target::Folder(folder.to_path_buf()),
                &app.name,
                evidence,
            ));
        }
    };
    for folder in roots.iter().flat_map(|root| files::subfolders(root)) {
        let name = folder_name(&folder);
        if files::is_shared_name(&name) {
            continue;
        }
        consider(&folder, None);
        if is_publisher(&name, &app.publisher) {
            for child in files::subfolders(&folder) {
                consider(&child, Some(Evidence::InsidePublisherFolder));
            }
        }
    }
}

/// Folders that held the application and have no files any more. Many uninstallers remove their
/// own folder and leave the one of the publisher around it, or an empty one in the Start menu.
fn scan_emptied(
    roots: &[PathBuf],
    footprint: &Footprint,
    installed: &Installed,
    found: &mut Vec<Leftover>,
) {
    let app = &footprint.app;
    let named_after_publisher = |folder: &Path| is_publisher(&folder_name(folder), &app.publisher);
    let around = app
        .location
        .iter()
        .chain(&footprint.shortcuts)
        .flat_map(|path| path.ancestors().skip(1).map(Path::to_path_buf));
    let of_publisher = roots
        .iter()
        .flat_map(|root| files::subfolders(root))
        .filter(|folder| named_after_publisher(folder));
    for folder in around.chain(of_publisher).collect::<HashSet<_>>() {
        let name = folder_name(&folder);
        if files::is_protected(&folder)
            || files::is_shared_name(&name)
            || !folder.is_dir()
            || installed.uses(&folder)
            || !files::has_no_files(&folder)
        {
            continue;
        }
        let mut evidence = vec![Evidence::Empty];
        // Anywhere else, it may be a folder that people made to keep their applications in.
        if named_after_publisher(&folder) || roots.iter().any(|root| files::is_within(&folder, root)) {
            evidence.insert(0, Evidence::AppFolder);
        }
        if installed.has_publisher(&name) {
            evidence.push(Evidence::PublisherStillInstalled);
        }
        found.push(Leftover::new(Target::Folder(folder), &app.name, evidence));
    }
}

fn scan_shortcuts(footprint: &Footprint, found: &mut Vec<Leftover>) {
    let roots = env::start_menu_roots();
    for shortcut in footprint.shortcuts.iter().filter(|path| path.is_file()) {
        let name = &footprint.app.name;
        found.push(Leftover::new(
            Target::File(shortcut.clone()),
            name,
            [Evidence::PointsToRemovedApp],
        ));
        // Offer the whole Start menu folder when this application was the only one in it.
        if let Some(folder) = shortcut.parent()
            && !files::is_protected(folder)
            && roots.iter().any(|root| {
                files::key(root) != files::key(folder) && files::is_within(folder, root)
            })
            && std::fs::read_dir(folder)
                .is_ok_and(|mut entries| entries.all(|entry| {
                    entry.is_ok_and(|entry| footprint.shortcuts.contains(&entry.path()))
                }))
        {
            found.push(Leftover::new(
                Target::Folder(folder.to_path_buf()),
                name,
                [Evidence::PointsToRemovedApp],
            ));
        }
    }
}

fn scan_crash_dumps(footprint: &Footprint, found: &mut Vec<Leftover>) {
    let Some(folder) = env::var("LOCALAPPDATA").map(|path| path.join("CrashDumps")) else {
        return;
    };
    for dump in files::find_files(&folder, &["dmp"], 0, 1000) {
        let name = folder_name(&dump).to_lowercase();
        if footprint
            .programs
            .iter()
            .any(|program| name.strip_prefix(program.as_str()).is_some_and(|rest| rest.starts_with('.')))
        {
            found.push(Leftover::new(
                Target::File(dump),
                &footprint.app.name,
                [Evidence::NamedAfterProgram],
            ));
        }
    }
}

/// Anything younger may be an installation or a download that has not finished.
const UNFINISHED: Duration = Duration::from_secs(30 * 86_400);
/// The same for a folder without files, which does not stay that way for long.
const UNFILLED: Duration = Duration::from_secs(3_600);

/// Folders that no installed application uses: without programs in the places where applications
/// install to, and without any files in those where they keep their data and shortcuts.
pub fn orphans(installed: &Installed, cancel: &Cancel) -> Vec<Leftover> {
    let program_roots = env::program_roots();
    let mut other_roots = env::data_roots();
    other_roots.extend(env::common_roots());
    other_roots.extend(env::start_menu_roots());

    let mut found = orphans_in(&program_roots, false, installed, cancel);
    found.extend(orphans_in(&other_roots, true, installed, cancel));
    found
}

fn orphans_in(
    roots: &[PathBuf],
    only_empty: bool,
    installed: &Installed,
    cancel: &Cancel,
) -> Vec<Leftover> {
    let mut found = Vec::new();
    for folder in roots.iter().flat_map(|root| files::subfolders(root)) {
        if cancel.is_cancelled() {
            break;
        }
        let name = folder_name(&folder);
        if files::is_protected(&folder) || files::is_shared_name(&name) || installed.uses(&folder) {
            continue;
        }
        let empty = files::has_no_files(&folder);
        let in_use = if empty {
            files::was_modified_within(&folder, UNFILLED)
        } else {
            only_empty
                || !files::find_files(&folder, &["exe", "dll", "sys", "msi"], 6, 1).is_empty()
                || files::changed_within(&folder, UNFINISHED)
        };
        if in_use {
            continue;
        }
        let mut evidence = vec![Evidence::NoPrograms];
        if empty {
            evidence.push(Evidence::Empty);
        }
        if installed.has_name(&name) {
            evidence.push(Evidence::MatchesInstalledApp);
        }
        if installed.has_publisher(&name) {
            evidence.push(Evidence::PublisherStillInstalled);
        }
        found.push(Leftover::new(Target::Folder(folder), &name, evidence));
    }
    found
}

fn folder_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::App;
    use crate::leftovers::Confidence;

    #[test]
    fn data_folders_are_matched_by_name_and_publisher() {
        let root = std::env::temp_dir().join(format!("cleanest-folders-{}", std::process::id()));
        for folder in [
            "Contoso Paint",
            r"Contoso\Paint",
            r"Contoso\Music",
            "Fabrikam",
            "Microsoft",
        ] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        let mut app = App::new("a", "Contoso Paint 3.1", Source::Desktop);
        app.publisher = "Contoso Ltd".into();
        let mut music = App::new("b", "Contoso Music", Source::Desktop);
        music.publisher = "Contoso Ltd".into();
        music.location = Some(root.join(r"Contoso\Music"));

        let footprint = Footprint::new(&app, &[]);
        let installed = Installed::new(&[music], std::slice::from_ref(&footprint));
        let mut found = Vec::new();
        scan_roots(std::slice::from_ref(&root), &footprint, &installed, &mut found);
        std::fs::remove_dir_all(&root).unwrap();

        let mut paths = found
            .iter()
            .map(|item| (item.target.clone(), item.confidence()))
            .collect::<Vec<_>>();
        paths.sort_by_key(|(target, _)| target.display());
        assert_eq!(
            paths,
            [
                (Target::Folder(root.join("Contoso Paint")), Confidence::High),
                (Target::Folder(root.join(r"Contoso\Paint")), Confidence::High),
            ]
        );
    }

    /// Makes the folders in a temporary place that is removed when the test ends.
    struct Tree(PathBuf);

    impl Tree {
        fn new(name: &str, folders: &[&str], files: &[&str]) -> Self {
            let root = std::env::temp_dir().join(format!("cleanest-{name}-{}", std::process::id()));
            for folder in folders {
                std::fs::create_dir_all(root.join(folder)).unwrap();
            }
            for file in files {
                std::fs::write(root.join(file), "x").unwrap();
            }
            Self(root)
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn sorted(found: &[Leftover]) -> Vec<(String, Confidence)> {
        let mut items = found
            .iter()
            .map(|item| {
                let Target::Folder(path) = &item.target else {
                    panic!("only folders are expected");
                };
                (folder_name(path), item.confidence())
            })
            .collect::<Vec<_>>();
        items.sort();
        items
    }

    #[test]
    fn emptied_folders_around_the_application_are_found() {
        let tree = Tree::new(
            "emptied",
            &[r"Programs\Contoso\Paint", r"Programs\Suite\Contoso Paint", r"Data\Contoso", r"Mine\Tools"],
            &[r"Data\Contoso\notes.txt"],
        );
        let roots = [tree.0.join("Programs"), tree.0.join("Data")];
        let mut app = App::new("a", "Contoso Paint 3.1", Source::Desktop);
        app.publisher = "Contoso Ltd".into();
        let mut scan = |location: &str| {
            app.location = Some(tree.0.join(location));
            let footprint = Footprint::new(&app, &[]);
            let mut found = Vec::new();
            scan_emptied(&roots, &footprint, &Installed::new(&[], &[]), &mut found);
            // The roots of this test are not known to `is_protected`.
            found.retain(|item| !roots.iter().any(|root| item.target == Target::Folder(root.clone())));
            sorted(&found)
        };
        // The one in `Data` has a file in it.
        assert_eq!(
            scan(r"Programs\Suite\Contoso Paint"),
            [("Contoso".into(), Confidence::High), ("Suite".into(), Confidence::High)]
        );
        // Outside the usual places nobody but the user knows what a folder is for.
        assert!(scan(r"Mine\Tools\Paint").contains(&("Tools".into(), Confidence::Medium)));
    }

    #[test]
    fn orphans_outside_the_program_folders_have_to_be_empty() {
        let tree = Tree::new("orphans", &[r"Old\Cache\Deep", "Kept", "Contoso Paint", "New"], &[r"Kept\a.txt"]);
        let past = std::time::SystemTime::now() - Duration::from_secs(90 * 86_400);
        for folder in ["Old", "Kept", "Contoso Paint"] {
            use std::os::windows::fs::OpenOptionsExt;
            const BACKUP_SEMANTICS: u32 = 0x0200_0000;
            std::fs::OpenOptions::new()
                .write(true)
                .custom_flags(BACKUP_SEMANTICS)
                .open(tree.0.join(folder))
                .and_then(|folder| folder.set_modified(past))
                .unwrap();
        }
        let app = App::new("a", "Contoso Paint", Source::Desktop);
        let installed = Installed::new(&[app], &[]);
        let found = orphans_in(std::slice::from_ref(&tree.0), true, &installed, &Cancel::new());
        assert_eq!(
            sorted(&found),
            [("Contoso Paint".into(), Confidence::Low), ("Old".into(), Confidence::High)]
        );
    }
}
