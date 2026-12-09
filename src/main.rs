#![deny(unsafe_op_in_unsafe_fn)]

mod power;

use std::cell::RefCell;
use std::fs::{File, OpenOptions};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{DefinedClass, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAlert, NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate,
    NSApplicationTerminateReply, NSImage, NSMenu, NSMenuDelegate, NSMenuItem, NSStatusBar,
    NSStatusItem, NSVariableStatusItemLength,
};
use objc2_foundation::{
    MainThreadMarker, NSObject, NSObjectProtocol, NSString, NSTimer, ns_string,
};

struct State {
    status: Retained<NSStatusItem>,
    lid_item: Retained<NSMenuItem>,
    coffee_item: Retained<NSMenuItem>,
    quit_item: Retained<NSMenuItem>,
    lid: Result<bool, String>,
    coffee: power::Coffee,
    pending: Option<Receiver<Result<power::LidChange, String>>>,
    timer: Option<Retained<NSTimer>>,
}

#[derive(Default)]
struct Ivars {
    state: RefCell<Option<State>>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements. AppKit lives on the main thread.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    struct Controller;

    unsafe impl NSObjectProtocol for Controller {}

    unsafe impl NSMenuDelegate for Controller {
        #[unsafe(method(menuWillOpen:))]
        fn menu_will_open(&self, _menu: &NSMenu) {
            if let Some(state) = self.ivars().state.borrow_mut().as_mut()
                && state.pending.is_none()
            {
                state.lid = power::lid_state();
            }
            self.refresh();
        }
    }

    unsafe impl NSApplicationDelegate for Controller {
        #[unsafe(method(applicationShouldTerminate:))]
        fn should_terminate(&self, _app: &NSApplication) -> NSApplicationTerminateReply {
            let result = {
                let mut slot = self.ivars().state.borrow_mut();
                let state = slot.as_mut().unwrap();
                if state.pending.is_some() {
                    return NSApplicationTerminateReply::TerminateCancel;
                }
                state.coffee.stop()
            };
            if let Err(error) = result {
                self.show_error(&error);
                return NSApplicationTerminateReply::TerminateCancel;
            }
            NSApplicationTerminateReply::TerminateNow
        }
    }

    impl Controller {
        #[unsafe(method(toggleLid:))]
        fn toggle_lid(&self, _sender: &NSMenuItem) {
            let mut slot = self.ivars().state.borrow_mut();
            let state = slot.as_mut().unwrap();
            if state.pending.is_some() { return; }
            // Re-read immediately before toggling, including changes made outside the app.
            let actual = match power::lid_state() {
                Ok(value) => value,
                Err(error) => {
                    state.lid = Err(error.clone());
                    drop(slot);
                    self.refresh();
                    self.show_error(&error);
                    return;
                }
            };
            let (tx, rx) = mpsc::channel();
            state.pending = Some(rx);
            std::thread::spawn(move || { let _ = tx.send(power::set_lid_state(!actual)); });
            // This timer exists only while the administrator prompt is pending.
            // SAFETY: The target and selector match the method below and remain alive.
            state.timer = Some(unsafe {
                NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                    0.15, self, sel!(pollAuthorization:), None, true,
                )
            });
            drop(slot);
            self.refresh();
        }

        #[unsafe(method(pollAuthorization:))]
        fn poll_authorization(&self, _timer: &NSTimer) {
            let mut slot = self.ivars().state.borrow_mut();
            let state = slot.as_mut().unwrap();
            let Some(receiver) = state.pending.as_ref() else { return; };
            let result = match receiver.try_recv() {
                Ok(value) => value,
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => Err("The authorization request ended unexpectedly. Try again.".into()),
            };
            state.pending.take();
            if let Some(timer) = state.timer.take() { timer.invalidate(); }
            state.lid = power::lid_state();
            drop(slot);
            self.refresh();
            if let Err(error) = result { self.show_error(&error); }
        }

        #[unsafe(method(toggleCoffee:))]
        fn toggle_coffee(&self, _sender: &NSMenuItem) {
            let result = {
                let mut slot = self.ivars().state.borrow_mut();
                let state = slot.as_mut().unwrap();
                if state.coffee.is_running() { state.coffee.stop() } else { state.coffee.start() }
            };
            self.refresh();
            if let Err(error) = result { self.show_error(&error); }
        }

        #[unsafe(method(quit:))]
        fn quit(&self, _sender: &NSMenuItem) {
            NSApplication::sharedApplication(self.mtm()).terminate(None);
        }
    }
);

impl Controller {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        // SAFETY: Correct NSObject initializer signature.
        unsafe { msg_send![super(this), init] }
    }

    fn item(
        &self,
        title: &str,
        action: Option<objc2::runtime::Sel>,
        key: &str,
    ) -> Retained<NSMenuItem> {
        // SAFETY: Action selectors are defined on this controller with a menu-item sender.
        unsafe {
            let item = NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(self.mtm()),
                &NSString::from_str(title),
                action,
                &NSString::from_str(key),
            );
            item.setTarget(Some(self));
            item.setEnabled(action.is_some());
            item
        }
    }

    fn setup(&self) {
        let mtm = self.mtm();
        let menu = NSMenu::new(mtm);
        menu.setAutoenablesItems(false);
        menu.setDelegate(Some(ProtocolObject::from_ref(self)));
        menu.addItem(&NSMenuItem::sectionHeaderWithTitle(
            ns_string!("Lid & Coffee"),
            mtm,
        ));

        let lid_item = self.item("Keep awake with lid closed", Some(sel!(toggleLid:)), "");
        lid_item.setToolTip(Some(ns_string!("Disables system sleep on battery and power, including lid-close sleep. Requires administrator approval.")));
        menu.addItem(&lid_item);
        let coffee_item = self.item("Caffeinate", Some(sel!(toggleCoffee:)), "");
        coffee_item.setToolTip(Some(ns_string!("Keeps the display, disks and idle system awake. System-sleep assertion applies on AC power. Stops when this app quits.")));
        menu.addItem(&coffee_item);
        menu.addItem(&NSMenuItem::separatorItem(mtm));
        menu.addItem(&self.item("Lid setting persists after quit", None, ""));
        let quit_item = self.item("Quit Lid & Coffee", Some(sel!(quit:)), "q");
        menu.addItem(&quit_item);

        let status =
            NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
        status.setMenu(Some(&menu));
        *self.ivars().state.borrow_mut() = Some(State {
            status,
            lid_item,
            coffee_item,
            quit_item,
            lid: power::lid_state(),
            coffee: power::Coffee::default(),
            pending: None,
            timer: None,
        });
        self.refresh();
    }

    fn refresh(&self) {
        let mut slot = self.ivars().state.borrow_mut();
        let state = slot.as_mut().unwrap();
        let busy = state.pending.is_some();
        let lid_on = matches!(state.lid, Ok(true));
        let coffee_on = state.coffee.is_running();
        state.lid_item.setTitle(&NSString::from_str(if busy {
            "Waiting for administrator approval…"
        } else if state.lid.is_err() {
            "Lid setting unavailable — reopen to retry"
        } else {
            "Keep awake with lid closed"
        }));
        state.lid_item.setState(if lid_on { 1 } else { 0 });
        state.lid_item.setEnabled(!busy && state.lid.is_ok());
        state.coffee_item.setState(if coffee_on { 1 } else { 0 });
        state.quit_item.setEnabled(!busy);

        if let Some(button) = state.status.button(self.mtm()) {
            let name = if lid_on || coffee_on {
                "cup.and.saucer.fill"
            } else {
                "cup.and.saucer"
            };
            if let Some(image) = NSImage::imageWithSystemSymbolName_accessibilityDescription(
                &NSString::from_str(name),
                Some(ns_string!("Lid & Coffee")),
            ) {
                image.setTemplate(true);
                button.setImage(Some(&image));
            } else {
                button.setTitle(ns_string!("L&C"));
            }
            let lid_label = match &state.lid {
                Ok(true) => "on",
                Ok(false) => "off",
                Err(_) => "unavailable",
            };
            button.setToolTip(Some(&NSString::from_str(&format!(
                "Lid & Coffee\nKeep awake with lid closed: {lid_label}\nCaffeinate: {}",
                if coffee_on { "on" } else { "off" },
            ))));
        }
    }

    fn show_error(&self, message: &str) {
        let app = NSApplication::sharedApplication(self.mtm());
        #[allow(deprecated)]
        app.activateIgnoringOtherApps(true);
        let alert = NSAlert::new(self.mtm());
        alert.setMessageText(ns_string!("Lid & Coffee"));
        alert.setInformativeText(&NSString::from_str(message));
        alert.addButtonWithTitle(ns_string!("OK"));
        alert.runModal();
    }
}

fn instance_lock() -> Result<File, String> {
    let home = std::env::var_os("HOME").ok_or("HOME is unavailable")?;
    let directory = std::path::PathBuf::from(home).join("Library/Caches/io.github.chordlini.lid-and-coffee");
    std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(directory.join("instance.lock"))
        .map_err(|e| e.to_string())?;
    file.try_lock()
        .map_err(|_| "Lid & Coffee is already running.".to_owned())?;
    Ok(file)
}

fn main() {
    if std::env::args().any(|arg| arg == "--check") {
        match power::lid_state() {
            Ok(disabled) => println!(
                "Keep awake with lid closed: {}",
                if disabled { "on" } else { "off" }
            ),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return;
    }
    let _lock = match instance_lock() {
        Ok(lock) => lock,
        Err(error) => {
            eprintln!("{error}");
            return;
        }
    };
    let mtm = MainThreadMarker::new().expect("AppKit must start on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let controller = Controller::new(mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*controller)));
    controller.setup();
    app.run();
}
