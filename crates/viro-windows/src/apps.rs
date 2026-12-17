//! Finds and removes the Store apps on VIRO's list.

use viro_core::apps::{APPS, InstalledApp, find};
use viro_core::error::{Result, ViroError};
use windows::ApplicationModel::Package;
use windows::Management::Deployment::PackageManager;
use windows::core::HSTRING;

use crate::Context;
use crate::com::Apartment;

const LIST: &str = "list the installed apps";
const REMOVE: &str = "remove the app";

pub fn installed() -> Result<Vec<InstalledApp>> {
    let _com = Apartment::multi();
    let manager = PackageManager::new().context(LIST)?;
    let mut found = Vec::new();
    for app in APPS {
        if let Some(package) = package(&manager, app.family)? {
            let version = package
                .Id()
                .and_then(|id| id.Version())
                .map(|version| format!("{}.{}.{}", version.Major, version.Minor, version.Build))
                .unwrap_or_default();
            found.push(InstalledApp { app, version });
        }
    }
    Ok(found)
}

/// Removes an app for the current user. Windows removes the files when no other
/// account uses it.
pub fn remove(family: &str) -> Result<()> {
    let app = find(family).ok_or_else(|| ViroError::Unknown { id: family.into() })?;
    let _com = Apartment::multi();
    let manager = PackageManager::new().context(REMOVE)?;
    let Some(package) = package(&manager, app.family)? else {
        return Ok(());
    };
    let name = package.Id().and_then(|id| id.FullName()).context(REMOVE)?;
    let result = manager
        .RemovePackageAsync(&name)
        .and_then(|removal| removal.join())
        .context(REMOVE)?;
    let error = result.ExtendedErrorCode().context(REMOVE)?;
    error.ok().context(REMOVE)?;
    if self::package(&manager, app.family)?.is_some() {
        return Err(ViroError::Unsupported {
            reason: format!("Windows kept {}", app.title),
        });
    }
    Ok(())
}

/// The name an app shows to people, or `None` when it is not installed.
pub fn display_name(family: &str) -> Option<String> {
    let _com = Apartment::multi();
    let manager = PackageManager::new().ok()?;
    let package = package(&manager, family).ok()??;
    let name = package.DisplayName().ok()?.to_string();
    (!name.is_empty()).then_some(name)
}

fn package(manager: &PackageManager, family: &str) -> Result<Option<Package>> {
    // An empty name means the current user.
    let packages = manager
        .FindPackagesByUserSecurityIdPackageFamilyName(&HSTRING::new(), &HSTRING::from(family))
        .context(LIST)?;
    Ok(packages.into_iter().next())
}

/// The Store page of an app from the list, to get it back.
pub fn open_store_page(family: &str) -> Result<()> {
    let app = find(family).ok_or_else(|| ViroError::Unknown { id: family.into() })?;
    crate::shell::open_address(&format!("ms-windows-store://pdp/?PFN={}", app.family))
}
