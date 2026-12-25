use super::{Evidence, Footprint, Installed, Leftover, Target};
use crate::names::is_publisher;
use crate::platform::{env, files};
use crate::{Cancel, Source};
use std::path::{Path, PathBuf};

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
        let mut roots = env::data_roots();
        roots.extend(env::program_roots());
        scan_roots(&roots, footprint, installed, found);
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

fn scan_shortcuts(footprint: &Footprint, found: &mut Vec<Leftover>) {
    let roots = env::shortcut_roots();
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
const RECENT_DAYS: u64 = 30;

/// Folders in the install locations that no installed application uses and that hold no program.
pub fn orphans(installed: &Installed, cancel: &Cancel) -> Vec<Leftover> {
    let mut found = Vec::new();
    for folder in env::program_roots().iter().flat_map(|root| files::subfolders(root)) {
        if cancel.is_cancelled() {
            break;
        }
        let name = folder_name(&folder);
        if files::is_protected(&folder)
            || files::is_shared_name(&name)
            || installed.uses(&folder)
            || !files::find_files(&folder, &["exe", "dll", "sys", "msi"], 6, 1).is_empty()
            || files::changed_recently(&folder, RECENT_DAYS)
        {
            continue;
        }
        let mut evidence = vec![Evidence::NoPrograms];
        if files::folder_size(&folder, cancel) == Some(0) {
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
}
