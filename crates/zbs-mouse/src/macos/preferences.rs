//! Preserve the installed app's preferences and the user's login choice.
use anyhow::{Result, ensure};
use objc2_foundation::{NSBundle, NSLocale, NSString, NSUserDefaults, ns_string};
use objc2_service_management::{SMAppService, SMAppServiceStatus as Status};
use std::path::Path;

pub fn language() -> String {
    NSUserDefaults::standardUserDefaults()
        .stringForKey(ns_string!("language"))
        .map_or_else(|| "auto".into(), |s| s.to_string())
}

pub fn system_language() -> String {
    NSLocale::preferredLanguages()
        .firstObject()
        .map_or_else(|| "en".into(), |s| s.to_string())
}

pub fn set_language(value: &str) {
    // SAFETY: NSString is a property-list value. Defaults copies it.
    unsafe {
        NSUserDefaults::standardUserDefaults()
            .setObject_forKey(Some(&NSString::from_str(value)), ns_string!("language"));
    }
}

pub fn menu_visible() -> bool {
    let defaults = NSUserDefaults::standardUserDefaults();
    let key = ns_string!("showMenuBarIcon");
    defaults.objectForKey(key).is_none() || defaults.boolForKey(key)
}

pub fn set_menu_visible(value: bool) {
    NSUserDefaults::standardUserDefaults().setBool_forKey(value, ns_string!("showMenuBarIcon"));
}

fn applications(path: &Path, home: &Path) -> bool {
    path.parent()
        .is_some_and(|dir| dir == Path::new("/Applications") || dir == home.join("Applications"))
}

pub fn installed() -> bool {
    super::release_identity()
        && std::env::var_os("HOME").is_some_and(|home| {
            applications(
                Path::new(&NSBundle::mainBundle().bundlePath().to_string()),
                Path::new(&home),
            )
        })
}

pub fn login_status() -> Status {
    if !installed() {
        return Status::NotFound;
    }
    // SAFETY: SMAppService operates on the main bundle of this process.
    unsafe { SMAppService::mainAppService().status() }
}

pub fn initialize_login(has_config: bool) -> Result<()> {
    if !super::release_identity() {
        return Ok(());
    }
    let defaults = NSUserDefaults::standardUserDefaults();
    let key = ns_string!("loginItemInitialized");
    if defaults.objectForKey(key).is_none() {
        defaults.setBool_forKey(has_config, key);
    }
    if !defaults.boolForKey(key) && installed() {
        // Preserve opt-outs even on failure or a previously registered copy.
        defaults.setBool_forKey(true, key);
        if login_status() == Status::NotRegistered {
            set_login(true)?;
        }
    }
    Ok(())
}

pub fn set_login(enable: bool) -> Result<()> {
    ensure!(
        installed(),
        "Open ZBS Mouse from Applications to manage Open at login."
    );
    NSUserDefaults::standardUserDefaults().setBool_forKey(true, ns_string!("loginItemInitialized"));
    // SAFETY: mainAppService refers only to the running installed application.
    unsafe {
        let service = SMAppService::mainAppService();
        if enable && service.status() == Status::RequiresApproval {
            SMAppService::openSystemSettingsLoginItems();
            return Ok(());
        }
        let result = if enable {
            service.registerAndReturnError()
        } else {
            service.unregisterAndReturnError()
        };
        ensure!(
            result.is_ok(),
            "Could not change Open at login. Check Login Items in System Settings."
        );
        if service.status() == Status::RequiresApproval {
            SMAppService::openSystemSettingsLoginItems();
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_directly_installed_bundles_manage_login() {
        let home = Path::new("/Users/example");
        for path in [
            "/Applications/ZBS Mouse.app",
            "/Users/example/Applications/ZBS Mouse.app",
        ] {
            assert!(applications(Path::new(path), home));
        }
        for path in [
            "/Volumes/ZBS Mouse/ZBS Mouse.app",
            "/Users/example/Downloads/ZBS Mouse.app",
            "/tmp/.build/ZBS Mouse.app",
            "/Applications/Utilities/ZBS Mouse.app",
        ] {
            assert!(!applications(Path::new(path), home));
        }
        assert!(!installed());
    }
}
