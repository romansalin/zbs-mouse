//! Rust owns the updater for the lifetime of the process. Sparkle supplies
//! its native confirmation, progress and restart dialogs.
use anyhow::{Context, Result, ensure};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
    runtime::AnyObject,
};
use objc2_foundation::{NSBundle, NSError, NSNumber, NSObject, NSString, ns_string};

define_class!(
    // SAFETY: NSObject has no subclassing requirements. Sparkle calls its
    // updater delegate synchronously on the main thread.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Retained<AnyObject>]
    struct UpdateDelegate;

    impl UpdateDelegate {
        #[unsafe(method_id(bestValidUpdateInAppcast:forUpdater:))]
        fn choose(&self, feed: &AnyObject, _updater: &AnyObject) -> Option<Retained<AnyObject>> {
            // SAFETY: SUAppcast exposes an NSInteger enum. Only Succeeded (1)
            // permits Sparkle's normal selection. Reject skipped and fallback feeds.
            let status: isize = unsafe { msg_send![feed, signingValidationStatus] };
            (status != 1).then(|| self.ivars().clone())
        }

        #[unsafe(method(updater:shouldDownloadReleaseNotesForUpdate:))]
        fn allow_release_notes(&self, _updater: &AnyObject, _item: &AnyObject) -> bool {
            false
        }
    }
);

pub fn supported() -> bool {
    let main = NSBundle::mainBundle();
    super::release_identity()
        && main
            .objectForInfoDictionaryKey(ns_string!("ZBSReleaseBuild"))
            .and_then(|n| n.downcast::<NSNumber>().ok())
            .is_some_and(|n| n.boolValue())
}

pub struct Updates {
    updater: Retained<AnyObject>,
    _controller: Retained<AnyObject>,
    _delegate: Retained<UpdateDelegate>,
}

impl Updates {
    pub fn start(main: MainThreadMarker) -> Result<Self> {
        ensure!(supported(), "Updates require a tagged release");
        let path = NSBundle::mainBundle()
            .privateFrameworksURL()
            .and_then(|url| url.URLByAppendingPathComponent(ns_string!("Sparkle.framework")))
            .context("Missing Frameworks directory")?;
        let framework = NSBundle::bundleWithURL(&path).context("Missing Sparkle framework")?;
        // SAFETY: only the signed framework inside this bundle is loaded. The
        // selectors and argument types below match Sparkle 2.11's public headers.
        unsafe {
            framework
                .loadAndReturnError()
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            let class = framework
                .classNamed(ns_string!("SPUStandardUpdaterController"))
                .context("Sparkle updater unavailable")?;
            let item = framework
                .classNamed(ns_string!("SUAppcastItem"))
                .context("Missing Sparkle item class")?;
            let empty: Retained<AnyObject> = msg_send![item, emptyAppcastItem];
            let delegate = UpdateDelegate::alloc(main).set_ivars(empty);
            let delegate: Retained<UpdateDelegate> = msg_send![super(delegate), init];
            let controller: objc2::rc::Allocated<AnyObject> = msg_send![class, alloc];
            let controller: Retained<AnyObject> = msg_send![controller,
                initWithStartingUpdater: false,
                updaterDelegate: &*delegate,
                userDriverDelegate: Option::<&AnyObject>::None
            ];
            let updater: Retained<AnyObject> = msg_send![&*controller, updater];
            let mut error: Option<Retained<NSError>> = None;
            let started: bool = msg_send![&*updater,startUpdater: &mut error];
            ensure!(started, "Could not start Sparkle: {error:?}");
            Ok(Self {
                updater,
                _controller: controller,
                _delegate: delegate,
            })
        }
    }

    pub fn automatic(&self) -> bool {
        // SAFETY: SPUUpdater.automaticallyChecksForUpdates is a BOOL property.
        unsafe { msg_send![&*self.updater, automaticallyChecksForUpdates] }
    }

    pub fn set_automatic(&self, enabled: bool) {
        // SAFETY: this is the setter for the BOOL property above.
        unsafe {
            let _: () = msg_send![&*self.updater,setAutomaticallyChecksForUpdates:enabled];
        }
    }

    pub fn check(&self) {
        // SAFETY: SPUUpdater.checkForUpdates has no parameters and returns void.
        unsafe {
            let _: () = msg_send![&*self.updater, checkForUpdates];
        }
    }
}

pub fn version(local: &str) -> String {
    let value = |key: &NSString| {
        NSBundle::mainBundle()
            .objectForInfoDictionaryKey(key)
            .and_then(|v| v.downcast::<NSString>().ok())
            .map(|s| s.to_string())
    };
    if supported() {
        value(ns_string!("CFBundleVersion")).unwrap_or_else(|| local.into())
    } else {
        value(ns_string!("ZBSBuildRevision"))
            .map_or_else(|| local.into(), |rev| format!("{local} · {rev}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unpackaged_binary_cannot_start_sparkle() {
        assert!(!supported());
    }

    #[test]
    fn pinned_comparator_orders_prereleases() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let Some(dir) = std::env::var_os("ZBS_TEST_SPARKLE") else {
            return;
        };
        let path = root.join(dir).join("Sparkle.framework");
        let bundle = NSBundle::bundleWithPath(&NSString::from_str(path.to_str().unwrap())).unwrap();
        // SAFETY: Scripts/test.sh verifies the vendor distribution before
        // setting ZBS_TEST_SPARKLE. No updater or network session is started.
        unsafe {
            bundle.loadAndReturnError().unwrap();
            let item = bundle.classNamed(ns_string!("SUAppcastItem")).unwrap();
            let _empty: Retained<AnyObject> = msg_send![item, emptyAppcastItem];
            let class = bundle
                .classNamed(ns_string!("SUStandardVersionComparator"))
                .unwrap();
            let comparator: Retained<AnyObject> = msg_send![class, defaultComparator];
            for pair in [
                "0.1.0a1", "0.1.0b1", "0.1.0b2", "0.1.0fc1", "0.1.0", "0.1.1",
            ]
            .windows(2)
            {
                let result: isize = msg_send![&*comparator,compareVersion:&*NSString::from_str(pair[0]),toVersion:&*NSString::from_str(pair[1])];
                assert!(result < 0);
            }
        }
    }
}
