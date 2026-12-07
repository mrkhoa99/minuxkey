//! The Settings window: input method and tone style (specs/010-macos-release/contracts/settings-ui.md),
//! and since 016 the engine options (specs/016-engine-options/contracts/settings-ui.md).
//!
//! Built in code (no nib, no Xcode project): a small window of radio buttons and one checkbox. A
//! click saves at once through `preferences`, and the next word in every app uses it. The window
//! is created on first use and then kept, so "Settings…" again only brings it to the front.

use std::cell::RefCell;

use minuxkey_core::{InputMethod, MarkPlacement, SplitToneTarget, ToneStyle};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Sel};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplication, NSBackingStoreType, NSButton, NSColor, NSControl, NSControlStateValueOff,
    NSControlStateValueOn, NSTextField, NSView, NSWindow, NSWindowStyleMask,
};
use objc2_foundation::{NSObject, NSPoint, NSRect, NSSize, NSString};

use super::preferences;

/// The window and the object that receives its button clicks. Both must stay alive.
struct Settings {
    window: Retained<NSWindow>,
    // Kept only so it lives as long as the window: the buttons don't retain their target.
    _target: Retained<ButtonTarget>,
}

// Main-thread only, like the menu-bar item in status.rs.
thread_local! {
    static WINDOW: RefCell<Option<Settings>> = const { RefCell::new(None) };
}

define_class!(
    // SAFETY:
    // - `NSObject` has no subclassing requirements.
    // - `ButtonTarget` does not implement `Drop`.
    // - `MainThreadOnly`: created and used on the main thread only (button actions arrive there).
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MinuxKeySettingsTarget"]
    struct ButtonTarget;

    impl ButtonTarget {
        /// A method radio button was clicked; its `tag` says which (0 Telex, 1 VNI).
        #[unsafe(method(chooseMethod:))]
        fn choose_method(&self, sender: Option<&NSControl>) {
            let method = match sender.map(|button| button.tag()) {
                Some(1) => InputMethod::Vni,
                _ => InputMethod::Telex,
            };
            preferences::set_method(method);
        }

        /// A tone-style radio button was clicked (0 new, 1 old).
        #[unsafe(method(chooseToneStyle:))]
        fn choose_tone_style(&self, sender: Option<&NSControl>) {
            let style = match sender.map(|button| button.tag()) {
                Some(1) => ToneStyle::Old,
                _ => ToneStyle::New,
            };
            preferences::set_tone_style(style);
        }

        /// The Restore checkbox was clicked (016): its new state is the choice.
        #[unsafe(method(chooseRestore:))]
        fn choose_restore(&self, sender: Option<&NSButton>) {
            // `is_some_and`: `true` only if there is a sender *and* it is now checked.
            let restore = sender.is_some_and(|button| button.state() == NSControlStateValueOn);
            preferences::set_restore(restore);
        }

        /// A mark-placement radio button was clicked (0 free, 1 strict; 016).
        #[unsafe(method(choosePlacement:))]
        fn choose_placement(&self, sender: Option<&NSControl>) {
            let placement = match sender.map(|button| button.tag()) {
                Some(1) => MarkPlacement::Strict,
                _ => MarkPlacement::Free,
            };
            preferences::set_placement(placement);
        }

        /// A split-vowel radio button was clicked (0 first, 1 last, 2 plain letter; 016).
        #[unsafe(method(chooseSplitTone:))]
        fn choose_split_tone(&self, sender: Option<&NSControl>) {
            let target = match sender.map(|button| button.tag()) {
                Some(1) => SplitToneTarget::LastGroup,
                Some(2) => SplitToneTarget::PlainLetter,
                _ => SplitToneTarget::FirstGroup,
            };
            preferences::set_split_tone(target);
        }
    }
);

/// Opens the Settings window, or brings it to the front if it is already open.
pub(super) fn show(mtm: MainThreadMarker) {
    WINDOW.with(|cell| {
        let mut slot = cell.borrow_mut();
        // `get_or_insert_with` builds the window only the first time.
        let settings = slot.get_or_insert_with(|| build(mtm));
        // MinuxKey is a background app (`LSUIElement`): without activating it, the window would
        // open behind the app the user is typing in. `activate()` needs macOS 14; we support 13.
        #[allow(deprecated, reason = "NSApplication.activate() needs macOS 14")]
        NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
        settings.window.makeKeyAndOrderFront(None);
    });
}

/// Builds the window with the current settings selected.
fn build(mtm: MainThreadMarker) -> Settings {
    // SAFETY: `init` on a fresh allocation of a plain `NSObject` subclass without ivars.
    let target: Retained<ButtonTarget> = unsafe { msg_send![ButtonTarget::alloc(mtm), init] };

    // 016: taller and wider for the engine options; still fits a 13-inch screen.
    let content = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(460.0, 360.0));
    let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable;
    // SAFETY: a fresh allocation, a valid rectangle and style; `defer: true` delays creating
    // the window server resources until the window is shown.
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            content,
            style,
            NSBackingStoreType::Buffered,
            true,
        )
    };
    // SAFETY: we keep our own reference in `WINDOW` for the life of the app, so AppKit must not
    // release the window when the user closes it (the default for windows made in code).
    unsafe { window.setReleasedWhenClosed(false) };
    window.setTitle(&NSString::from_str("MinuxKey Settings"));
    window.center();

    let Some(view) = window.contentView() else {
        return Settings {
            window,
            _target: target,
        };
    };
    let current = preferences::current();

    // Coordinates are in points from the bottom-left corner of the window's content, so the
    // first row has the largest `y`.
    add_label(&view, mtm, "Input method:", 20.0, 326.0);
    let method_action = sel!(chooseMethod:);
    let vni = current.method == InputMethod::Vni;
    add_radio(
        &view,
        mtm,
        &target,
        method_action,
        ("Telex", 0, !vni),
        150.0,
        325.0,
    );
    add_radio(
        &view,
        mtm,
        &target,
        method_action,
        ("VNI", 1, vni),
        240.0,
        325.0,
    );

    add_label(&view, mtm, "Tone style:", 20.0, 291.0);
    let style_action = sel!(chooseToneStyle:);
    let old = current.tone_style == ToneStyle::Old;
    add_radio(
        &view,
        mtm,
        &target,
        style_action,
        ("New (hoà, thuý)", 0, !old),
        150.0,
        290.0,
    );
    add_radio(
        &view,
        mtm,
        &target,
        style_action,
        ("Old (hòa, thúy)", 1, old),
        150.0,
        265.0,
    );

    // 016: the engine options.
    add_label(&view, mtm, "English words:", 20.0, 231.0);
    add_checkbox(
        &view,
        mtm,
        &target,
        sel!(chooseRestore:),
        ("Restore (text stays text)", current.restore),
        150.0,
        230.0,
    );

    add_label(&view, mtm, "Mark placement:", 20.0, 196.0);
    let placement_action = sel!(choosePlacement:);
    let strict = current.placement == MarkPlacement::Strict;
    add_radio(
        &view,
        mtm,
        &target,
        placement_action,
        ("Free (dduongw → đương)", 0, !strict),
        150.0,
        195.0,
    );
    add_radio(
        &view,
        mtm,
        &target,
        placement_action,
        ("Strict (marks only right after a letter)", 1, strict),
        150.0,
        170.0,
    );

    add_label(&view, mtm, "Split vowels:", 20.0, 136.0);
    let split_action = sel!(chooseSplitTone:);
    let split = current.split_tone;
    // `(title, tag, selected)` for each choice; a loop instead of three near-identical calls.
    let choices = [
        (
            "Tone on first group (minus → mínu)",
            SplitToneTarget::FirstGroup,
            135.0,
        ),
        (
            "Tone on last group (minus → minú)",
            SplitToneTarget::LastGroup,
            110.0,
        ),
        (
            "Tone key as a letter (minus → minus)",
            SplitToneTarget::PlainLetter,
            85.0,
        ),
    ];
    // `zip(0..)` pairs each choice with its tag 0, 1, 2.
    for ((title, choice, y), tag) in choices.into_iter().zip(0..) {
        add_radio(
            &view,
            mtm,
            &target,
            split_action,
            (title, tag, split == choice),
            150.0,
            y,
        );
    }
    // Research R6: with Restore on, a word with split vowels comes back as typed anyway.
    let only_when = add_label(&view, mtm, "Only when Restore is off.", 170.0, 62.0);
    only_when.setTextColor(Some(&NSColor::secondaryLabelColor()));

    let note = add_label(&view, mtm, "Changes apply from the next word.", 20.0, 22.0);
    note.setTextColor(Some(&NSColor::secondaryLabelColor()));

    Settings {
        window,
        _target: target,
    }
}

/// A non-editable text label at (`x`, `y`).
fn add_label(
    view: &NSView,
    mtm: MainThreadMarker,
    text: &str,
    x: f64,
    y: f64,
) -> Retained<NSTextField> {
    let label = NSTextField::labelWithString(&NSString::from_str(text), mtm);
    label.setFrameOrigin(NSPoint::new(x, y));
    view.addSubview(&label);
    label
}

/// A checkbox at (`x`, `y`), checked if `checked`; clicking it calls `action` on `target`.
fn add_checkbox(
    view: &NSView,
    mtm: MainThreadMarker,
    target: &ButtonTarget,
    action: Sel,
    (title, checked): (&str, bool),
    x: f64,
    y: f64,
) {
    let target: &AnyObject = target;
    // SAFETY: `target` implements `action` (defined on `ButtonTarget`) and stays alive in
    // `WINDOW` as long as the button exists.
    let button = unsafe {
        NSButton::checkboxWithTitle_target_action(
            &NSString::from_str(title),
            Some(target),
            Some(action),
            mtm,
        )
    };
    button.setState(if checked {
        NSControlStateValueOn
    } else {
        NSControlStateValueOff
    });
    button.setFrameOrigin(NSPoint::new(x, y));
    view.addSubview(&button);
}

/// A radio button at (`x`, `y`). `(title, tag, selected)`: the `tag` tells the action which
/// button was clicked. AppKit treats radio buttons with the same superview **and** the same
/// action as one group, so selecting one deselects the other.
fn add_radio(
    view: &NSView,
    mtm: MainThreadMarker,
    target: &ButtonTarget,
    action: Sel,
    (title, tag, selected): (&str, isize, bool),
    x: f64,
    y: f64,
) {
    let target: &AnyObject = target;
    // SAFETY: `target` implements `action` (both selectors are defined on `ButtonTarget`) and
    // stays alive in `WINDOW` as long as the button exists.
    let button = unsafe {
        NSButton::radioButtonWithTitle_target_action(
            &NSString::from_str(title),
            Some(target),
            Some(action),
            mtm,
        )
    };
    button.setTag(tag);
    button.setState(if selected {
        NSControlStateValueOn
    } else {
        NSControlStateValueOff
    });
    button.setFrameOrigin(NSPoint::new(x, y));
    view.addSubview(&button);
}
