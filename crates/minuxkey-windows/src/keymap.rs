//! What a Windows key press means for MinuxKey (data-model.md, "KeyInput").
//!
//! Pure Rust on plain values (the virtual-key code, the character the key types, the modifiers),
//! so it is compiled and tested on every OS. `tsf/keys.rs` reads those values from Windows and
//! calls [`classify`]; the shared `minuxkey_frontend::session::Session` does the rest.

use minuxkey_frontend::{session::KeyInput, toggle};

/// Virtual-key code of Backspace (`VK_BACK`).
pub const VK_BACK: u16 = 0x08;
/// Virtual-key code of either Shift key (`VK_SHIFT`).
pub const VK_SHIFT: u16 = 0x10;
/// Virtual-key code of either Control key (`VK_CONTROL`).
pub const VK_CONTROL: u16 = 0x11;
/// Virtual-key code of either Alt key (`VK_MENU`).
pub const VK_MENU: u16 = 0x12;
/// Virtual-key codes of the left and right Shift, Control, Alt and Windows keys
/// (`VK_LSHIFT`…`VK_RMENU`, `VK_LWIN`, `VK_RWIN`). Some events report these instead of the
/// generic codes above.
const SIDED_MODIFIERS: [u16; 8] = [0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0x5B, 0x5C];

/// Modifier keys held during a key press. Caps Lock and Shift aren't needed here: they only change
/// the case of the typed character, which [`classify`] receives already applied.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// Either Control key.
    pub ctrl: bool,
    /// Either Shift key.
    pub shift: bool,
    /// Either Alt key. AltGr arrives as Ctrl+Alt.
    pub alt: bool,
    /// Either Windows key.
    pub win: bool,
}

impl Modifiers {
    /// The same modifiers as the shared toggle detector sees them: Alt and Win are "another
    /// modifier", which turns Ctrl+Shift into some other shortcut.
    pub fn for_toggle(self) -> toggle::Modifiers {
        toggle::Modifiers {
            control: self.ctrl,
            shift: self.shift,
            other: self.alt || self.win,
        }
    }
}

/// Is `vk` one of the modifier keys themselves (Shift, Control, Alt, Windows)? Those only feed the
/// toggle detector; they never reach the session.
pub fn is_modifier(vk: u16) -> bool {
    matches!(vk, VK_SHIFT | VK_CONTROL | VK_MENU) || SIDED_MODIFIERS.contains(&vk)
}

/// Decides what a key press means for MinuxKey.
///
/// `typed` is the character the key produces on the current keyboard layout with Shift and Caps
/// Lock applied (Windows' `ToUnicodeEx`), or `None` if it types nothing (arrows, F-keys, …).
pub fn classify(vk: u16, typed: Option<char>, modifiers: Modifiers) -> KeyInput {
    // Any Ctrl, Alt or Windows-key combination is a shortcut (or an AltGr character): not for the
    // engine (FR-006). Shift is fine: it only changes `typed`.
    if modifiers.ctrl || modifiers.alt || modifiers.win {
        return KeyInput::Other;
    }
    if vk == VK_BACK {
        return KeyInput::Backspace;
    }
    // One ASCII letter or digit goes to the engine (digits too: VNI types tones with them; in
    // Telex the engine itself ends the word on a digit). `Option::filter` keeps the value only if
    // the test passes.
    match typed.filter(char::is_ascii_alphanumeric) {
        Some(key) => KeyInput::Char(key),
        None => KeyInput::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Modifiers = Modifiers {
        ctrl: false,
        shift: false,
        alt: false,
        win: false,
    };
    const SHIFT: Modifiers = Modifiers {
        shift: true,
        ..NONE
    };
    const CTRL: Modifiers = Modifiers { ctrl: true, ..NONE };
    const ALT: Modifiers = Modifiers { alt: true, ..NONE };
    const WIN: Modifiers = Modifiers { win: true, ..NONE };

    // Virtual-key codes of a few keys.
    const VK_A: u16 = 0x41;
    const VK_E: u16 = 0x45;
    const VK_S: u16 = 0x53;
    const VK_1: u16 = 0x31;
    const VK_SPACE: u16 = 0x20;
    const VK_RETURN: u16 = 0x0D;
    const VK_TAB: u16 = 0x09;
    const VK_ESCAPE: u16 = 0x1B;
    const VK_LEFT: u16 = 0x25;
    const VK_F5: u16 = 0x74;
    const VK_OEM_PERIOD: u16 = 0xBE;

    #[test]
    fn letters_keep_their_case() {
        assert_eq!(classify(VK_A, Some('a'), NONE), KeyInput::Char('a'));
        assert_eq!(classify(VK_A, Some('A'), SHIFT), KeyInput::Char('A'));
        // Caps Lock: no Shift, but Windows already reports the uppercase character.
        assert_eq!(classify(VK_A, Some('A'), NONE), KeyInput::Char('A'));
    }

    #[test]
    fn digits_go_to_the_engine() {
        assert_eq!(classify(VK_1, Some('1'), NONE), KeyInput::Char('1'));
        // Shift+1 types `!`: punctuation, not for the engine.
        assert_eq!(classify(VK_1, Some('!'), SHIFT), KeyInput::Other);
    }

    #[test]
    fn backspace_only_without_ctrl_alt_or_win() {
        assert_eq!(classify(VK_BACK, Some('\u{8}'), NONE), KeyInput::Backspace);
        assert_eq!(classify(VK_BACK, None, NONE), KeyInput::Backspace);
        // Ctrl+Backspace deletes a word in the app: leave it to the app.
        assert_eq!(classify(VK_BACK, None, CTRL), KeyInput::Other);
        assert_eq!(classify(VK_BACK, None, ALT), KeyInput::Other);
    }

    #[test]
    fn shortcuts_are_other() {
        assert_eq!(classify(VK_S, Some('s'), CTRL), KeyInput::Other); // Ctrl+S
        assert_eq!(classify(VK_A, Some('a'), ALT), KeyInput::Other); // Alt+A (menus)
        assert_eq!(classify(VK_E, Some('e'), WIN), KeyInput::Other); // Win+E
        // AltGr arrives as Ctrl+Alt and may type a character (é on some layouts): still Other.
        let alt_gr = Modifiers {
            ctrl: true,
            alt: true,
            ..NONE
        };
        assert_eq!(classify(VK_E, Some('é'), alt_gr), KeyInput::Other);
        assert_eq!(classify(VK_E, Some('e'), alt_gr), KeyInput::Other);
    }

    #[test]
    fn non_letters_are_other() {
        for (vk, typed) in [
            (VK_SPACE, Some(' ')),
            (VK_OEM_PERIOD, Some('.')),
            (VK_RETURN, Some('\r')),
            (VK_TAB, Some('\t')),
            (VK_ESCAPE, Some('\u{1b}')),
            (VK_LEFT, None),
            (VK_F5, None),
            (VK_A, None),      // a letter key that types nothing (a dead key, say)
            (VK_A, Some('é')), // a non-ASCII letter (another layout)
        ] {
            assert_eq!(
                classify(vk, typed, NONE),
                KeyInput::Other,
                "{vk:#x} {typed:?}"
            );
        }
    }

    #[test]
    fn modifier_keys_are_recognized() {
        for vk in [
            VK_SHIFT, VK_CONTROL, VK_MENU, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0x5B, 0x5C,
        ] {
            assert!(is_modifier(vk), "{vk:#x}");
        }
        for vk in [
            VK_A, VK_BACK, VK_SPACE, VK_RETURN, 0x14, /* Caps Lock */
        ] {
            assert!(!is_modifier(vk), "{vk:#x}");
        }
    }

    #[test]
    fn alt_and_win_make_ctrl_shift_another_shortcut() {
        let ctrl_shift = Modifiers {
            ctrl: true,
            shift: true,
            ..NONE
        };
        assert_eq!(
            ctrl_shift.for_toggle(),
            toggle::Modifiers {
                control: true,
                shift: true,
                other: false
            }
        );
        assert!(
            Modifiers {
                alt: true,
                ..ctrl_shift
            }
            .for_toggle()
            .other
        );
        assert!(
            Modifiers {
                win: true,
                ..ctrl_shift
            }
            .for_toggle()
            .other
        );
    }
}
