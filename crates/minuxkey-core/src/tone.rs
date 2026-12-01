//! Vietnamese tones and how a toned vowel looks.
//!
//! *Where* the tone goes is decided in `placement.rs`; this module only answers
//! "what is `ơ` with a nặng tone?" (`ợ`). See specs/002-telex-tone-marks/data-model.md.

/// One of the six Vietnamese tones. A word has exactly one (often `None`, "ngang").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Tone {
    /// ngang: no tone mark. `#[default]` makes this what `Tone::default()` returns.
    #[default]
    None,
    /// sắc (acute, `á`), Telex key `s`.
    Acute,
    /// huyền (grave, `à`), Telex key `f`.
    Grave,
    /// hỏi (hook above, `ả`), Telex key `r`.
    HookAbove,
    /// ngã (tilde, `ã`), Telex key `x`.
    Tilde,
    /// nặng (dot below, `ạ`), Telex key `j`.
    DotBelow,
}

/// What a tone key asks for (feature 002; Telex `s f r x j z`, VNI `1`–`5`, `0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToneKey {
    /// Put this tone on the word.
    Set(Tone),
    /// Remove the word's tone.
    Remove,
}

impl Tone {
    /// Position of this tone in the rows of [`apply`]'s table (0 = no tone).
    pub(crate) fn index(self) -> usize {
        match self {
            Tone::None => 0,
            Tone::Acute => 1,
            Tone::Grave => 2,
            Tone::HookAbove => 3,
            Tone::Tilde => 4,
            Tone::DotBelow => 5,
        }
    }
}

/// Returns `vowel` (lowercase, letter marks already applied) with `tone` on it, as one
/// precomposed character. Anything that is not one of the 12 vowels is returned unchanged.
pub(crate) fn apply(vowel: char, tone: Tone) -> char {
    // `[char; 6]` is a fixed-size array: exactly six `char`s, stored inline (no heap
    // allocation). The order is [none, sắc, huyền, hỏi, ngã, nặng], matching `Tone::index`.
    let row: [char; 6] = match vowel {
        'a' => ['a', 'á', 'à', 'ả', 'ã', 'ạ'],
        'ă' => ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ'],
        'â' => ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ'],
        'e' => ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'],
        'ê' => ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ'],
        'i' => ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị'],
        'o' => ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'],
        'ô' => ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ'],
        'ơ' => ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ'],
        'u' => ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'],
        'ư' => ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự'],
        'y' => ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'],
        // Consonants (including `đ`) never carry a tone.
        other => return other,
    };
    // Indexing an array with `[i]` panics if `i` is out of bounds; `index()` only returns
    // 0..=5, so this is always in range for a 6-element array.
    row[tone.index()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_normalization::{UnicodeNormalization, is_nfc};

    const VOWELS: [char; 12] = ['a', 'ă', 'â', 'e', 'ê', 'i', 'o', 'ô', 'ơ', 'u', 'ư', 'y'];
    const TONES: [Tone; 6] = [
        Tone::None,
        Tone::Acute,
        Tone::Grave,
        Tone::HookAbove,
        Tone::Tilde,
        Tone::DotBelow,
    ];

    /// The Unicode combining mark for each tone: an oracle independent of the table above.
    fn combining_mark(tone: Tone) -> Option<char> {
        match tone {
            Tone::None => None,
            Tone::Acute => Some('\u{0301}'),
            Tone::Grave => Some('\u{0300}'),
            Tone::HookAbove => Some('\u{0309}'),
            Tone::Tilde => Some('\u{0303}'),
            Tone::DotBelow => Some('\u{0323}'),
        }
    }

    #[test]
    fn every_toned_vowel_is_the_precomposed_form_of_vowel_plus_tone_mark() {
        let mut checked = 0;
        for vowel in VOWELS {
            for tone in TONES {
                let toned = apply(vowel, tone);
                // Build the same letter the slow way: vowel + combining mark, then compare
                // both in fully decomposed form (NFD), which puts marks in a canonical order.
                let expected: String =
                    vowel.to_string() + &combining_mark(tone).map(String::from).unwrap_or_default();
                assert_eq!(
                    toned.to_string().nfd().collect::<String>(),
                    expected.nfd().collect::<String>(),
                    "{vowel} + {tone:?}"
                );
                assert!(is_nfc(&toned.to_string()), "{toned} is not NFC");

                // SC-001: the uppercase form is also a single precomposed character.
                let upper: Vec<char> = toned.to_uppercase().collect();
                assert_eq!(upper.len(), 1, "{toned} uppercases to {upper:?}");
                assert!(is_nfc(&upper[0].to_string()));
                if tone != Tone::None {
                    checked += 2; // lower + upper
                }
            }
        }
        assert_eq!(checked, 120, "12 vowels × 5 tones × 2 cases");
    }

    #[test]
    fn spot_checks_from_the_data_model_table() {
        assert_eq!(apply('a', Tone::Acute), 'á');
        assert_eq!(apply('â', Tone::Grave), 'ầ');
        assert_eq!(apply('ơ', Tone::DotBelow), 'ợ');
        assert_eq!(apply('ư', Tone::Tilde), 'ữ');
        assert_eq!(apply('y', Tone::HookAbove), 'ỷ');
        assert_eq!(apply('ê', Tone::Acute), 'ế');
    }

    #[test]
    fn consonants_are_never_toned() {
        for consonant in ['b', 'd', 'đ', 'n', 'q'] {
            for tone in TONES {
                assert_eq!(apply(consonant, tone), consonant);
            }
        }
    }

    #[test]
    fn default_tone_is_none() {
        assert_eq!(Tone::default(), Tone::None);
    }
}
