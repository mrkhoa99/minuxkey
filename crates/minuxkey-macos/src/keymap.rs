//! Classifies a key press into a [`KeyInput`] (data-model.md, "KeyInput").
//!
//! Pure Rust on plain values (key code, typed characters, modifier flags), so it is tested on
//! every OS. `imk/event.rs` reads these values from an `NSEvent` and calls [`classify`].

use minuxkey_frontend::session::KeyInput;
use minuxkey_frontend::toggle;

/// macOS virtual key code of the Delete (Backspace) key: a physical key position.
const KEY_DELETE: u16 = 51;

/// Modifier keys held during a key press. Caps Lock isn't here: it only changes the case of
/// the typed characters, which [`classify`] reads from `chars`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Modifiers {
    /// ⌘
    pub(crate) command: bool,
    /// ⌃
    pub(crate) control: bool,
    /// ⌥
    pub(crate) option: bool,
    /// ⇧
    pub(crate) shift: bool,
}

impl Modifiers {
    /// The same modifiers as the shared toggle detector sees them: ⌘ and ⌥ are "another
    /// modifier" (feature 012 moved the detector to `minuxkey-frontend`).
    pub(crate) fn for_toggle(self) -> toggle::Modifiers {
        toggle::Modifiers {
            control: self.control,
            shift: self.shift,
            other: self.command || self.option,
        }
    }
}

/// Decides what a key press means for MinuxKey.
///
/// `chars` is what the key types with the current modifiers and Caps Lock (`NSEvent.characters`),
/// so `Shift`+`a` and Caps Lock+`a` both arrive as `"A"`.
pub(crate) fn classify(key_code: u16, chars: &str, modifiers: Modifiers) -> KeyInput {
    // `..` ignores the remaining field: Shift only changes `chars`.
    let Modifiers {
        command,
        control,
        option,
        ..
    } = modifiers;

    // Any ⌘, ⌃ or ⌥ combination is a shortcut or a special character: not for the engine.
    if command || control || option {
        return KeyInput::Other;
    }
    if key_code == KEY_DELETE {
        return KeyInput::Backspace;
    }
    // Exactly one ASCII letter or digit. `chars()` walks the string; the pattern checks "one
    // item". Digits go to the engine too (feature 010): VNI types tones with them, and in Telex
    // the engine itself says they end the word.
    let mut iter = chars.chars();
    match (iter.next(), iter.next()) {
        (Some(key), None) if key.is_ascii_alphanumeric() => KeyInput::Char(key),
        _ => KeyInput::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Modifiers = Modifiers {
        command: false,
        control: false,
        option: false,
        shift: false,
    };
    const SHIFT: Modifiers = Modifiers {
        shift: true,
        ..NONE
    };
    const CONTROL_SHIFT: Modifiers = Modifiers {
        control: true,
        shift: true,
        ..NONE
    };

    // Key codes of a few keys (US layout positions).
    const KEY_SPACE: u16 = 49;
    const KEY_A: u16 = 0;
    const KEY_E: u16 = 14;
    const KEY_S: u16 = 1;
    const KEY_1: u16 = 18;
    const KEY_RETURN: u16 = 36;
    const KEY_TAB: u16 = 48;
    const KEY_ESCAPE: u16 = 53;
    const KEY_LEFT: u16 = 123;
    const KEY_PERIOD: u16 = 47;

    #[test]
    fn letters_keep_their_case() {
        assert_eq!(classify(KEY_A, "a", NONE), KeyInput::Char('a'));
        assert_eq!(classify(KEY_A, "A", SHIFT), KeyInput::Char('A'));
        // Caps Lock: no modifier flag here, but the character is uppercase.
        assert_eq!(classify(KEY_A, "A", NONE), KeyInput::Char('A'));
    }

    #[test]
    fn digits_go_to_the_engine() {
        // Feature 010: VNI types tones with digits; in Telex the engine ends the word on them.
        assert_eq!(classify(KEY_1, "1", NONE), KeyInput::Char('1'));
        assert_eq!(classify(KEY_1, "!", SHIFT), KeyInput::Other);
    }

    #[test]
    fn delete_is_backspace_only_without_modifiers() {
        assert_eq!(classify(KEY_DELETE, "\u{7f}", NONE), KeyInput::Backspace);
        // ⌥⌫ deletes a word in the app; ⌘⌫ deletes a line: leave them to the app.
        let option = Modifiers {
            option: true,
            ..NONE
        };
        let command = Modifiers {
            command: true,
            ..NONE
        };
        assert_eq!(classify(KEY_DELETE, "\u{7f}", option), KeyInput::Other);
        assert_eq!(classify(KEY_DELETE, "\u{7f}", command), KeyInput::Other);
    }

    #[test]
    fn space_with_modifiers_is_other() {
        // ⌃⇧Space is macOS's input-source switch (with Shift): never the toggle.
        assert_eq!(classify(KEY_SPACE, " ", CONTROL_SHIFT), KeyInput::Other);
        assert_eq!(classify(KEY_SPACE, " ", NONE), KeyInput::Other);
    }

    #[test]
    fn shortcuts_and_option_characters_are_other() {
        let command = Modifiers {
            command: true,
            ..NONE
        };
        let control = Modifiers {
            control: true,
            ..NONE
        };
        let option = Modifiers {
            option: true,
            ..NONE
        };
        assert_eq!(classify(KEY_S, "s", command), KeyInput::Other); // ⌘S
        assert_eq!(classify(KEY_A, "\u{1}", control), KeyInput::Other); // ⌃A
        assert_eq!(classify(KEY_E, "´", option), KeyInput::Other); // ⌥e dead key
    }

    #[test]
    fn non_letters_are_other() {
        for (code, chars) in [
            (KEY_SPACE, " "),
            (KEY_PERIOD, "."),
            (KEY_RETURN, "\r"),
            (KEY_TAB, "\t"),
            (KEY_ESCAPE, "\u{1b}"),
            (KEY_LEFT, "\u{f702}"), // arrow keys type private-use characters
            (KEY_A, ""),            // no characters at all
            (KEY_A, "é"),           // a non-ASCII letter (another layout)
            (KEY_A, "ab"),          // more than one character
        ] {
            assert_eq!(
                classify(code, chars, NONE),
                KeyInput::Other,
                "{code} {chars:?}"
            );
        }
    }
}
