//! The input engine: one key in, one [`KeyOutcome`] out.
//!
//! The shape follows how operating-system IME APIs work: while a word is being typed it is
//! shown as *preedit* text ([`Engine::preedit`]); a non-letter key *commits* it
//! ([`KeyOutcome::WordEnded`]). See research.md, R4, and contracts/core-api.md.

use crate::letter::Letter;
use crate::placement;
use crate::telex::{self, MarkOutcome, ToneKey};
use crate::tone::Tone;

/// The key frontends pass to [`Engine::process_key`] for Backspace (ASCII BS, U+0008).
///
/// Each platform maps its own Backspace key to this one character (the macOS frontend, the
/// command-line demo's `\b`, …), so the engine has a single, platform-independent Backspace.
pub const BACKSPACE: char = '\u{8}';

/// Result of feeding one key to the [`Engine`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyOutcome {
    /// The key was consumed into the word in progress; read [`Engine::preedit`].
    Composing,
    /// The key ended the word. Commit `word` (may be empty), then emit `key` unchanged.
    WordEnded {
        /// The finished word, rendered as precomposed Unicode text.
        word: String,
        /// The key that ended the word, to be emitted unchanged after `word`.
        key: char,
    },
}

/// Telex input engine for one text field. It holds only the current word.
///
/// ```
/// use minuxkey_core::{Engine, KeyOutcome};
///
/// let mut engine = Engine::new();
/// assert_eq!(engine.process_key('c'), KeyOutcome::Composing);
/// assert_eq!(engine.preedit(), "c");
/// assert_eq!(
///     engine.process_key(' '),
///     KeyOutcome::WordEnded { word: "c".to_string(), key: ' ' }
/// );
/// ```
#[derive(Debug, Default, Clone)]
pub struct Engine {
    // Private field: callers cannot touch it, so later features can change the
    // representation without breaking the public API.
    letters: Vec<Letter>,
    // The word's tone (feature 002). It belongs to the word, not to a letter:
    // `placement::tone_position` decides at render time which vowel shows it.
    tone: Tone,
    // Feature 003, clarification Q1: after any cancel the word is *literal*. Every further letter
    // key is added as typed, so English words like `class` can be finished (`classs` → `class`).
    literal: bool,
}

impl Engine {
    /// Creates an engine with an empty word.
    pub fn new() -> Self {
        Self::default()
    }

    /// Feeds one key to the engine. Never panics, whatever the `char`.
    ///
    /// `&mut self` means this method borrows the engine *mutably*: it may change the word,
    /// and while it runs nobody else can read or change the engine.
    pub fn process_key(&mut self, key: char) -> KeyOutcome {
        // Backspace first: BS is not an ASCII letter, so it would otherwise end the word.
        if key == BACKSPACE {
            return self.backspace();
        }
        if key.is_ascii_alphabetic() {
            // First try the key as a Telex mark on the existing letters. `&mut self.letters`
            // is a `&mut Vec<Letter>`; Rust converts it to the `&mut [Letter]` slice the
            // function asks for automatically ("deref coercion").
            // A literal word (after a cancel) takes every letter as typed.
            if self.literal {
                self.letters.push(Letter::new(key));
                return KeyOutcome::Composing;
            }
            // `match` on the enum: the compiler makes us handle every outcome.
            match telex::mark_key(&mut self.letters, key) {
                MarkOutcome::Applied => return KeyOutcome::Composing,
                // Feature 003: the mark was cancelled (`aaa` → `aa`); the key becomes a letter
                // and the word becomes literal.
                MarkOutcome::Cancelled => {
                    self.letters.push(Letter::new(key));
                    self.literal = true;
                    return KeyOutcome::Composing;
                }
                MarkOutcome::NotMark => {}
            }
            // Then as a tone key, but only if the word has a vowel to carry it (FR-007).
            // Each arm is one row of the tone-key table in specs/003-…/data-model.md.
            let has_vowel = placement::tone_position(&self.letters).is_some();
            match telex::tone_key(key) {
                // A new or different tone replaces the current one (002 FR-001, FR-004).
                Some(ToneKey::Set(tone)) if has_vowel && tone != self.tone => self.tone = tone,
                // Feature 003: the same tone key again cancels the tone and types the key
                // (`ass` → `as`). This replaces 002's "plain letter, tone kept".
                Some(ToneKey::Set(_)) if has_vowel => {
                    self.tone = Tone::None;
                    self.letters.push(Letter::new(key));
                    self.literal = true;
                }
                // `z` removes an existing tone (002 FR-005).
                Some(ToneKey::Remove) if has_vowel && self.tone != Tone::None => {
                    self.tone = Tone::None;
                }
                // Everything else is a plain letter: `z` without a tone, tone keys without a
                // vowel, other letters.
                _ => self.letters.push(Letter::new(key)),
            }
            KeyOutcome::Composing
        } else {
            let word = self.preedit();
            self.reset();
            KeyOutcome::WordEnded { word, key }
        }
    }

    /// Feature 003: Backspace removes the last character shown (clarification Q2).
    ///
    /// Every `Letter` renders as exactly one character, so "the last character shown" is simply
    /// the last letter. `Vec::pop` returns an `Option`: `None` for an empty word, never a panic.
    fn backspace(&mut self) -> KeyOutcome {
        if self.letters.pop().is_none() {
            // No word in progress: pass Backspace through to the application (FR-007).
            return KeyOutcome::WordEnded {
                word: String::new(),
                key: BACKSPACE,
            };
        }
        if self.letters.is_empty() {
            // The word is gone: start fresh, with no tone and not literal (FR-008).
            self.reset();
        } else if placement::tone_position(&self.letters).is_none() {
            // No vowel left to carry the tone (FR-006): `bá` ⌫ → `b`.
            self.tone = Tone::None;
        }
        KeyOutcome::Composing
    }

    /// The word in progress, rendered as precomposed (NFC) Unicode text.
    ///
    /// `&self` is a shared (read-only) borrow. We return an owned `String` because the
    /// rendered text does not exist inside the engine; it is built on demand.
    pub fn preedit(&self) -> String {
        // `iter()` yields `&Letter`; `collect()` builds a `String` from the `char`s.
        let tone_at = placement::tone_position(&self.letters);
        // `enumerate()` pairs each item with its index: (0, first), (1, second), ...
        self.letters
            .iter()
            .enumerate()
            .map(|(index, letter)| {
                if Some(index) == tone_at {
                    letter.to_char_with(self.tone)
                } else {
                    letter.to_char()
                }
            })
            .collect()
    }

    /// Discards the word in progress, e.g. when the text field loses focus.
    pub fn reset(&mut self) {
        self.letters.clear();
        self.tone = Tone::None;
        self.literal = false;
    }
}

/// Transforms arbitrary text as if it were typed key by key.
///
/// Each run of ASCII letters is one word; every other character passes through unchanged.
///
/// ```
/// use minuxkey_core::transform_text;
/// assert_eq!(transform_text("Hello, Bob!"), "Hello, Bob!");
/// assert_eq!(transform_text("vieetj nam"), "việt nam");
/// ```
pub fn transform_text(keys: &str) -> String {
    let mut engine = Engine::new();
    // `keys.len()` is the byte length: a good first guess for the output size.
    let mut out = String::with_capacity(keys.len());

    // `&str` is a borrowed view of UTF-8 text; `.chars()` walks it one Unicode `char` at a time.
    for key in keys.chars() {
        // `if let` runs the block only when the value matches this pattern.
        if let KeyOutcome::WordEnded { word, key } = engine.process_key(key) {
            out.push_str(&word);
            out.push(key);
        }
    }
    // The text may end in the middle of a word: commit it too.
    out.push_str(&engine.preedit());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_pass_through_unchanged() {
        assert_eq!(transform_text("abc"), "abc");
        // No Telex key follows a vowel here (`world` would get a tone: `r` is hỏi).
        assert_eq!(transform_text("Hello, Bob!"), "Hello, Bob!");
    }

    #[test]
    fn empty_input_gives_empty_output() {
        assert_eq!(transform_text(""), "");
    }

    #[test]
    fn non_ascii_and_digits_pass_through() {
        assert_eq!(transform_text("é1 ñ"), "é1 ñ");
    }

    #[test]
    fn preedit_reflects_every_key_typed_so_far() {
        let mut engine = Engine::new();
        let mut seen = Vec::new();
        for key in "Chao".chars() {
            assert_eq!(engine.process_key(key), KeyOutcome::Composing);
            seen.push(engine.preedit());
        }
        assert_eq!(seen, ["C", "Ch", "Cha", "Chao"]);
    }

    #[test]
    fn non_letter_ends_the_word_and_clears_it() {
        let mut engine = Engine::new();
        engine.process_key('h');
        engine.process_key('i');
        assert_eq!(
            engine.process_key('!'),
            KeyOutcome::WordEnded {
                word: "hi".to_string(),
                key: '!'
            }
        );
        assert_eq!(engine.preedit(), "");
    }

    #[test]
    fn non_letter_on_empty_word_returns_empty_word() {
        let mut engine = Engine::new();
        assert_eq!(
            engine.process_key(' '),
            KeyOutcome::WordEnded {
                word: String::new(),
                key: ' '
            }
        );
    }

    #[test]
    fn reset_discards_the_word() {
        let mut engine = Engine::new();
        engine.process_key('a');
        engine.reset();
        assert_eq!(engine.preedit(), "");
    }
}
