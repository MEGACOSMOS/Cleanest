//! The Windows App Runtime, which draws the windows of Cleanest.

use super::process::Tree;
use crate::command::Command;
use std::path::PathBuf;
use std::time::Duration;
use windows::ApplicationModel::Package;
use windows::Management::Deployment::{PackageManager, PackageTypes};
use windows::System::ProcessorArchitecture;
use windows::core::{HSTRING, Result};

pub const DOWNLOAD: &str = "https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads";

const FAMILY: &str = "Microsoft.WindowsAppRuntime.2_8wekyb3d8bbwe";
/// The oldest one that `windows-reactor` works with.
const MINIMUM: (u16, u16, u16) = (2, 6, 4);
const WINGET_FAMILY: &str = "Microsoft.DesktopAppInstaller_8wekyb3d8bbwe";
const WINGET_ID: &str = "Microsoft.WindowsAppRuntime.2";

/// Packages of the current user.
fn packages(family: &str, types: PackageTypes) -> Result<Vec<Package>> {
    Ok(PackageManager::new()?
        .FindPackagesByUserSecurityIdPackageFamilyNameWithPackageTypes(
            &HSTRING::new(),
            &HSTRING::from(family),
            types,
        )?
        .into_iter()
        .collect())
}

pub fn is_installed() -> bool {
    let fits = |package: &Package| -> Result<bool> {
        let id = package.Id()?;
        let version = id.Version()?;
        Ok(id.Architecture()? == ProcessorArchitecture::X64
            && (version.Major, version.Minor, version.Build) >= MINIMUM)
    };
    packages(FAMILY, PackageTypes::Framework)
        .unwrap_or_default()
        .iter()
        .any(|package| fits(package).unwrap_or(false))
}

/// WinGet, from its own folder. The one that `PATH` leads to can be replaced by any program of the
/// user, and this may run as administrator.
fn winget() -> Option<PathBuf> {
    packages(WINGET_FAMILY, PackageTypes::Main)
        .ok()?
        .iter()
        .filter_map(|package| package.InstalledPath().ok())
        .map(|folder| PathBuf::from(folder.to_string_lossy()).join("winget.exe"))
        .find(|program| program.is_file())
}

/// Installs the runtime from Microsoft with WinGet, which shows its progress in a console unless
/// it is `hidden`. Returns whether the runtime is there afterwards.
pub fn install(hidden: bool) -> bool {
    let Some(winget) = winget() else {
        return false;
    };
    let args = format!(
        "install --id {WINGET_ID} --exact --source winget --silent \
         --accept-package-agreements --accept-source-agreements"
    );
    if let Ok(tree) = Tree::spawn(&Command::new(winget, args), hidden) {
        while tree.wait(Duration::from_millis(500)).is_none() {}
    }
    is_installed()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_packages_of_this_computer() {
        println!("runtime: {}, winget: {:?}", is_installed(), winget());
        // Neither has to be there, but looking for them must not fail.
        packages(FAMILY, PackageTypes::Framework).unwrap();
        packages("No.Such.Package_8wekyb3d8bbwe", PackageTypes::Main).unwrap();
    }
}
