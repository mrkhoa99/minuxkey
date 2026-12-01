//! Pure key routing between the macOS adapter and the engine (specs/005-…/contracts/session.md).
//!
//! A [`Session`] belongs to one text field. The adapter describes each key press as a
//! [`KeyInput`]; the session feeds it to `minuxkey_core::Engine` and answers with a [`Response`]:
//! what to show or insert, and whether the app should still see the key. It knows no Vietnamese
//! rule (constitution I): everything about letters comes from the engine.
//!
//! No `objc2` here, so this file compiles and is tested on every OS.

use minuxkey_core::{BACKSPACE, Engine, KeyOutcome};

/// One key press, as far as MinuxKey cares (data-model.md, "KeyInput").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyInput {
    /// An ASCII letter typed without ⌘, ⌃ or ⌥. The `char` already has its case.
    Letter(char),
    /// The Delete (Backspace) key, without modifiers.
    Backspace,
    /// ⌃⇧ pressed and released alone: turn Vietnamese on or off.
    Toggle,
    /// Anything else: space, digits, punctuation, Return, Tab, Escape, arrows, shortcuts.
    Other,
}

/// Something the adapter must do to the text field, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ClientAction {
    /// Show this text as the word being typed (underlined); `""` removes it.
    SetMarked(String),
    /// Commit this text into the document (it replaces the marked text).
    Insert(String),
}

/// The session's answer to one key (or to a commit).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Response {
    /// Actions to apply, in order.
    pub(crate) actions: Vec<ClientAction>,
    /// `true`: the app never sees the key. `false`: the app handles it after the actions.
    pub(crate) consumed: bool,
    /// The Vietnamese/English mode must flip.
    pub(crate) toggled: bool,
}

/// The word in progress in one text field.
#[derive(Debug, Default)]
pub(crate) struct Session {
    engine: Engine,
}

impl Session {
    /// A session with an empty word and the engine's default settings (restore on, FR-010).
    pub(crate) fn new() -> Self {
        Session {
            engine: Engine::new(),
        }
    }

    /// Handles one key. `enabled` is the global Vietnamese mode. Each arm is one row of the
    /// key-handling table in data-model.md.
    pub(crate) fn handle(&mut self, key: KeyInput, enabled: bool) -> Response {
        match (key, enabled) {
            // ⌃⇧ works in both modes: finish the word, then flip the mode.
            (KeyInput::Toggle, _) => Response {
                consumed: true,
                toggled: true,
                ..self.commit()
            },
            // Vietnamese off: MinuxKey stays out of the way. A word left over from before the
            // switch (the menu-bar toggle has no text field to commit into) is committed first.
            (_, false) => self.commit(),
            (KeyInput::Letter(key), true) => self.edit(key),
            (KeyInput::Backspace, true) => self.edit(BACKSPACE),
            // A word-ending key: commit, and let the app handle the key itself (FR-003, FR-006).
            (KeyInput::Other, true) => self.commit(),
        }
    }

    /// Commits the word in progress (focus loss, deactivation), with the restore check.
    /// Not consumed: there is no key, or the key still goes to the app.
    pub(crate) fn commit(&mut self) -> Response {
        let word = self.engine.commit();
        Response {
            // An empty word inserts nothing at all, not `Insert("")`.
            actions: if word.is_empty() {
                Vec::new()
            } else {
                vec![ClientAction::Insert(word)]
            },
            ..Response::default()
        }
    }

    /// Forgets the word in progress without committing it: the app discarded it.
    pub(crate) fn cancel(&mut self) {
        self.engine.reset();
    }

    /// Feeds a letter or Backspace to the engine.
    fn edit(&mut self, key: char) -> Response {
        match self.engine.process_key(key) {
            // The word changed: show it (an empty word clears the marked text).
            KeyOutcome::Composing => Response {
                actions: vec![ClientAction::SetMarked(self.engine.preedit())],
                consumed: true,
                toggled: false,
            },
            // Only Backspace on an empty word gets here: let the app delete (FR-004).
            KeyOutcome::WordEnded { .. } => Response::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ClientAction::{Insert, SetMarked};

    fn marked(text: &str) -> Vec<ClientAction> {
        vec![SetMarked(text.to_string())]
    }

    fn inserted(text: &str) -> Vec<ClientAction> {
        vec![Insert(text.to_string())]
    }

    /// Types each char of `keys` as a `Letter` (Vietnamese on) and returns the last response.
    fn type_letters(session: &mut Session, keys: &str) -> Response {
        let mut last = Response::default();
        for key in keys.chars() {
            last = session.handle(KeyInput::Letter(key), true);
        }
        last
    }

    #[test]
    fn letters_show_the_engines_word_as_marked_text() {
        let mut session = Session::new();
        let response = type_letters(&mut session, "vieetj");
        assert_eq!(response.actions, marked("việt"));
        assert!(response.consumed);
        assert!(!response.toggled);
    }

    #[test]
    fn other_key_commits_with_restore_and_reaches_the_app() {
        let mut session = Session::new();
        type_letters(&mut session, "keep");
        let response = session.handle(KeyInput::Other, true);
        assert_eq!(response.actions, inserted("keep")); // `kêp` is restored (004)
        assert!(!response.consumed);
    }

    #[test]
    fn other_key_with_no_word_does_nothing() {
        let mut session = Session::new();
        let response = session.handle(KeyInput::Other, true);
        assert_eq!(response, Response::default()); // never `Insert("")`
    }

    #[test]
    fn backspace_edits_the_word() {
        let mut session = Session::new();
        type_letters(&mut session, "tieeng");
        let response = session.handle(KeyInput::Backspace, true);
        assert_eq!(response.actions, marked("tiên"));
        assert!(response.consumed);
    }

    #[test]
    fn backspace_that_empties_the_word_clears_the_marked_text() {
        let mut session = Session::new();
        type_letters(&mut session, "a");
        let response = session.handle(KeyInput::Backspace, true);
        assert_eq!(response.actions, marked(""));
        assert!(response.consumed);
    }

    #[test]
    fn backspace_with_no_word_reaches_the_app() {
        let mut session = Session::new();
        let response = session.handle(KeyInput::Backspace, true);
        assert_eq!(response, Response::default());
    }

    #[test]
    fn commit_inserts_the_word_with_restore() {
        let mut session = Session::new();
        type_letters(&mut session, "keep");
        assert_eq!(session.commit().actions, inserted("keep"));
        // The word is gone afterwards.
        assert_eq!(session.commit(), Response::default());
    }

    #[test]
    fn toggle_commits_is_consumed_and_flips_the_mode() {
        let mut session = Session::new();
        type_letters(&mut session, "hoaf");
        let response = session.handle(KeyInput::Toggle, true);
        assert_eq!(response.actions, inserted("hoà"));
        assert!(response.consumed);
        assert!(response.toggled);
        // Also when Vietnamese is off.
        let response = session.handle(KeyInput::Toggle, false);
        assert_eq!(response.actions, vec![]);
        assert!(response.consumed && response.toggled);
    }

    #[test]
    fn when_off_every_key_but_toggle_reaches_the_app_untouched() {
        let mut session = Session::new();
        for key in [
            KeyInput::Letter('a'),
            KeyInput::Letter('s'),
            KeyInput::Backspace,
            KeyInput::Other,
        ] {
            assert_eq!(session.handle(key, false), Response::default(), "{key:?}");
        }
    }

    #[test]
    fn cancel_forgets_the_word_without_inserting_it() {
        let mut session = Session::new();
        type_letters(&mut session, "chaof");
        session.cancel();
        assert_eq!(session.commit(), Response::default());
        // The next letter starts a new word.
        assert_eq!(type_letters(&mut session, "b").actions, marked("b"));
    }

    #[test]
    fn a_word_left_when_switched_off_is_committed_by_the_next_key() {
        let mut session = Session::new();
        type_letters(&mut session, "vieetj");
        // The mode was turned off from the menu bar: the next key commits, and reaches the app.
        let response = session.handle(KeyInput::Letter('x'), false);
        assert_eq!(response.actions, inserted("việt"));
        assert!(!response.consumed);
    }

    #[test]
    fn a_typed_word_is_exactly_what_the_engine_makes() {
        // Constitution I: the session adds no rule. Words from the 001–004 tables.
        let words = [
            "vieetj", "tieengs", "dduowcj", "nguowif", "khuyur", "quoocs", "giuwax", "hoaf",
            "tuaafn", "ruwowuj", "text", "class", "fix", "keep", "address", "hass", "bosss",
            "cofffee", "Quynhf", "quowr", "VIEETJ", "mix", "aa", "ddc",
        ];
        for word in words {
            let mut session = Session::new();
            type_letters(&mut session, word);
            let response = session.handle(KeyInput::Other, true);
            let expected = minuxkey_core::transform_text(word);
            assert_eq!(response.actions, inserted(&expected), "{word}");
        }
    }
}
