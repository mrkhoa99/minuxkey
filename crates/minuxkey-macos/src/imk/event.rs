//! `NSEvent` → [`KeyInput`]: reads the plain values out of the event and lets the pure
//! [`keymap::classify`] decide (it is unit-tested; this file only extracts fields).

use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSEventType};

use crate::keymap::{self, Modifiers};
use minuxkey_frontend::session::KeyInput;

/// The key press in `event`, or `None` if it isn't a key press (mouse, modifier-only, …).
pub(super) fn key_input(event: &NSEvent) -> Option<KeyInput> {
    if event.r#type() != NSEventType::KeyDown {
        return None;
    }
    Some(keymap::classify(
        event.keyCode(),
        &characters(event),
        modifiers(event),
    ))
}

/// The modifier keys held during `event`.
pub(super) fn modifiers(event: &NSEvent) -> Modifiers {
    let flags = event.modifierFlags();
    Modifiers {
        // `contains` checks whether all bits of the argument are set in `flags`.
        command: flags.contains(NSEventModifierFlags::Command),
        control: flags.contains(NSEventModifierFlags::Control),
        option: flags.contains(NSEventModifierFlags::Option),
        shift: flags.contains(NSEventModifierFlags::Shift),
    }
}

/// The characters the key types, or "" if none.
fn characters(event: &NSEvent) -> String {
    // `characters()` returns `Option<Retained<NSString>>`: `map` converts the NSString to a
    // Rust `String` only if there is one. A key event without characters becomes "".
    event
        .characters()
        .map(|text| text.to_string())
        .unwrap_or_default()
}
