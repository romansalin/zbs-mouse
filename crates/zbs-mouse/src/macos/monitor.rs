//! Wake up on focus and registry changes. The local button monitor only sees
//! events being dispatched to this application's key window.
use super::input::{self, Input};
use block2::RcBlock;
use objc2::{
    MainThreadMarker,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
};
use objc2_app_kit::{
    NSEvent, NSEventMask, NSWorkspace, NSWorkspaceDidActivateApplicationNotification,
    NSWorkspaceDidWakeNotification,
};
use objc2_core_foundation::{CFRunLoop, kCFRunLoopCommonModes};
use objc2_foundation::{NSNotification, NSObjectProtocol, NSOperationQueue};
use objc2_io_kit::{
    IOIteratorNext, IONotificationPort, IONotificationPortRef, IOObjectRelease,
    IOServiceAddMatchingNotification, IOServiceMatching, kIOFirstMatchNotification,
    kIOMainPortDefault, kIOTerminatedNotification,
};
use std::{
    ffi::c_void,
    ptr::{self, NonNull},
    sync::atomic::{AtomicBool, Ordering},
};

static RESCAN: AtomicBool = AtomicBool::new(false);
static FOCUS: AtomicBool = AtomicBool::new(false);

unsafe extern "C-unwind" fn changed(_: *mut c_void, iterator: u32) {
    drain(iterator);
    RESCAN.store(true, Ordering::Relaxed);
}

fn drain(iterator: u32) {
    loop {
        let service = IOIteratorNext(iterator);
        if service == 0 {
            break;
        }
        IOObjectRelease(service);
    }
}

struct Watcher {
    port: IONotificationPortRef,
    iterators: Vec<u32>,
}

impl Watcher {
    fn new() -> Option<Self> {
        // SAFETY: IOKit exports an immutable default port constant.
        let port = IONotificationPort::create(unsafe { kIOMainPortDefault });
        if port.is_null() {
            return None;
        }
        let mut watcher = Self {
            port,
            iterators: vec![],
        };
        // SAFETY: watcher owns the port and all successfully registered
        // iterators. IOKit consumes each matching dictionary. Callbacks have
        // no context pointer and run exclusively on the main run loop.
        unsafe {
            let source = IONotificationPort::run_loop_source(port)?;
            CFRunLoop::main()?.add_source(Some(&source), kCFRunLoopCommonModes);
            for kind in [kIOFirstMatchNotification, kIOTerminatedNotification] {
                let mut it = 0;
                let matches = IOServiceMatching(c"IOHIDDevice".as_ptr())?;
                if IOServiceAddMatchingNotification(
                    port,
                    kind.as_ptr().cast_mut().cast(),
                    Some((&*matches).into()),
                    Some(changed),
                    ptr::null_mut(),
                    &mut it,
                ) != 0
                    || it == 0
                {
                    return None;
                }
                watcher.iterators.push(it);
                drain(it);
            }
        }
        Some(watcher)
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        for it in self.iterators.drain(..) {
            IOObjectRelease(it);
        }
        // SAFETY: stored only after successful creation, destroyed once.
        unsafe { IONotificationPort::destroy(self.port) }
    }
}

pub struct Monitor {
    watcher: Option<Watcher>,
    observers: Vec<Retained<ProtocolObject<dyn NSObjectProtocol>>>,
    local: Option<Retained<AnyObject>>,
}

impl Monitor {
    pub fn new(main: MainThreadMarker, detect: impl Fn(u64, Input) + 'static) -> Self {
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        let mut observers = vec![];
        // SAFETY: both system notifications are delivered on the main queue.
        // The blocks only set atomic flags and are removed by Drop.
        unsafe {
            for (name, wake) in [
                (NSWorkspaceDidActivateApplicationNotification, false),
                (NSWorkspaceDidWakeNotification, true),
            ] {
                let block = RcBlock::new(move |_: NonNull<NSNotification>| {
                    FOCUS.store(true, Ordering::Relaxed);
                    if wake {
                        RESCAN.store(true, Ordering::Relaxed);
                    }
                });
                observers.push(center.addObserverForName_object_queue_usingBlock(
                    Some(name),
                    None,
                    Some(&NSOperationQueue::mainQueue()),
                    &block,
                ));
            }
        }
        let handler = RcBlock::new(move |ptr: NonNull<NSEvent>| {
            // SAFETY: NSEvent is borrowed for the synchronous local callback.
            let event = unsafe { ptr.as_ref() };
            if event.window(main).is_some_and(|w| {
                w.isKeyWindow()
                    && w.attachedSheet().is_none()
                    && w.title().to_string() == "ZBS Mouse"
            }) && let Some(event) = event.CGEvent()
                && let Some(sender) = input::sender(&event)
                && let Some(input) = Input::decode(&event, false)
            {
                detect(sender, input);
            }
            ptr.as_ptr()
        });
        // SAFETY: AppKit copies the block and invokes it only on the main
        // thread. It always returns the unchanged original event.
        let local = unsafe {
            NSEvent::addLocalMonitorForEventsMatchingMask_handler(
                NSEventMask::OtherMouseDown | NSEventMask::ScrollWheel,
                &handler,
            )
        };
        Self {
            watcher: Watcher::new(),
            observers,
            local,
        }
    }

    pub fn focus_changed(&self) -> bool {
        FOCUS.swap(false, Ordering::Relaxed)
    }
    pub fn needs_scan(&self, periodic: bool) -> bool {
        RESCAN.swap(false, Ordering::Relaxed) || (periodic && self.watcher.is_none())
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        // SAFETY: these opaque tokens were registered by this instance above.
        unsafe {
            for observer in &self.observers {
                center.removeObserver((**observer).as_ref());
            }
            if let Some(local) = &self.local {
                NSEvent::removeMonitor(local);
            }
        }
    }
}
