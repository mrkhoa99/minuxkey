//! MinuxKey's own menu-bar icon: **VI** when Vietnamese is on, **EN** when off (FR-008).
//!
//! An `NSStatusItem` with a small menu: "Turn Vietnamese Off/On (⌃⇧)", "Settings…" (feature 010)
//! and "About MinuxKey…" (version, author, license, project page).
//! (The input menu's own icon can't show the mode: macOS won't let an app enable a second input
//! mode for itself, see research.md R5.)
//!
//! The icon shows only while MinuxKey is the selected input source (010, research R14): macOS
//! keeps our process running after the user picks another source, and the icon must not suggest
//! MinuxKey is typing. macOS announces every change of input source; on each one (and at start)
//! we ask which source is selected. Focus doesn't matter: with no text field focused, MinuxKey is
//! still the selected source and the icon stays.

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Sel};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAlert, NSApplication, NSImage, NSMenu, NSMenuItem, NSStatusBar, NSStatusItem,
    NSVariableStatusItemLength,
};
use objc2_foundation::{
    NSDistributedNotificationCenter, NSNotificationSuspensionBehavior, NSObject, NSString,
};

use super::{input_source, mode, settings_window};

// `thread_local!` gives each thread its own copy of a value. AppKit objects may only be used on
// the main thread, and only the main thread ever touches this, so no lock is needed.
thread_local! {
    static STATUS: RefCell<Option<Status>> = const { RefCell::new(None) };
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

        /// Menu action: "About MinuxKey…": version, author, license and project page.
        #[unsafe(method(showAbout:))]
        fn show_about(&self, _sender: Option<&AnyObject>) {
            show_about(self.mtm());
        }

        /// macOS posted "selected input source changed" (registered in [`install`]).
        #[unsafe(method(inputSourceChanged:))]
        fn input_source_changed(&self, _notification: Option<&AnyObject>) {
            update_visibility();
        }
    }
);

/// Adds the icon to the menu bar. Call once, on the main thread, before the app runs.
pub(super) fn install(mtm: MainThreadMarker) {
    let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    // SAFETY: `init` on a fresh allocation of a plain `NSObject` subclass without ivars.
    let target: Retained<MenuTarget> = unsafe { msg_send![MenuTarget::alloc(mtm), init] };
    // Hear about every change of input source. `DeliverImmediately`: AppKit would otherwise hold
    // distributed notifications back while our (background) app isn't the active app.
    // SAFETY: `target` implements `inputSourceChanged:` (one object argument) and lives in
    // `STATUS` until the process exits, so the center never calls a released observer.
    unsafe {
        NSDistributedNotificationCenter::defaultCenter()
            .addObserver_selector_name_object_suspensionBehavior(
                &target,
                sel!(inputSourceChanged:),
                Some(&NSString::from_str(input_source::SELECTED_SOURCE_CHANGED)),
                None,
                NSNotificationSuspensionBehavior::DeliverImmediately,
            );
    }
    STATUS.with(|status| *status.borrow_mut() = Some(Status { item, target }));
    refresh();
    update_visibility();
}

/// Shows the icon if MinuxKey is the selected input source, hides it otherwise.
pub(super) fn update_visibility() {
    set_visible(input_source::is_minuxkey_selected());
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

/// "Turn Vietnamese Off/On (⌃⇧)", "Settings…", a separator, and "About MinuxKey…".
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
    let about = menu_item(mtm, "About MinuxKey…", Some(sel!(showAbout:)));
    // SAFETY: as above; `target` implements `showAbout:`.
    unsafe { about.setTarget(Some(target)) };
    menu.addItem(&about);
    menu
}

/// Shows the About box (the text is shared with Windows: `minuxkey_frontend::about`).
fn show_about(mtm: MainThreadMarker) {
    // An input method runs in the background: come to the front first, or the alert would open
    // behind the app the user is typing in (as the Settings window does).
    #[allow(deprecated, reason = "NSApplication.activate() needs macOS 14")]
    NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
    let alert = NSAlert::new(mtm);
    alert.setMessageText(&NSString::from_str(&minuxkey_frontend::about::title()));
    alert.setInformativeText(&NSString::from_str(&minuxkey_frontend::about::details()));
    alert.runModal();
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
