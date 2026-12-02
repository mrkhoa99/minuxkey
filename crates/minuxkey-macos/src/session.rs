//! Pure key routing between the macOS adapter and the engine (specs/005-…/contracts/session.md).
//!
//! A [`Session`] belongs to one text field. The adapter describes each key press as a
//! [`KeyInput`]; the session feeds it to `minuxkey_core::Engine` and answers with a [`Response`]:
//! what to show or insert, and whether the app should still see the key. It knows no Vietnamese
//! rule (constitution I): everything about letters comes from the engine.
//!
//! No `objc2` here, so this file compiles and is tested on every OS.

use minuxkey_core::{BACKSPACE, Config, Engine, KeyOutcome};

/// One key press, as far as MinuxKey cares (data-model.md, "KeyInput").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyInput {
    /// An ASCII letter or digit typed without ⌘, ⌃ or ⌥. A letter already has its case. The
    /// engine decides whether it belongs to the word (a digit does in VNI, not in Telex).
    Char(char),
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
    /// The settings `engine` was built with (feature 010).
    config: Config,
}

impl Session {
    /// A session with an empty word and the engine's default settings (restore on, FR-010).
    pub(crate) fn new() -> Self {
        Session {
            engine: Engine::new(),
            config: Config::default(),
        }
    }

    /// Handles one key. `enabled` is the global Vietnamese mode and `config` the current
    /// settings (feature 010). Each arm is one row of the key-handling table in data-model.md.
    pub(crate) fn handle(&mut self, key: KeyInput, enabled: bool, config: Config) -> Response {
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
            (KeyInput::Char(key), true) => self.edit(key, config),
            (KeyInput::Backspace, true) => self.edit(BACKSPACE, config),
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

    /// Feeds a letter, a digit or Backspace to the engine.
    fn edit(&mut self, key: char, config: Config) -> Response {
        // Feature 010 (research R3): new settings take effect only between words, so a word
        // in progress always finishes the way it started. `Config` is `Copy`, so comparing and
        // storing it copies two small enums and a `bool`, no allocation.
        if config != self.config && self.engine.preedit().is_empty() {
            self.engine = Engine::with_config(config);
            self.config = config;
        }
        match self.engine.process_key(key) {
            // The word changed: show it (an empty word clears the marked text).
            KeyOutcome::Composing => Response {
                actions: vec![ClientAction::SetMarked(self.engine.preedit())],
                consumed: true,
                toggled: false,
            },
            // The key ended the word (a digit in Telex), or Backspace found no word: commit
            // what there is, and let the app handle the key itself (FR-004).
            KeyOutcome::WordEnded { word, .. } => Response {
                actions: if word.is_empty() {
                    Vec::new()
                } else {
                    vec![ClientAction::Insert(word)]
                },
                ..Response::default()
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ClientAction::{Insert, SetMarked};
    use minuxkey_core::{Config, InputMethod, ToneStyle};

    /// The 005 behavior: Telex, new style, restore on.
    const TELEX: Config = Config {
        restore: true,
        method: InputMethod::Telex,
        tone_style: ToneStyle::New,
    };
    const TELEX_OLD: Config = Config {
        tone_style: ToneStyle::Old,
        ..TELEX
    };
    const VNI: Config = Config {
        method: InputMethod::Vni,
        ..TELEX
    };
    const VNI_OLD: Config = Config {
        method: InputMethod::Vni,
        ..TELEX_OLD
    };

    fn marked(text: &str) -> Vec<ClientAction> {
        vec![SetMarked(text.to_string())]
    }

    fn inserted(text: &str) -> Vec<ClientAction> {
        vec![Insert(text.to_string())]
    }

    /// Types each char of `keys` as a `Char` (Vietnamese on, Telex) and returns the last response.
    fn type_letters(session: &mut Session, keys: &str) -> Response {
        type_with(session, keys, TELEX)
    }

    /// Types each char of `keys` with `config` and returns the last response.
    fn type_with(session: &mut Session, keys: &str, config: Config) -> Response {
        let mut last = Response::default();
        for key in keys.chars() {
            last = session.handle(KeyInput::Char(key), true, config);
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
        let response = session.handle(KeyInput::Other, true, TELEX);
        assert_eq!(response.actions, inserted("keep")); // `kêp` is restored (004)
        assert!(!response.consumed);
    }

    #[test]
    fn other_key_with_no_word_does_nothing() {
        let mut session = Session::new();
        let response = session.handle(KeyInput::Other, true, TELEX);
        assert_eq!(response, Response::default()); // never `Insert("")`
    }

    #[test]
    fn backspace_edits_the_word() {
        let mut session = Session::new();
        type_letters(&mut session, "tieeng");
        let response = session.handle(KeyInput::Backspace, true, TELEX);
        assert_eq!(response.actions, marked("tiên"));
        assert!(response.consumed);
    }

    #[test]
    fn backspace_that_empties_the_word_clears_the_marked_text() {
        let mut session = Session::new();
        type_letters(&mut session, "a");
        let response = session.handle(KeyInput::Backspace, true, TELEX);
        assert_eq!(response.actions, marked(""));
        assert!(response.consumed);
    }

    #[test]
    fn backspace_with_no_word_reaches_the_app() {
        let mut session = Session::new();
        let response = session.handle(KeyInput::Backspace, true, TELEX);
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
        let response = session.handle(KeyInput::Toggle, true, TELEX);
        assert_eq!(response.actions, inserted("hoà"));
        assert!(response.consumed);
        assert!(response.toggled);
        // Also when Vietnamese is off.
        let response = session.handle(KeyInput::Toggle, false, TELEX);
        assert_eq!(response.actions, vec![]);
        assert!(response.consumed && response.toggled);
    }

    #[test]
    fn when_off_every_key_but_toggle_reaches_the_app_untouched() {
        let mut session = Session::new();
        for key in [
            KeyInput::Char('a'),
            KeyInput::Char('s'),
            KeyInput::Backspace,
            KeyInput::Other,
        ] {
            assert_eq!(
                session.handle(key, false, TELEX),
                Response::default(),
                "{key:?}"
            );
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
        let response = session.handle(KeyInput::Char('x'), false, TELEX);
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
            let response = session.handle(KeyInput::Other, true, TELEX);
            let expected = minuxkey_core::transform_text(word);
            assert_eq!(response.actions, inserted(&expected), "{word}");
        }
    }

    // ── Feature 010: settings ──────────────────────────────────────────────────────────────

    #[test]
    fn the_us1_table_through_the_session() {
        // (config, keys, expected committed text) from spec US1.
        let rows = [
            (TELEX, "hoaf", "hoà"),
            (TELEX_OLD, "hoaf", "hòa"),
            (VNI, "tieng61", "tiếng"),
            (VNI, "hoa2", "hoà"),
            (VNI_OLD, "hoa2", "hòa"),
        ];
        for (config, keys, expected) in rows {
            let mut session = Session::new();
            type_with(&mut session, keys, config);
            let response = session.handle(KeyInput::Other, true, config);
            assert_eq!(response.actions, inserted(expected), "{keys} {config:?}");
        }
    }

    #[test]
    fn vni_digits_compose_and_telex_digits_end_the_word() {
        let mut session = Session::new();
        assert_eq!(
            type_with(&mut session, "tieng61", VNI).actions,
            marked("tiếng")
        );
        // In Telex a digit ends the word: commit it, and the app types the digit itself.
        let mut session = Session::new();
        type_letters(&mut session, "nawm");
        let response = session.handle(KeyInput::Char('2'), true, TELEX);
        assert_eq!(response.actions, inserted("năm"));
        assert!(!response.consumed);
        // A digit with no word in progress: nothing to do, the app types it.
        let response = session.handle(KeyInput::Char('2'), true, TELEX);
        assert_eq!(response, Response::default());
    }

    #[test]
    fn vni_numbers_stay_numbers() {
        let mut session = Session::new();
        type_with(&mut session, "2024", VNI);
        let response = session.handle(KeyInput::Other, true, VNI);
        assert_eq!(response.actions, inserted("2024"));
    }

    #[test]
    fn a_change_mid_word_waits_for_the_next_word() {
        let mut session = Session::new();
        type_letters(&mut session, "tiee");
        // The method changes to VNI while `tiê` is in progress: the word stays Telex.
        let response = session.handle(KeyInput::Char('n'), true, VNI);
        assert_eq!(response.actions, marked("tiên"));
        let response = session.handle(KeyInput::Other, true, VNI);
        assert_eq!(response.actions, inserted("tiên"));
        // The next word uses VNI.
        assert_eq!(
            type_with(&mut session, "tieng61", VNI).actions,
            marked("tiếng")
        );
    }

    #[test]
    fn a_change_with_no_word_applies_to_the_next_letter() {
        let mut session = Session::new();
        type_letters(&mut session, "a");
        session.handle(KeyInput::Backspace, true, TELEX); // the word is empty again
        assert_eq!(type_with(&mut session, "a1", VNI).actions, marked("á"));
    }
}
