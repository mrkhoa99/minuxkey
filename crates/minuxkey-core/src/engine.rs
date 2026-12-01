//! The input engine: one key in, one [`KeyOutcome`] out.
//!
//! The shape follows how operating-system IME APIs work: while a word is being typed it is
//! shown as *preedit* text ([`Engine::preedit`]); a non-letter key *commits* it
//! ([`KeyOutcome::WordEnded`]). See research.md, R4, and contracts/core-api.md.

use crate::letter::Letter;
use crate::telex;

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
        if key.is_ascii_alphabetic() {
            // First try the key as a Telex mark on the existing letters. `&mut self.letters`
            // is a `&mut Vec<Letter>`; Rust converts it to the `&mut [Letter]` slice the
            // function asks for automatically ("deref coercion").
            if !telex::apply_mark_key(&mut self.letters, key) {
                self.letters.push(Letter::new(key));
            }
            KeyOutcome::Composing
        } else {
            let word = self.preedit();
            self.letters.clear();
            KeyOutcome::WordEnded { word, key }
        }
    }

    /// The word in progress, rendered as precomposed (NFC) Unicode text.
    ///
    /// `&self` is a shared (read-only) borrow. We return an owned `String` because the
    /// rendered text does not exist inside the engine; it is built on demand.
    pub fn preedit(&self) -> String {
        // `iter()` yields `&Letter`; `collect()` builds a `String` from the `char`s.
        self.letters.iter().map(|letter| letter.to_char()).collect()
    }

    /// Discards the word in progress, e.g. when the text field loses focus.
    pub fn reset(&mut self) {
        self.letters.clear();
    }
}

/// Transforms arbitrary text as if it were typed key by key.
///
/// Each run of ASCII letters is one word; every other character passes through unchanged.
///
/// ```
/// use minuxkey_core::transform_text;
/// assert_eq!(transform_text("Hello, world!"), "Hello, world!");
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
        assert_eq!(transform_text("Hello, world!"), "Hello, world!");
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
