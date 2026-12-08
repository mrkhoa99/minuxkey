//! The input engine: one key in, one [`KeyOutcome`] out.
//!
//! The shape follows how operating-system IME APIs work: while a word is being typed it is
//! shown as *preedit* text ([`Engine::preedit`]); a non-letter key *commits* it
//! ([`KeyOutcome::WordEnded`]). See research.md, R4, and contracts/core-api.md.

use crate::letter::Letter;
use crate::marks::{self, MarkOutcome, MarkPlacement};
use crate::method::InputMethod;
use crate::placement::{self, SplitToneTarget, ToneStyle};
use crate::spelling;
use crate::tone::{Tone, ToneKey};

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

/// Engine settings, passed in as plain data (constitution principle I).
///
/// Set one field and take the rest from the defaults with *struct update syntax*; this keeps
/// compiling when later features add fields:
///
/// ```
/// use minuxkey_core::Config;
///
/// let telex_only = Config { restore: false, ..Config::default() };
/// assert!(!telex_only.restore);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    /// Give back the typed keys for words that can't be Vietnamese (feature 004), so `text`
    /// stays `text`. Default: `true`.
    pub restore: bool,
    /// The typing method (feature 008). Default: [`InputMethod::Telex`].
    pub method: InputMethod,
    /// Where the tone goes in open `oa`, `oe`, `uy` (feature 009). Default: [`ToneStyle::New`].
    pub tone_style: ToneStyle,
    /// Where a letter-mark key may put its mark (feature 016). Default: [`MarkPlacement::Free`].
    pub placement: MarkPlacement,
    /// Where the tone goes when the word's vowels are split by consonants (feature 016).
    /// Default: [`SplitToneTarget::FirstGroup`].
    pub split_tone: SplitToneTarget,
}

impl Config {
    /// The default settings: restore on, Telex, new style, free placement, tone on the first
    /// group of split vowels (feature 016 research R2).
    ///
    /// A `const` is a value the compiler knows at compile time, so it can be used where
    /// `Config::default()` can't: inside another `const` (trait methods such as `default()`
    /// can't be called there). Tests build their settings from it with struct update syntax,
    /// `Config { restore: false, ..Config::DEFAULT }`, which keeps compiling when fields are
    /// added.
    pub const DEFAULT: Config = Config {
        restore: true,
        method: InputMethod::Telex,
        tone_style: ToneStyle::New,
        placement: MarkPlacement::Free,
        split_tone: SplitToneTarget::FirstGroup,
    };
}

// `Default` is the standard trait for "a sensible starting value". We write it by hand because
// `#[derive(Default)]` would pick `false` for the `bool`; it returns the one `DEFAULT` above.
impl Default for Config {
    fn default() -> Self {
        Config::DEFAULT
    }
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
    // Feature 004 needs to know *why* a word is literal, so this is an enum, not a `bool`.
    mode: Mode,
    // Settings for this engine, fixed for its lifetime. `reset()` keeps them.
    config: Config,
    // Feature 004: the keys of the word in progress, as typed (FR-001). Cleared with the word.
    keys: Vec<char>,
    // Feature 016 (research R5): with `SplitToneTarget::PlainLetter`, set once the word's vowels
    // split; tone keys are then plain letters (or digits) for the rest of the word.
    tone_keys_literal: bool,
    // Feature 016: how many letters the word had when it became literal (a cancel, 003, or a
    // digit with nothing to change, 008). "Keep what is shown": with the tone on the *last* vowel
    // group, letters typed after that point must not pull the tone to a new group (`u1` `6` `y`
    // stays `ú6y`). `None` while the word follows the method's rules.
    literal_from: Option<usize>,
}

/// How letter keys are handled in the word in progress.
///
/// "Make illegal states unrepresentable": two `bool`s (`literal`, `restored`) would allow four
/// combinations, one meaningless. An enum allows exactly the real states, and every `match` on
/// it must handle each one.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// The input method's rules apply (001–003, 008).
    #[default]
    Normal,
    /// A mark or tone was cancelled (003): letter keys are added as typed, and the word is
    /// never restored (004 clarification Q1).
    Cancelled,
    /// The word could not be Vietnamese and now shows the typed keys (004): letter keys are
    /// added as typed.
    Restored,
    /// VNI (008): a digit had nothing to change and was typed as itself (`h2`, `ba0`). Keys are
    /// added as typed and the word is never restored, as after a cancel; but unlike a cancel,
    /// Backspace over the last such digit makes the word `Normal` again (`h2` ⌫ `a1` → `há`).
    Digit,
}

impl Engine {
    /// Creates an engine with an empty word and the default [`Config`].
    pub fn new() -> Self {
        Self::with_config(Config::default())
    }

    /// Creates an engine with an empty word and the given settings.
    pub fn with_config(config: Config) -> Self {
        // Struct update syntax again: `config` from the argument, every other field default.
        Engine {
            config,
            ..Engine::default()
        }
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
        if self.config.method.is_word_key(key) {
            // Feature 004: remember every letter key as typed (FR-001). This lives only as long
            // as the word and is never logged or stored (FR-011, constitution IV).
            self.keys.push(key);
            // `match` on `Mode`: the compiler makes us say what each state does.
            match self.mode {
                Mode::Normal => {
                    self.apply_key(key);
                    // Feature 007: `uơ` or `ươ`, depending on what follows the `o` now.
                    placement::normalize_uo_horn(&mut self.letters);
                    self.restore_if_hopeless();
                    self.split_plain_letters();
                }
                // A literal word (after a cancel or a restore) takes every letter as typed.
                Mode::Cancelled | Mode::Restored | Mode::Digit => {
                    self.letters.push(Letter::new(key))
                }
            }
            KeyOutcome::Composing
        } else {
            let word = self.finished_word();
            self.reset();
            KeyOutcome::WordEnded { word, key }
        }
    }

    /// The 001–003 rules for one word key in a `Normal` word, with the method's key meanings.
    fn apply_key(&mut self, key: char) {
        let method = self.config.method;
        // First try the key as a Telex mark on the existing letters. `&mut self.letters`
        // is a `&mut Vec<Letter>`; Rust converts it to the `&mut [Letter]` slice the
        // function asks for automatically ("deref coercion").
        let outcome = match method.mark_action(key) {
            Some(action) => {
                let free_circumflex = method.free_circumflex(self.tone);
                marks::apply(
                    &mut self.letters,
                    action,
                    free_circumflex,
                    self.config.placement,
                )
            }
            None => MarkOutcome::NotMark,
        };
        match outcome {
            MarkOutcome::Applied => return,
            // Feature 003: the mark was cancelled (`aaa` → `aa`); the key becomes a letter
            // and the word becomes literal.
            MarkOutcome::Cancelled => {
                self.literal_from = Some(self.letters.len());
                self.letters.push(Letter::new(key));
                self.mode = Mode::Cancelled;
                return;
            }
            MarkOutcome::NotMark => {}
        }
        // Then as a tone key, but only if the word has a vowel to carry it (FR-007).
        // Each arm is one row of the tone-key table in specs/003-…/data-model.md.
        let has_vowel = self.has_vowel();
        // Feature 016: in a plain-letter word whose vowels are split, a tone key is just a key.
        let tone_key = if self.tone_keys_literal {
            None
        } else {
            method.tone_key(key)
        };
        match tone_key {
            // A new or different tone replaces the current one (002 FR-001, FR-004).
            Some(ToneKey::Set(tone)) if has_vowel && tone != self.tone => self.tone = tone,
            // Feature 003: the same tone key again cancels the tone and types the key
            // (`ass` → `as`). This replaces 002's "plain letter, tone kept".
            Some(ToneKey::Set(_)) if has_vowel => {
                self.tone = Tone::None;
                self.literal_from = Some(self.letters.len());
                self.letters.push(Letter::new(key));
                self.mode = Mode::Cancelled;
            }
            // `z` removes an existing tone (002 FR-005).
            Some(ToneKey::Remove) if has_vowel && self.tone != Tone::None => {
                self.tone = Tone::None;
            }
            // Everything else is a plain character: `z` without a tone, tone keys without a
            // vowel, other letters, and VNI digits with nothing to change.
            _ => {
                if key.is_ascii_digit() {
                    // A digit can't be part of a Vietnamese word: keep what is shown (R3).
                    self.literal_from = Some(self.letters.len());
                    self.mode = Mode::Digit;
                }
                self.letters.push(Letter::new(key));
            }
        }
    }

    /// Feature 004, FR-002: if no further key can make this a Vietnamese syllable, show the
    /// typed keys instead and make the word literal (`cla` in `class`, `fi` in `fix`).
    fn restore_if_hopeless(&mut self) {
        // Only `Normal` words: a cancel means "keep what I see" (clarification Q1, FR-010).
        // Words without a vowel are never restored (FR-005).
        if self.config.restore
            && self.mode == Mode::Normal
            && self.has_vowel()
            && !spelling::could_become_valid(&self.letters)
        {
            // `iter().copied()` yields `char`s (not `&char`); `map(Letter::new)` passes each one
            // to the function, and `collect()` builds the new `Vec<Letter>`.
            self.letters = self.keys.iter().copied().map(Letter::new).collect();
            self.tone = Tone::None;
            self.mode = Mode::Restored;
        }
    }

    /// Feature 016, `SplitToneTarget::PlainLetter` (research R5): once the word's vowels split
    /// (`minu`, `bansi`), its tone keys become plain letters, where they were typed.
    ///
    /// The tone belongs to the word, not to a place in it, so the engine can't simply "put the
    /// `s` back". Instead it *replays* the word: a fresh engine, with tone keys as letters from the
    /// start, is fed the same typed keys (004 keeps them), and replaces this one. That happens at
    /// most once per word: the flag stays on until the word ends.
    fn split_plain_letters(&mut self) {
        if self.config.split_tone != SplitToneTarget::PlainLetter
            || self.mode != Mode::Normal
            || self.tone_keys_literal
            || !placement::has_split_vowels(&self.letters)
        {
            return;
        }
        let mut fresh = Engine::with_config(self.config);
        fresh.tone_keys_literal = true;
        for &key in &self.keys {
            // The flag is already on, so this call never replays again.
            fresh.process_key(key);
        }
        // `*self = fresh` replaces the whole engine through the `&mut self` borrow: every field
        // takes the replayed value, and the old ones are dropped.
        *self = fresh;
    }

    /// The text to commit when the word ends: the typed keys if the word is not a complete
    /// Vietnamese syllable (FR-003), otherwise the word as shown.
    fn finished_word(&self) -> String {
        let restore = self.config.restore
            && self.mode == Mode::Normal
            && self.has_vowel()
            // One-letter words (`â`, `ă`) are kept, so letter names can be typed (FR-005).
            && self.letters.len() > 1
            && !spelling::is_valid_syllable(&self.letters, self.tone);
        if restore {
            // `String` implements `FromIterator<char>`, so `collect()` can build one.
            self.keys.iter().collect()
        } else {
            self.preedit()
        }
    }

    /// Whether the word has a vowel (and so could carry a tone).
    fn has_vowel(&self) -> bool {
        // Having a vowel doesn't depend on the tone style (009 research R3).
        placement::first_vowel_group(&self.letters).is_some()
    }

    /// Keys that would type the word shown, in the usual order: each letter's keys, then the
    /// tone key. Used after Backspace, when the typed keys no longer match the word (FR-007).
    fn canonical_keys(&self) -> Vec<char> {
        // The tone key takes the case of the letter that shows the tone, so an all-caps word
        // stays all caps (`VIỆ` → `VIEEJ`). The typed key's own case is not recorded.
        let upper = self
            .tone_index()
            .and_then(|index| self.letters.get(index))
            .is_some_and(|letter| letter.upper);
        let method = self.config.method;
        let tone_key = method
            .key_for_tone(self.tone)
            .map(|key| if upper { key.to_ascii_uppercase() } else { key });
        self.letters
            .iter()
            .flat_map(|&letter| method.letter_keys(letter))
            .chain(tone_key)
            .collect()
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
        } else {
            if !self.has_vowel() {
                // No vowel left to carry the tone (FR-006): `bá` ⌫ → `b`.
                self.tone = Tone::None;
            }
            // Feature 008: once the digit that made the word literal is gone, it is Vietnamese
            // again. `any` stops at the first match.
            if self.mode == Mode::Digit
                && !self
                    .letters
                    .iter()
                    .any(|letter| letter.base.is_ascii_digit())
            {
                self.mode = Mode::Normal;
                self.literal_from = None;
            }
            if self.mode == Mode::Normal {
                // Feature 007: removing a letter can change what follows `uo` (`hươu` ⌫ → `huơ`).
                placement::normalize_uo_horn(&mut self.letters);
            }
            // Feature 004: which keys made which letter is unknown after Backspace (`tiễ` ⌫),
            // so remember keys that would type what is left (`tĩ` → `tix`).
            self.keys = self.canonical_keys();
        }
        KeyOutcome::Composing
    }

    /// The word in progress, rendered as precomposed (NFC) Unicode text.
    ///
    /// `&self` is a shared (read-only) borrow. We return an owned `String` because the
    /// rendered text does not exist inside the engine; it is built on demand.
    pub fn preedit(&self) -> String {
        // `iter()` yields `&Letter`; `collect()` builds a `String` from the `char`s.
        let tone_at = self.tone_index();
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

    /// Ends the word in progress and returns the text to commit, as a word-ending key would:
    /// with restore on, a word that isn't a complete Vietnamese syllable gives back its typed
    /// keys (`kêp` → `keep`).
    ///
    /// Frontends call this when the word must be committed without a key, e.g. when the user
    /// clicks elsewhere. Use it instead of [`Engine::preedit`], which shows the word but skips
    /// the end-of-word check.
    ///
    /// ```
    /// use minuxkey_core::Engine;
    ///
    /// let mut engine = Engine::new();
    /// for key in "keep".chars() {
    ///     engine.process_key(key);
    /// }
    /// assert_eq!(engine.preedit(), "kêp");
    /// assert_eq!(engine.commit(), "keep");
    /// assert_eq!(engine.preedit(), "");
    /// ```
    pub fn commit(&mut self) -> String {
        let word = self.finished_word();
        self.reset();
        word
    }

    /// Discards the word in progress without committing it.
    pub fn reset(&mut self) {
        self.letters.clear();
        self.tone = Tone::None;
        self.mode = Mode::Normal;
        self.keys.clear();
        self.tone_keys_literal = false;
        self.literal_from = None;
    }

    /// Feature 016: the index of the letter that shows the tone.
    ///
    /// With the tone on the last vowel group, a literal word chooses that group among the letters
    /// it had when it became literal (`literal_from`), so letters typed after can't pull the tone
    /// to a new group; the chosen group still counts the vowels right after it. Where the tone sits *inside* the group is decided on the whole word, as
    /// always. The first group never moves to later letters, so the default is unchanged.
    fn tone_index(&self) -> Option<usize> {
        let (style, target) = (self.config.tone_style, self.config.split_tone);
        let group = match self.literal_from {
            Some(count) if target == SplitToneTarget::LastGroup => {
                // `get(..count)` is `None` (no panic) if Backspace removed letters since; then
                // the whole word is used.
                let before = self.letters.get(..count).unwrap_or(&self.letters);
                // The group is chosen among the earlier letters, but it is as long as it is in
                // the whole word: `eeA` made literal after its first `e` is still one group.
                placement::whole_group(&self.letters, placement::vowel_group(before, target)?)
            }
            _ => placement::vowel_group(&self.letters, target)?,
        };
        Some(placement::tone_position_in(&self.letters, group, style))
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
    transform_text_with(keys, Config::default())
}

/// Like [`transform_text`], with the given settings.
///
/// ```
/// use minuxkey_core::{Config, transform_text_with};
/// let telex_only = Config { restore: false, ..Config::default() };
/// assert_eq!(transform_text_with("vieetj", telex_only), "việt");
/// ```
pub fn transform_text_with(keys: &str, config: Config) -> String {
    let mut engine = Engine::with_config(config);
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
    // The text may end in the middle of a word: commit it too, as a word end would
    // (so restore applies to it, feature 004).
    out.push_str(&engine.commit());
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
