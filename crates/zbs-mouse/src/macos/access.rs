//! Permission checks use the public Accessibility API. Newer macOS versions
//! can restrict control to individual applications.
use objc2_core_foundation::{CFBoolean, CFDictionary, CFString, CFType};
use objc2_core_graphics::CGPreflightPostEventAccess;
use std::ffi::CStr;
use zbs_core::COMMON;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrustedWithOptions(options: &CFDictionary) -> u8;
    fn AXIsProcessTrusted() -> u8;
}

fn option_key(name: &CStr) -> Option<&'static CFString> {
    // SAFETY: Both callers pass names of exported CFStringRef constants from
    // ApplicationServices, which stays linked for the lifetime of the process.
    unsafe {
        let symbol = libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr()).cast::<*const CFString>();
        symbol.as_ref()?.as_ref()
    }
}

pub fn scoped() -> bool {
    objc2::available!(macos = 27.3)
}

pub fn allowed(bundle: &str, prompt: bool) -> bool {
    if bundle.is_empty() || bundle == COMMON {
        return false;
    }
    if !scoped() {
        // SAFETY: read-only trust query without arguments.
        return unsafe { AXIsProcessTrusted() != 0 };
    }
    let Some(key) = option_key(c"kAXTrustedCheckOptionTargetBundleIdentifier") else {
        return false;
    };
    let bundle = CFString::from_str(bundle);
    let mut keys = vec![key];
    let mut values: Vec<&CFType> = vec![&bundle];
    if prompt && let Some(prompt_key) = option_key(c"kAXTrustedCheckOptionPrompt") {
        keys.push(prompt_key);
        values.push(CFBoolean::new(true));
    }
    let options = CFDictionary::<CFString, CFType>::from_slices(&keys, &values);
    // SAFETY: values are retained by this dictionary throughout the synchronous query.
    unsafe { AXIsProcessTrustedWithOptions(options.as_ref()) != 0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Issue {
    Target,
    Shortcuts,
    Tap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    ProcessTap,
    PostEvents,
}

pub fn can_post() -> bool {
    CGPreflightPostEventAccess()
}

pub fn route(bundle: &str) -> Result<Route, Issue> {
    if !allowed(bundle, false) {
        return Err(Issue::Target);
    }
    if can_post() {
        return Ok(Route::PostEvents);
    }
    if scoped() {
        Ok(Route::ProcessTap)
    } else {
        Err(Issue::Shortcuts)
    }
}

#[cfg(feature = "ui")]
pub fn open_settings() {
    use objc2_app_kit::NSWorkspace;
    use objc2_foundation::{NSString, NSURL};
    let url = if scoped() {
        "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension"
    } else {
        "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
    };
    if let Some(url) = NSURL::URLWithString(&NSString::from_str(url)) {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_wildcard_is_never_an_authorization_target() {
        assert!(!allowed(COMMON, false));
        assert!(!allowed("", false));
        if scoped() {
            assert!(option_key(c"kAXTrustedCheckOptionTargetBundleIdentifier").is_some());
        }
    }
}
