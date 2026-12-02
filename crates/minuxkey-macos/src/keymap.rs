//! Classifies a key press into a [`KeyInput`] (data-model.md, "KeyInput").
//!
//! Pure Rust on plain values (key code, typed characters, modifier flags), so it is tested on
//! every OS. `imk/event.rs` reads these values from an `NSEvent` and calls [`classify`].

use crate::session::KeyInput;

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

/// Recognizes the on/off shortcut: Control+Shift pressed together and released quickly, with no
/// other key in between (spec clarification Q1, amended during implementation: ⌃⇧Space never
/// reaches an input method because macOS treats it as its own ⌃Space input-source switch).
///
/// A small state machine. `flags_changed` gets every modifier change, with the event's time in
/// seconds; [`ToggleDetector::cancel`] is called for anything else (a key, a click, focus loss).
/// The time limit guards against shortcuts that other apps catch before MinuxKey sees the key
/// (a launcher's ⌃⇧K): those are rarely a quick tap of ⌃⇧ alone.
#[derive(Debug, Default)]
pub(crate) struct ToggleDetector {
    /// When exactly ⌃⇧ became held (seconds), if no other key came since.
    armed_at: Option<f64>,
}

/// The longest ⌃⇧ may be held for it to count as the toggle, in seconds.
pub(crate) const TOGGLE_MAX_HOLD: f64 = 0.6;

impl ToggleDetector {
    /// The modifiers changed at `time` (seconds). Returns `true` when the shortcut is complete.
    pub(crate) fn flags_changed(&mut self, modifiers: Modifiers, time: f64) -> bool {
        // ⌘ or ⌥ joining in makes it some other shortcut.
        if modifiers.command || modifiers.option {
            self.cancel();
            return false;
        }
        match (modifiers.control, modifiers.shift) {
            // Both held: ready (keep the first time if it was already armed).
            (true, true) => {
                self.armed_at.get_or_insert(time);
                false
            }
            // Both released: fire if armed recently enough, and start over either way.
            // `Option::take` returns the value and leaves `None` behind.
            (false, false) => self
                .armed_at
                .take()
                .is_some_and(|start| time - start <= TOGGLE_MAX_HOLD),
            // One still held (⌃⇧ released one at a time, or only one pressed): wait.
            _ => false,
        }
    }

    /// Something else happened (a key, a mouse click, focus moved away): not the toggle.
    pub(crate) fn cancel(&mut self) {
        self.armed_at = None;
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

    /// Test helper: all changes 0.1 s apart, well within the time limit.
    trait At {
        fn flags_changed_at(&mut self, modifiers: Modifiers) -> bool;
    }
    impl At for ToggleDetector {
        fn flags_changed_at(&mut self, modifiers: Modifiers) -> bool {
            self.flags_changed(modifiers, 0.1)
        }
    }

    #[test]
    fn holding_control_shift_too_long_is_not_the_toggle() {
        let mut detector = ToggleDetector::default();
        detector.flags_changed(CONTROL_SHIFT, 1.0);
        assert!(!detector.flags_changed(NONE, 1.0 + TOGGLE_MAX_HOLD + 0.1));
        detector.flags_changed(CONTROL_SHIFT, 5.0);
        assert!(detector.flags_changed(NONE, 5.0 + TOGGLE_MAX_HOLD - 0.1));
    }

    #[test]
    fn a_click_or_focus_change_cancels_the_toggle() {
        let mut detector = ToggleDetector::default();
        detector.flags_changed(CONTROL_SHIFT, 1.0);
        detector.cancel(); // ⌃⇧-click, or focus moved to another field
        assert!(!detector.flags_changed(NONE, 1.1));
    }

    fn control() -> Modifiers {
        Modifiers {
            control: true,
            ..NONE
        }
    }

    #[test]
    fn control_shift_alone_toggles_on_release() {
        let mut detector = ToggleDetector::default();
        assert!(!detector.flags_changed_at(control()));
        assert!(!detector.flags_changed_at(CONTROL_SHIFT));
        assert!(!detector.flags_changed_at(control())); // ⇧ released first
        assert!(detector.flags_changed_at(NONE)); // both up: toggle
        // Shift pressed first works too, and it fires only once.
        assert!(!detector.flags_changed_at(SHIFT));
        assert!(!detector.flags_changed_at(CONTROL_SHIFT));
        assert!(detector.flags_changed_at(NONE));
        assert!(!detector.flags_changed_at(NONE));
    }

    #[test]
    fn control_shift_with_another_key_is_not_the_toggle() {
        let mut detector = ToggleDetector::default();
        detector.flags_changed_at(CONTROL_SHIFT);
        detector.cancel(); // ⌃⇧A, ⌃⇧Tab, …
        assert!(!detector.flags_changed_at(NONE));
    }

    #[test]
    fn adding_command_or_option_cancels_the_toggle() {
        let mut detector = ToggleDetector::default();
        detector.flags_changed_at(CONTROL_SHIFT);
        detector.flags_changed_at(Modifiers {
            command: true,
            ..CONTROL_SHIFT
        });
        assert!(!detector.flags_changed_at(NONE));
        // Control alone or Shift alone never toggles.
        assert!(!detector.flags_changed_at(control()));
        assert!(!detector.flags_changed_at(NONE));
        assert!(!detector.flags_changed_at(SHIFT));
        assert!(!detector.flags_changed_at(NONE));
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
