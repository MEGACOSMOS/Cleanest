use crate::{App, Date, IconRef, Installer, Scope, Source};
use std::path::{Path, PathBuf};
use windows::ApplicationModel::{Package, PackageSignatureKind};
use windows::Management::Deployment::{PackageManager, PackageTypes};
use windows::core::{HSTRING, Result};

pub fn scan() -> Vec<App> {
    let packages = (|| -> Result<Vec<Package>> {
        let manager = PackageManager::new()?;
        // An empty security identifier means the current user, which needs no elevation.
        Ok(manager
            .FindPackagesByUserSecurityIdWithPackageTypes(
                &HSTRING::new(),
                PackageTypes::Main,
            )?
            .into_iter()
            .collect())
    })();
    packages
        .unwrap_or_default()
        .iter()
        .filter_map(|package| read(package).ok().flatten())
        .collect()
}

fn read(package: &Package) -> Result<Option<App>> {
    let id = package.Id()?;
    let full_name = id.FullName()?.to_string_lossy();
    let family = id.Name()?.to_string_lossy();
    let display = package
        .DisplayName()
        .map(|name| name.to_string_lossy())
        .unwrap_or_default();
    // Packages without a resolvable name are parts of Windows that nothing shows to people.
    let hidden = display.trim().is_empty() || display.starts_with("ms-resource:");
    let name = if hidden { family } else { display };

    let mut app = App::new(format!("store:{full_name}"), name, Source::Store);
    app.installer = Installer::Msix;
    app.scope = Scope::User;
    app.publisher = package
        .PublisherDisplayName()
        .map(|name| name.to_string_lossy())
        .unwrap_or_default();
    if let Ok(version) = id.Version() {
        app.version = format!(
            "{}.{}.{}.{}",
            version.Major, version.Minor, version.Build, version.Revision
        );
    }
    app.installed = package
        .InstalledDate()
        .ok()
        .and_then(|date| Date::from_filetime(u64::try_from(date.ticks()).ok()?));
    app.location = package
        .InstalledPath()
        .ok()
        .map(|path| PathBuf::from(path.to_string_lossy()))
        .filter(|path| path.is_dir());
    app.icon = package
        .Logo()
        .and_then(|logo| logo.RawUri())
        .ok()
        .and_then(|uri| logo_file(&uri.to_string_lossy()))
        .map(IconRef::Image);
    let system = package.SignatureKind()? == PackageSignatureKind::System;
    app.system = hidden || system;
    app.protected = system;
    Ok(Some(app))
}

/// Resolves a logo to a file, preferring variants with more pixels.
fn logo_file(uri: &str) -> Option<PathBuf> {
    let path = uri.strip_prefix("file:///").unwrap_or(uri);
    let path = PathBuf::from(path.replace("%20", " ").replace('/', "\\"));
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    let extension = path.extension()?.to_string_lossy().into_owned();
    let base = stem.split(".scale-").next()?.split(".targetsize-").next()?;
    let folder = path.parent()?;
    ["scale-200", "scale-400", "scale-150", "scale-125", "scale-100"]
        .iter()
        .map(|variant| folder.join(format!("{base}.{variant}.{extension}")))
        .chain([path.clone()])
        .find(|path| Path::is_file(path))
}

/// Removes a package for the current user. Blocks until Windows finishes.
pub fn remove_package(app: &App) -> std::result::Result<(), String> {
    let name = app.id.strip_prefix("store:").ok_or("not a package")?;
    let result = PackageManager::new()
        .and_then(|manager| manager.RemovePackageAsync(&HSTRING::from(name)))
        .and_then(|operation| operation.join())
        .map_err(|error| error.message().to_string())?;
    let code = result.ExtendedErrorCode().map_err(|error| error.message().to_string())?;
    if code.is_ok() {
        Ok(())
    } else {
        Err(result
            .ErrorText()
            .map(|text| text.to_string_lossy())
            .unwrap_or_else(|_| code.message()))
    }
}

pub fn is_installed(app: &App) -> bool {
    app.id.strip_prefix("store:").is_some_and(|name| {
        PackageManager::new()
            .and_then(|manager| {
                manager.FindPackageByUserSecurityIdPackageFullName(
                    &HSTRING::new(),
                    &HSTRING::from(name),
                )
            })
            .is_ok()
    })
}
