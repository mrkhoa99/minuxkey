//! Input methods (feature 008): which keys are mark and tone keys.
//!
//! This is the one place that asks "Telex or VNI?". Everything else in the engine works with
//! what a key *means* ([`MarkAction`], [`ToneKey`]), so placement, cancel, Backspace and restore
//! are shared by both methods (specs/008-…/research.md, R1 and R2).

use crate::letter::Letter;
use crate::marks::MarkAction;
use crate::telex;
use crate::tone::{Tone, ToneKey};
use crate::vni;

/// The typing method: how keys become Vietnamese letters and tones.
///
/// A plain `enum` with two variants rather than a trait object (`Box<dyn …>`): the set of methods
/// is closed and small, the value is `Copy` and fits in [`Config`](crate::Config), and every
/// `match` on it must handle both methods, so adding a third is a compile error until each place
/// knows what to do.
///
/// ```
/// use minuxkey_core::{Config, InputMethod, transform_text_with};
///
/// let vni = Config { method: InputMethod::Vni, ..Config::default() };
/// assert_eq!(transform_text_with("tieng61", vni), "tiếng");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum InputMethod {
    /// Letters as mark and tone keys: `aa` → `â`, `w` → horn, `s f r x j` → tones. The default.
    #[default]
    Telex,
    /// Digits as mark and tone keys: `1`–`5` → tones, `0` → no tone, `6 7 8 9` → `â ơ ă đ`.
    Vni,
}

impl InputMethod {
    /// Whether `key` belongs to the word in progress; any other key ends the word.
    pub(crate) fn is_word_key(self, key: char) -> bool {
        match self {
            InputMethod::Telex => key.is_ascii_alphabetic(),
            // VNI digits are tone and mark keys, so they belong to the word (research R3).
            InputMethod::Vni => key.is_ascii_alphanumeric(),
        }
    }

    /// The mark `key` asks for, or `None` if it is not a mark key in this method.
    pub(crate) fn mark_action(self, key: char) -> Option<MarkAction> {
        match self {
            InputMethod::Telex => telex::mark_action(key),
            InputMethod::Vni => vni::mark_action(key),
        }
    }

    /// The tone `key` asks for, or `None` if it is not a tone key in this method.
    pub(crate) fn tone_key(self, key: char) -> Option<ToneKey> {
        match self {
            InputMethod::Telex => telex::tone_key(key),
            InputMethod::Vni => vni::tone_key(key),
        }
    }

    /// Whether a circumflex may reach back over consonants in a word whose tone is `tone`.
    ///
    /// Telex: only before a tone key (007 clarification: `express` stays English). VNI: always,
    /// since a `6` never appears in an English word (research R4).
    pub(crate) fn free_circumflex(self, tone: Tone) -> bool {
        match self {
            InputMethod::Telex => tone == Tone::None,
            InputMethod::Vni => true,
        }
    }

    /// The keys that type `letter` in this method, in its case (`ơ` → `ow` in Telex).
    pub(crate) fn letter_keys(self, letter: Letter) -> impl Iterator<Item = char> {
        let mark_key = match self {
            InputMethod::Telex => telex::key_for_mark(letter),
            InputMethod::Vni => vni::key_for_mark(letter),
        };
        letter.keys(mark_key)
    }

    /// The key that types `tone` in this method, or `None` for no tone.
    pub(crate) fn key_for_tone(self, tone: Tone) -> Option<char> {
        match self {
            InputMethod::Telex => telex::key_for_tone(tone),
            InputMethod::Vni => vni::key_for_tone(tone),
        }
    }
}
