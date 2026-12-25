use super::{Evidence, Footprint, Installed, Leftover, Target};
use crate::Source;
use crate::names::is_publisher;
use crate::platform::files;
use crate::platform::reg::{Hive, RegPath};
use std::path::Path;

const HIVES: [Hive; 3] = [Hive::User, Hive::Machine, Hive::Machine32];

const APP_PATHS: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths";
const TRACING: &str = r"SOFTWARE\Microsoft\Tracing";
const UNINSTALL: &str = crate::discover::UNINSTALL_KEY;

/// Keys whose values name programs by path. Only single values are ever removed from these.
const VALUE_KEYS: &[(Hive, &str)] = &[
    (Hive::User, r"Software\Microsoft\Windows\CurrentVersion\Run"),
    (Hive::User, r"Software\Microsoft\Windows\CurrentVersion\RunOnce"),
    (Hive::Machine, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run"),
    (Hive::Machine32, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run"),
    (
        Hive::User,
        r"Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers",
    ),
    (
        Hive::User,
        r"Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Compatibility Assistant\Store",
    ),
    (
        Hive::User,
        r"Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\MuiCache",
    ),
    (
        Hive::Machine,
        r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules",
    ),
];

/// Keys directly under `Software` that belong to Windows or to every application.
const SHARED: &[&str] = &[
    "microsoft", "classes", "clients", "policies", "wow6432node", "registeredapplications",
    "odbc", "windows", "appdatalow", "khronos", "intel", "netscape", "openssh", "partner",
    "setup", "description", "dotnet", "mozillaplugins", "macromedia",
];

/// Whether a key must never be deleted, whatever led to it. Also checked before deleting.
pub fn is_protected(path: &RegPath) -> bool {
    let lower = path.path.to_lowercase();
    let parts = lower.split('\\').collect::<Vec<_>>();
    if parts.iter().any(|part| part.is_empty()) || parts[0] != "software" || parts.len() < 2 {
        return true;
    }
    if !SHARED.contains(&parts[1]) {
        return false;
    }
    // Inside a shared key, only entries that belong to a single application.
    ![UNINSTALL, APP_PATHS, TRACING].iter().any(|parent| {
        lower
            .strip_prefix(&parent.to_lowercase())
            .and_then(|rest| rest.strip_prefix('\\'))
            .is_some_and(|rest| !rest.is_empty() && !rest.contains('\\'))
    })
}

/// Whether single values may be removed from this key.
pub fn allows_value_removal(path: &RegPath) -> bool {
    VALUE_KEYS
        .iter()
        .any(|(hive, key)| *hive == path.hive && key.eq_ignore_ascii_case(&path.path))
}

pub fn scan(footprint: &Footprint, installed: &Installed, found: &mut Vec<Leftover>) {
    let app = &footprint.app;
    if let Some(key) = &app.registry
        && key.exists()
    {
        found.push(Leftover::new(
            Target::Key(key.clone()),
            &app.name,
            [Evidence::UninstallEntry],
        ));
    }
    // Store applications keep their registry data in a private hive.
    if app.source == Source::Store {
        return;
    }
    scan_software(footprint, installed, found);
    scan_programs(footprint, found);
    if let Some(location) = &app.location
        && !installed.uses(location)
        && !files::is_protected(location)
    {
        scan_values(location, &app.name, found);
    }
}

fn scan_software(footprint: &Footprint, installed: &Installed, found: &mut Vec<Leftover>) {
    let app = &footprint.app;
    let mut consider = |key: RegPath, extra: Option<Evidence>| {
        if let Some(mut evidence) = installed.judge(key.leaf(), &footprint.pattern)
            && !is_protected(&key)
        {
            evidence.extend(extra);
            found.push(Leftover::new(Target::Key(key), &app.name, evidence));
        }
    };
    for hive in HIVES {
        let software = RegPath::new(hive, "SOFTWARE");
        for name in software.keys() {
            if SHARED.contains(&name.to_lowercase().as_str()) {
                continue;
            }
            let key = software.join(&name);
            if is_publisher(&name, &app.publisher) {
                for child in key.keys() {
                    consider(key.join(&child), Some(Evidence::InsidePublisherFolder));
                }
            }
            consider(key, None);
        }
    }
}

/// Keys named after the application's own executables.
fn scan_programs(footprint: &Footprint, found: &mut Vec<Leftover>) {
    let Some(location) = &footprint.app.location else {
        return;
    };
    let name = &footprint.app.name;
    for hive in HIVES {
        let paths = RegPath::new(hive, APP_PATHS);
        for program in &footprint.programs {
            let key = paths.join(program);
            let points_here = key
                .open()
                .and_then(|key| key.get_string(""))
                .is_ok_and(|path| {
                    files::is_within(Path::new(path.trim_matches('"')), location)
                });
            if points_here {
                found.push(Leftover::new(
                    Target::Key(key),
                    name,
                    [Evidence::PointsToRemovedApp],
                ));
            }
        }
    }
    for hive in [Hive::Machine, Hive::Machine32] {
        let tracing = RegPath::new(hive, TRACING);
        for program in &footprint.programs {
            let stem = program.trim_end_matches(".exe");
            for suffix in ["RASAPI32", "RASMANCS"] {
                let key = tracing.join(&format!("{stem}_{suffix}"));
                if key.exists() {
                    found.push(Leftover::new(
                        Target::Key(key),
                        name,
                        [Evidence::NamedAfterProgram],
                    ));
                }
            }
        }
    }
}

fn scan_values(location: &Path, app: &str, found: &mut Vec<Leftover>) {
    let folder = format!("{}\\", files::key(location));
    for (hive, path) in VALUE_KEYS {
        let key = RegPath::new(*hive, *path);
        let strings = key.strings();
        for name in key.value_names() {
            let data = strings
                .iter()
                .find(|(known, _)| *known == name)
                .map(|(_, data)| data.as_str())
                .unwrap_or_default();
            if name.to_lowercase().contains(&folder) || data.to_lowercase().contains(&folder) {
                found.push(Leftover::new(
                    Target::Value(key.clone(), name),
                    app,
                    [Evidence::PointsToRemovedApp],
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_keys_are_protected() {
        let user = |path: &str| RegPath::new(Hive::User, path);
        for path in [
            "Software",
            r"Software\Microsoft",
            r"SOFTWARE\Microsoft\Windows",
            r"SOFTWARE\Classes\Applications",
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\A\B",
            r"SOFTWARE\\Contoso",
            r"SYSTEM\CurrentControlSet\Services\Contoso",
            "",
        ] {
            assert!(is_protected(&user(path)), "{path} must be protected");
        }
        for path in [
            r"Software\Contoso",
            r"Software\Contoso\Paint",
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Paint",
            r"SOFTWARE\Microsoft\Tracing\paint_RASAPI32",
        ] {
            assert!(!is_protected(&user(path)), "{path} must be removable");
        }
    }

    #[test]
    fn values_are_only_removed_from_known_keys() {
        assert!(allows_value_removal(&RegPath::new(
            Hive::User,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run"
        )));
        assert!(!allows_value_removal(&RegPath::new(
            Hive::User,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion"
        )));
    }
}
