//! What an IBus key event means for MinuxKey (data-model.md "Key handling", research R5).
//!
//! Pure Rust on plain numbers, so it is compiled and tested on every OS. IBus describes a key
//! event with three numbers: the **keyval** (an X11 keysym: which symbol the key types, with Shift
//! and Caps Lock already applied, so `a` and `A` differ), the hardware **keycode** (unused here),
//! and the **state** (a bit mask of the modifiers held, plus a "this is a release" bit).
//!
//! Bit masks: each modifier is one bit of a `u32`. `state & CONTROL_MASK != 0` asks "is the
//! Control bit set?"; `state | bit` sets a bit and `state & !bit` clears it (`!` flips every bit
//! of the mask).

use minuxkey_frontend::{session::KeyInput, toggle::Modifiers};

/// Shift is held (`IBUS_SHIFT_MASK`).
pub const SHIFT_MASK: u32 = 1 << 0;
/// Caps Lock is on (`IBUS_LOCK_MASK`).
pub const LOCK_MASK: u32 = 1 << 1;
/// Control is held (`IBUS_CONTROL_MASK`).
pub const CONTROL_MASK: u32 = 1 << 2;
/// Alt is held (`IBUS_MOD1_MASK`).
pub const MOD1_MASK: u32 = 1 << 3;
/// Usually the Super (Windows) key in X11 (`IBUS_MOD4_MASK`).
pub const MOD4_MASK: u32 = 1 << 6;
/// Super is held (`IBUS_SUPER_MASK`).
pub const SUPER_MASK: u32 = 1 << 26;
/// Hyper is held (`IBUS_HYPER_MASK`).
pub const HYPER_MASK: u32 = 1 << 27;
/// Meta is held (`IBUS_META_MASK`).
pub const META_MASK: u32 = 1 << 28;
/// The event is a key release, not a press (`IBUS_RELEASE_MASK`).
pub const RELEASE_MASK: u32 = 1 << 30;

/// Modifiers that turn a key into a shortcut (Ctrl+S, Alt+F, Super+A). Shift and Caps Lock are not
/// among them: they only change which letter the keyval is.
const SHORTCUT_MASK: u32 = CONTROL_MASK | OTHER_MASK;
/// Modifiers that make Ctrl+Shift some other shortcut, so not the on/off toggle.
const OTHER_MASK: u32 = MOD1_MASK | MOD4_MASK | SUPER_MASK | HYPER_MASK | META_MASK;

/// Keysym of Backspace.
pub const KEY_BACKSPACE: u32 = 0xff08;
/// Keysym of the left Shift key.
pub const KEY_SHIFT_L: u32 = 0xffe1;
/// Keysym of the right Shift key.
pub const KEY_SHIFT_R: u32 = 0xffe2;
/// Keysym of the left Control key.
pub const KEY_CONTROL_L: u32 = 0xffe3;
/// Keysym of the right Control key.
pub const KEY_CONTROL_R: u32 = 0xffe4;
/// Keysym of Caps Lock.
pub const KEY_CAPS_LOCK: u32 = 0xffe5;
/// Keysyms of the remaining modifier keys: Shift Lock, Meta L/R, Alt L/R, Super L/R, Hyper L/R.
const KEY_OTHER_MODIFIERS: std::ops::RangeInclusive<u32> = 0xffe6..=0xffee;
/// Keysym of AltGr on most layouts (`ISO_Level3_Shift`).
const KEY_ALTGR: u32 = 0xfe03;
/// Keysyms of the keypad digits `KP_0`…`KP_9`. The keypad sends them only with Num Lock on
/// (without it, `KP_End`, `KP_Down`, …), so they always mean a digit.
const KEY_KP_DIGITS: std::ops::RangeInclusive<u32> = 0xffb0..=0xffb9;

/// `true` if the event is a key release.
pub fn is_release(state: u32) -> bool {
    state & RELEASE_MASK != 0
}

/// The state bit that a modifier key sets while held, or `None` if the key is not a modifier.
pub fn modifier_bit(keyval: u32) -> Option<u32> {
    match keyval {
        KEY_SHIFT_L | KEY_SHIFT_R => Some(SHIFT_MASK),
        KEY_CONTROL_L | KEY_CONTROL_R => Some(CONTROL_MASK),
        KEY_CAPS_LOCK => Some(LOCK_MASK),
        // Meta, Alt, Super and Hyper: for the toggle they all mean "another modifier", so which
        // exact bit they set doesn't matter.
        k if KEY_OTHER_MODIFIERS.contains(&k) || k == KEY_ALTGR => Some(MOD1_MASK),
        _ => None,
    }
}

/// The modifiers held **after** this event, as the shared toggle detector wants them.
///
/// IBus (like X11) reports the state from *before* the event: pressing Shift while Control is held
/// arrives as `keyval = Shift_L, state = Control`. So the key's own bit is added on a press and
/// removed on a release.
pub fn modifiers_after(keyval: u32, state: u32) -> Modifiers {
    let after = match modifier_bit(keyval) {
        // Caps Lock is a lock, not a held key: its bit says nothing about what is held.
        Some(LOCK_MASK) | None => state,
        Some(bit) if is_release(state) => state & !bit,
        Some(bit) => state | bit,
    };
    Modifiers {
        control: after & CONTROL_MASK != 0,
        shift: after & SHIFT_MASK != 0,
        other: after & OTHER_MASK != 0,
    }
}

/// What a key **press** means to the shared session: a letter or digit, Backspace, or anything
/// else (which ends the word). The toggle is recognized separately, from modifier events.
pub fn key_input(keyval: u32, state: u32) -> KeyInput {
    if state & SHORTCUT_MASK != 0 {
        return KeyInput::Other;
    }
    if keyval == KEY_BACKSPACE {
        return KeyInput::Backspace;
    }
    // Keypad digits are VNI's tone and mark keys too, as on macOS and Windows.
    if KEY_KP_DIGITS.contains(&keyval) {
        let digit = keyval - KEY_KP_DIGITS.start();
        return char::from_digit(digit, 10).map_or(KeyInput::Other, KeyInput::Char);
    }
    // Keysyms for ASCII letters and digits are their ASCII codes. `char::from_u32` returns an
    // `Option` (not every number is a character); `filter` keeps it only if the test passes.
    match char::from_u32(keyval).filter(char::is_ascii_alphanumeric) {
        Some(c) => KeyInput::Char(c),
        None => KeyInput::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RETURN: u32 = 0xff0d;
    const ESCAPE: u32 = 0xff1b;
    const F1: u32 = 0xffbe;
    const ALT_L: u32 = 0xffe9;
    const SUPER_L: u32 = 0xffeb;

    #[test]
    fn letters_and_digits_are_chars_with_their_case() {
        let cases = [
            (u32::from('a'), 0, 'a'),
            (u32::from('A'), SHIFT_MASK, 'A'),
            (u32::from('A'), LOCK_MASK, 'A'),
            (u32::from('z'), 0, 'z'),
            (u32::from('0'), 0, '0'),
            (u32::from('9'), 0, '9'),
        ];
        for (keyval, state, expected) in cases {
            assert_eq!(
                key_input(keyval, state),
                KeyInput::Char(expected),
                "{keyval:#x}"
            );
        }
    }

    #[test]
    fn keypad_digits_are_digits() {
        assert_eq!(key_input(0xffb0, 0), KeyInput::Char('0'));
        assert_eq!(key_input(0xffb1, 0), KeyInput::Char('1'));
        assert_eq!(key_input(0xffb9, 0), KeyInput::Char('9'));
        // KP_End: the same key with Num Lock off.
        assert_eq!(key_input(0xff9c, 0), KeyInput::Other);
        assert_eq!(key_input(0xffb1, CONTROL_MASK), KeyInput::Other);
    }

    #[test]
    fn shortcuts_and_other_keys_are_other() {
        let cases = [
            (u32::from('s'), CONTROL_MASK),
            (u32::from('a'), MOD1_MASK),
            (u32::from('a'), SUPER_MASK),
            (u32::from('a'), MOD4_MASK),
            (u32::from(' '), 0),
            (u32::from('.'), 0),
            (RETURN, 0),
            (ESCAPE, 0),
            (F1, 0),
            (KEY_BACKSPACE, CONTROL_MASK),
            (0x00e9, 0), // é typed directly (a non-ASCII keysym): not for the engine
        ];
        for (keyval, state) in cases {
            assert_eq!(
                key_input(keyval, state),
                KeyInput::Other,
                "{keyval:#x} {state:#x}"
            );
        }
    }

    #[test]
    fn backspace_with_or_without_shift() {
        assert_eq!(key_input(KEY_BACKSPACE, 0), KeyInput::Backspace);
        assert_eq!(key_input(KEY_BACKSPACE, SHIFT_MASK), KeyInput::Backspace);
    }

    #[test]
    fn release_bit() {
        assert!(is_release(RELEASE_MASK | CONTROL_MASK));
        assert!(!is_release(CONTROL_MASK));
    }

    #[test]
    fn modifier_keys_have_bits() {
        assert_eq!(modifier_bit(KEY_SHIFT_R), Some(SHIFT_MASK));
        assert_eq!(modifier_bit(KEY_CONTROL_L), Some(CONTROL_MASK));
        assert_eq!(modifier_bit(ALT_L), Some(MOD1_MASK));
        assert_eq!(modifier_bit(SUPER_L), Some(MOD1_MASK));
        assert_eq!(modifier_bit(u32::from('a')), None);
    }

    fn held(control: bool, shift: bool, other: bool) -> Modifiers {
        Modifiers {
            control,
            shift,
            other,
        }
    }

    #[test]
    fn modifiers_after_includes_the_event_itself() {
        // Control pressed (nothing held before), then Shift pressed while Control is held.
        assert_eq!(modifiers_after(KEY_CONTROL_L, 0), held(true, false, false));
        assert_eq!(
            modifiers_after(KEY_SHIFT_L, CONTROL_MASK),
            held(true, true, false)
        );
        // Releases, in either order.
        assert_eq!(
            modifiers_after(KEY_SHIFT_L, RELEASE_MASK | CONTROL_MASK | SHIFT_MASK),
            held(true, false, false)
        );
        assert_eq!(
            modifiers_after(KEY_CONTROL_R, RELEASE_MASK | CONTROL_MASK),
            held(false, false, false)
        );
        // Alt joining in is "another modifier".
        assert_eq!(
            modifiers_after(ALT_L, CONTROL_MASK | SHIFT_MASK),
            held(true, true, true)
        );
        // Caps Lock doesn't change what is held.
        assert_eq!(
            modifiers_after(KEY_CAPS_LOCK, CONTROL_MASK),
            held(true, false, false)
        );
    }
}
