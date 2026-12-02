//! MinuxKey's own menu-bar icon: **VI** when Vietnamese is on, **EN** when off (FR-008).
//!
//! An `NSStatusItem` with a small menu: "Turn Vietnamese Off/On (⌃⇧)", "Settings…" (feature 010)
//! and the version.
//! (The input menu's own icon can't show the mode: macOS won't let an app enable a second input
//! mode for itself, see research.md R5.)
//!
//! The icon shows only while MinuxKey is the selected input source (010): macOS keeps our process
//! running after the user picks another source, and the icon must not suggest MinuxKey is typing.
//! IMK tells each controller when it is activated and deactivated; moving between text fields
//! sends a quick deactivate + activate, so hiding waits [`HIDE_DELAY`] and an activation in
//! between cancels it (no flicker).

use std::cell::{Cell, RefCell};

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Sel};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSImage, NSMenu, NSMenuItem, NSStatusBar, NSStatusItem, NSVariableStatusItemLength,
};
use objc2_foundation::{NSObject, NSObjectNSDelayedPerforming, NSString};

use super::{mode, settings_window};

/// How long after a deactivation the icon is hidden, unless MinuxKey is activated again (seconds).
const HIDE_DELAY: f64 = 0.5;

// `thread_local!` gives each thread its own copy of a value. AppKit objects may only be used on
// the main thread, and only the main thread ever touches this, so no lock is needed.
thread_local! {
    static STATUS: RefCell<Option<Status>> = const { RefCell::new(None) };
    /// Whether some text field currently has MinuxKey active.
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
}

/// The menu-bar item and the object that receives its menu clicks. Both must stay alive.
struct Status {
    item: Retained<NSStatusItem>,
    target: Retained<MenuTarget>,
}

define_class!(
    // SAFETY:
    // - `NSObject` has no subclassing requirements.
    // - `MenuTarget` does not implement `Drop`.
    // - `MainThreadOnly`: it is created and used on the main thread only (menu actions arrive there).
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MinuxKeyMenuTarget"]
    struct MenuTarget;

    impl MenuTarget {
        /// Menu action: the same as ⌃⇧.
        #[unsafe(method(toggleVietnamese:))]
        fn toggle_vietnamese(&self, _sender: Option<&AnyObject>) {
            mode::set_enabled(!mode::is_enabled());
            refresh();
        }

        /// Menu action: open the Settings window (feature 010).
        #[unsafe(method(openSettings:))]
        fn open_settings(&self, _sender: Option<&AnyObject>) {
            // `mtm()`: a `MainThreadOnly` object can only exist on the main thread, so it can
            // hand out the marker that proves it.
            settings_window::show(self.mtm());
        }

        /// Delayed action of [`input_deactivated`]: hide the icon if MinuxKey wasn't activated
        /// again meanwhile. Kept while the Settings window is open (opening it takes focus away
        /// from the text field, which deactivates MinuxKey there).
        #[unsafe(method(hideIfInactive:))]
        fn hide_if_inactive(&self, _sender: Option<&AnyObject>) {
            if !ACTIVE.with(Cell::get) && !settings_window::is_visible() {
                set_visible(false);
            }
        }
    }
);

/// Adds the icon to the menu bar. Call once, on the main thread, before the app runs.
pub(super) fn install(mtm: MainThreadMarker) {
    let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    // SAFETY: `init` on a fresh allocation of a plain `NSObject` subclass without ivars.
    let target: Retained<MenuTarget> = unsafe { msg_send![MenuTarget::alloc(mtm), init] };
    STATUS.with(|status| *status.borrow_mut() = Some(Status { item, target }));
    refresh();
}

/// MinuxKey became the active input method in a text field: show the icon now.
pub(super) fn input_activated() {
    ACTIVE.with(|active| active.set(true));
    with_target(|target| {
        // SAFETY: cancels only our own pending `hideIfInactive:` request on `target`, a live
        // object; `None` matches the `None` argument it was scheduled with.
        unsafe {
            NSObject::cancelPreviousPerformRequestsWithTarget_selector_object(
                target,
                sel!(hideIfInactive:),
                None,
            );
        }
    });
    set_visible(true);
}

/// MinuxKey stopped being active in a text field: hide the icon after [`HIDE_DELAY`], unless
/// another field activates it first.
pub(super) fn input_deactivated() {
    ACTIVE.with(|active| active.set(false));
    with_target(|target| {
        // SAFETY: `target` implements `hideIfInactive:` (taking one optional object) and lives in
        // `STATUS` until the process exits, so it is alive when the run loop performs the call.
        unsafe {
            target.performSelector_withObject_afterDelay(sel!(hideIfInactive:), None, HIDE_DELAY)
        };
    });
}

/// Runs `f` with the menu target, if the icon is installed.
fn with_target(f: impl FnOnce(&MenuTarget)) {
    STATUS.with(|status| {
        if let Some(status) = status.borrow().as_ref() {
            f(&status.target);
        }
    });
}

/// Shows or hides the icon in the menu bar.
fn set_visible(visible: bool) {
    STATUS.with(|status| {
        if let Some(status) = status.borrow().as_ref() {
            status.item.setVisible(visible);
        }
    });
}

/// Shows the current mode: the icon and the menu's toggle title.
pub(super) fn refresh() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    STATUS.with(|status| {
        let status = status.borrow();
        let Some(Status { item, target }) = status.as_ref() else {
            return;
        };
        let enabled = mode::is_enabled();
        if let Some(button) = item.button(mtm) {
            // `vi.tiff` / `en.tiff` from the bundle's Resources. A *template* image is drawn in
            // the menu bar's own color, so it fits light and dark mode.
            let name = if enabled { "vi" } else { "en" };
            let image = NSImage::imageNamed(&NSString::from_str(name));
            if let Some(image) = &image {
                image.setTemplate(true);
            }
            button.setImage(image.as_deref());
        }
        item.setMenu(Some(&build_menu(mtm, target, enabled)));
    });
}

/// "Turn Vietnamese Off/On (⌃⇧)", "Settings…", a separator, and the version.
fn build_menu(mtm: MainThreadMarker, target: &MenuTarget, enabled: bool) -> Retained<NSMenu> {
    let menu = NSMenu::new(mtm);
    let title = if enabled {
        "Turn Vietnamese Off  (⌃⇧)"
    } else {
        "Turn Vietnamese On  (⌃⇧)"
    };
    let toggle = menu_item(mtm, title, Some(sel!(toggleVietnamese:)));
    // SAFETY: `target` implements `toggleVietnamese:` and stays alive in `STATUS` as long as the
    // menu exists (both live until the process exits).
    unsafe { toggle.setTarget(Some(target)) };
    menu.addItem(&toggle);
    let settings = menu_item(mtm, "Settings…", Some(sel!(openSettings:)));
    // SAFETY: as above; `target` implements `openSettings:`.
    unsafe { settings.setTarget(Some(target)) };
    menu.addItem(&settings);
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    let version = format!("MinuxKey {}", env!("CARGO_PKG_VERSION"));
    let about = menu_item(mtm, &version, None);
    about.setEnabled(false);
    menu.addItem(&about);
    menu
}

/// One menu item without a key equivalent.
fn menu_item(mtm: MainThreadMarker, title: &str, action: Option<Sel>) -> Retained<NSMenuItem> {
    // SAFETY: `initWithTitle:action:keyEquivalent:` takes a fresh allocation, two valid
    // NSStrings and an optional selector; the selector's receiver is set by the caller.
    unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str(title),
            action,
            &NSString::from_str(""),
        )
    }
}
