//! A status item and reopen handler keep the app reachable with all windows closed.
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained, sel,
};
use objc2_app_kit::{
    NSApplication, NSImage, NSMenu, NSMenuItem, NSSquareStatusItemLength, NSStatusBar, NSStatusItem,
};
use objc2_foundation::{
    NSAppleEventDescriptor, NSAppleEventManager, NSObject, NSString, ns_string,
};
use std::{
    cell::Cell,
    sync::mpsc::{self, Receiver, Sender},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Profiles,
    Pause,
    Settings,
    Check,
    About,
    Issue,
    Quit,
}

const ITEMS: [Command; 7] = [
    Command::Profiles,
    Command::Pause,
    Command::Settings,
    Command::Check,
    Command::About,
    Command::Issue,
    Command::Quit,
];
const APPLICATION: u32 = u32::from_be_bytes(*b"aevt");
const OPEN: u32 = u32::from_be_bytes(*b"oapp");
const REOPEN: u32 = u32::from_be_bytes(*b"rapp");
const LOGIN: u32 = u32::from_be_bytes(*b"lgit");
const PROPERTY: u32 = u32::from_be_bytes(*b"prdt");

struct Handlers {
    tx: Sender<Command>,
    login: Cell<bool>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements. Both menu actions
    // and Apple-event handlers execute on the main thread.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Handlers]
    struct Target;

    impl Target {
        #[unsafe(method(menuAction:))]
        fn clicked(&self,item:&NSMenuItem) {
            if let Some(&command)=ITEMS.get(item.tag() as usize) {
                let _=self.ivars().tx.send(command);
            }
        }

        #[unsafe(method(open:withReply:))]
        fn open(&self, event:&NSAppleEventDescriptor, _reply:Option<&NSAppleEventDescriptor>) {
            if event.eventID()==OPEN {
                self.ivars().login.set(event.paramDescriptorForKeyword(LOGIN).is_some() ||
                    event.paramDescriptorForKeyword(PROPERTY).is_some_and(|arg|arg.enumCodeValue()==LOGIN));
            } else if event.eventID()==REOPEN {
                let _=self.ivars().tx.send(Command::Profiles);
            }
        }
    }
);

pub struct Menu {
    item: Retained<NSStatusItem>,
    target: Retained<Target>,
    commands: Receiver<Command>,
}

impl Menu {
    pub fn new(main: MainThreadMarker) -> Self {
        let (tx, commands) = mpsc::channel();
        let target = Target::alloc(main).set_ivars(Handlers {
            tx,
            login: Cell::new(false),
        });
        // SAFETY: inherited NSObject initializer and handlers with the signatures above.
        let target: Retained<Target> = unsafe { msg_send![super(target), init] };
        let manager = NSAppleEventManager::sharedAppleEventManager();
        for event in [OPEN, REOPEN] {
            // SAFETY: target outlives registration, removed in Drop.
            unsafe {
                manager.setEventHandler_andSelector_forEventClass_andEventID(
                    &target,
                    sel!(open:withReply:),
                    APPLICATION,
                    event,
                );
            }
        }
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSSquareStatusItemLength);
        Self {
            item,
            target,
            commands,
        }
    }

    pub fn login_launch(&self) -> bool {
        self.target.ivars().login.get()
    }
    pub fn next(&self) -> Option<Command> {
        self.commands.try_recv().ok()
    }

    pub fn configure(
        &self,
        visible: bool,
        paused: bool,
        updates: bool,
        label: impl Fn(&str) -> String,
    ) {
        let main = self.target.mtm();
        self.item.setVisible(visible);
        if let Some(button) = self.item.button(main) {
            let symbol = if paused {
                ns_string!("pause.circle")
            } else {
                ns_string!("computermouse")
            };
            let icon = (!paused)
                .then(|| NSImage::imageNamed(ns_string!("MouseMenuTemplate")))
                .flatten()
                .or_else(|| {
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        symbol,
                        Some(ns_string!("ZBS Mouse")),
                    )
                });
            if let Some(icon) = icon {
                icon.setTemplate(true);
                button.setImage(Some(&icon));
                button.setToolTip(Some(ns_string!("ZBS Mouse")));
            }
        }
        let menu = NSMenu::new(main);
        menu.setAutoenablesItems(false);
        for (index, command) in ITEMS.into_iter().enumerate() {
            if matches!(command, Command::Settings | Command::Quit) {
                menu.addItem(&NSMenuItem::separatorItem(main));
            }
            let (title, key) = match command {
                Command::Profiles => ("Mouse profiles…", ""),
                Command::Pause => (if paused { "Resume" } else { "Pause mappings" }, ""),
                Command::Settings => ("Settings…", ","),
                Command::Check if !updates => continue,
                Command::Check => ("Check for Updates…", ""),
                Command::About => ("About ZBS Mouse", ""),
                Command::Issue => ("Report an issue…", ""),
                Command::Quit => ("Quit ZBS Mouse", "q"),
            };
            // SAFETY: the target implements menuAction: and lives as long as the item.
            unsafe {
                let button = NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(main),
                    &NSString::from_str(&label(title)),
                    Some(sel!(menuAction:)),
                    &NSString::from_str(key),
                );
                button.setTarget(Some(&self.target));
                button.setTag(index as isize);
                menu.addItem(&button);
            }
        }
        self.item.setMenu(Some(&menu));
    }
}

impl Drop for Menu {
    fn drop(&mut self) {
        NSStatusBar::systemStatusBar().removeStatusItem(&self.item);
        let manager = NSAppleEventManager::sharedAppleEventManager();
        for event in [OPEN, REOPEN] {
            manager.removeEventHandlerForEventClass_andEventID(APPLICATION, event);
        }
    }
}

pub fn activate(main: MainThreadMarker) {
    NSApplication::sharedApplication(main).activate();
}
