//! The on/off shortcut: Control+Shift pressed and released alone (005 clarification Q1, amended;
//! 012 clarification Q1). Moved here from `minuxkey-macos` in 012 so Windows shares it.
//!
//! Pure Rust on plain values (which modifiers are held, and when), tested on every OS. Each
//! frontend reads the modifier state from its own key events and calls
//! [`ToggleDetector::modifiers_changed`].

/// Which modifier keys are held, as far as the toggle cares.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// Control (⌃).
    pub control: bool,
    /// Shift (⇧).
    pub shift: bool,
    /// Any other modifier that makes it a different shortcut: ⌘ or ⌥ on macOS, Alt or the
    /// Windows key on Windows.
    pub other: bool,
}

/// Recognizes the on/off shortcut: Control+Shift pressed together and released quickly, with no
/// other key in between (spec clarification Q1, amended during implementation: ⌃⇧Space never
/// reaches an input method because macOS treats it as its own ⌃Space input-source switch; Windows
/// uses the same shortcut since 012).
///
/// A small state machine. [`ToggleDetector::modifiers_changed`] gets every modifier change, with the event's time in
/// seconds; [`ToggleDetector::cancel`] is called for anything else (a key, a click, focus loss).
/// The time limit guards against shortcuts that other apps catch before MinuxKey sees the key
/// (a launcher's ⌃⇧K): those are rarely a quick tap of ⌃⇧ alone.
#[derive(Debug, Default)]
pub struct ToggleDetector {
    /// When exactly ⌃⇧ became held (seconds), if no other key came since.
    armed_at: Option<f64>,
}

/// The longest ⌃⇧ may be held for it to count as the toggle, in seconds.
pub const TOGGLE_MAX_HOLD: f64 = 0.6;

impl ToggleDetector {
    /// The modifiers changed at `time` (seconds). Returns `true` when the shortcut is complete.
    pub fn modifiers_changed(&mut self, modifiers: Modifiers, time: f64) -> bool {
        // Another modifier joining in (⌘/⌥ on macOS, Alt/Win on Windows) makes it some other
        // shortcut.
        if modifiers.other {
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
    pub fn cancel(&mut self) {
        self.armed_at = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Modifiers = Modifiers {
        control: false,
        shift: false,
        other: false,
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

    /// Test helper: all changes 0.1 s apart, well within the time limit.
    trait At {
        fn modifiers_changed_at(&mut self, modifiers: Modifiers) -> bool;
    }
    impl At for ToggleDetector {
        fn modifiers_changed_at(&mut self, modifiers: Modifiers) -> bool {
            self.modifiers_changed(modifiers, 0.1)
        }
    }

    fn control() -> Modifiers {
        Modifiers {
            control: true,
            ..NONE
        }
    }

    #[test]
    fn holding_control_shift_too_long_is_not_the_toggle() {
        let mut detector = ToggleDetector::default();
        detector.modifiers_changed(CONTROL_SHIFT, 1.0);
        assert!(!detector.modifiers_changed(NONE, 1.0 + TOGGLE_MAX_HOLD + 0.1));
        detector.modifiers_changed(CONTROL_SHIFT, 5.0);
        assert!(detector.modifiers_changed(NONE, 5.0 + TOGGLE_MAX_HOLD - 0.1));
    }

    #[test]
    fn a_click_or_focus_change_cancels_the_toggle() {
        let mut detector = ToggleDetector::default();
        detector.modifiers_changed(CONTROL_SHIFT, 1.0);
        detector.cancel(); // ⌃⇧-click, or focus moved to another field
        assert!(!detector.modifiers_changed(NONE, 1.1));
    }

    #[test]
    fn control_shift_alone_toggles_on_release() {
        let mut detector = ToggleDetector::default();
        assert!(!detector.modifiers_changed_at(control()));
        assert!(!detector.modifiers_changed_at(CONTROL_SHIFT));
        assert!(!detector.modifiers_changed_at(control())); // ⇧ released first
        assert!(detector.modifiers_changed_at(NONE)); // both up: toggle
        // Shift pressed first works too, and it fires only once.
        assert!(!detector.modifiers_changed_at(SHIFT));
        assert!(!detector.modifiers_changed_at(CONTROL_SHIFT));
        assert!(detector.modifiers_changed_at(NONE));
        assert!(!detector.modifiers_changed_at(NONE));
    }

    #[test]
    fn control_shift_with_another_key_is_not_the_toggle() {
        let mut detector = ToggleDetector::default();
        detector.modifiers_changed_at(CONTROL_SHIFT);
        detector.cancel(); // ⌃⇧A, ⌃⇧Tab, …
        assert!(!detector.modifiers_changed_at(NONE));
    }

    #[test]
    fn another_modifier_cancels_the_toggle() {
        let mut detector = ToggleDetector::default();
        detector.modifiers_changed_at(CONTROL_SHIFT);
        // ⌘ or ⌥ on macOS, Alt or Win on Windows.
        detector.modifiers_changed_at(Modifiers {
            other: true,
            ..CONTROL_SHIFT
        });
        assert!(!detector.modifiers_changed_at(NONE));
        // Control alone or Shift alone never toggles.
        assert!(!detector.modifiers_changed_at(control()));
        assert!(!detector.modifiers_changed_at(NONE));
        assert!(!detector.modifiers_changed_at(SHIFT));
        assert!(!detector.modifiers_changed_at(NONE));
    }
}
