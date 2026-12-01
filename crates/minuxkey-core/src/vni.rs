//! VNI keys (feature 008): digits as tone and mark keys, letters always plain.
//!
//! | Digit | Meaning | Digit | Meaning |
//! |---|---|---|---|
//! | `1` | sắc `á` | `6` | circumflex `â ê ô` |
//! | `2` | huyền `à` | `7` | horn `ơ ư` (both for `uo`) |
//! | `3` | hỏi `ả` | `8` | breve `ă` |
//! | `4` | ngã `ã` | `9` | stroke `đ` |
//! | `5` | nặng `ạ` | `0` | remove the tone |
//!
//! *Where* a mark or tone goes is shared with Telex (`marks.rs`, `placement.rs`).

use crate::letter::{Letter, Mark};
use crate::marks::MarkAction;
use crate::tone::{Tone, ToneKey};

/// The mark a VNI key asks for, or `None` if the key is not `6`–`9`.
pub(crate) fn mark_action(key: char) -> Option<MarkAction> {
    match key {
        // Unlike Telex's `aa`, `6` doesn't name the vowel: any `a`/`e`/`o` may take it.
        '6' => Some(MarkAction::Circumflex(None)),
        '7' => Some(MarkAction::Horn),
        '8' => Some(MarkAction::Breve),
        '9' => Some(MarkAction::Stroke),
        _ => None,
    }
}

/// The tone a VNI key asks for, or `None` if the key is not `0`–`5`.
pub(crate) fn tone_key(key: char) -> Option<ToneKey> {
    match key {
        '1' => Some(ToneKey::Set(Tone::Acute)),
        '2' => Some(ToneKey::Set(Tone::Grave)),
        '3' => Some(ToneKey::Set(Tone::HookAbove)),
        '4' => Some(ToneKey::Set(Tone::Tilde)),
        '5' => Some(ToneKey::Set(Tone::DotBelow)),
        '0' => Some(ToneKey::Remove),
        _ => None,
    }
}

/// The VNI digit that adds `letter`'s mark after its base key: `ơ` → `7`, `đ` → `9`.
pub(crate) fn key_for_mark(letter: Letter) -> Option<char> {
    match letter.mark {
        Mark::None => None,
        Mark::Circumflex => Some('6'),
        Mark::Horn => Some('7'),
        Mark::Breve => Some('8'),
        Mark::Stroke => Some('9'),
    }
}

/// The VNI digit that types `tone` (`1`–`5`), or `None` for no tone. The inverse of [`tone_key`].
pub(crate) fn key_for_tone(tone: Tone) -> Option<char> {
    match tone {
        Tone::None => None,
        Tone::Acute => Some('1'),
        Tone::Grave => Some('2'),
        Tone::HookAbove => Some('3'),
        Tone::Tilde => Some('4'),
        Tone::DotBelow => Some('5'),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_one_to_five_are_tones_and_zero_removes() {
        for key in ['1', '2', '3', '4', '5'] {
            let Some(ToneKey::Set(tone)) = tone_key(key) else {
                panic!("{key} is a tone key");
            };
            assert_eq!(key_for_tone(tone), Some(key));
        }
        assert_eq!(tone_key('0'), Some(ToneKey::Remove));
        assert_eq!(key_for_tone(Tone::None), None);
    }

    #[test]
    fn digits_six_to_nine_are_marks() {
        assert_eq!(mark_action('6'), Some(MarkAction::Circumflex(None)));
        assert_eq!(mark_action('7'), Some(MarkAction::Horn));
        assert_eq!(mark_action('8'), Some(MarkAction::Breve));
        assert_eq!(mark_action('9'), Some(MarkAction::Stroke));
    }

    #[test]
    fn letters_are_never_vni_keys() {
        for key in ('a'..='z').chain('A'..='Z') {
            assert_eq!(mark_action(key), None, "{key}");
            assert_eq!(tone_key(key), None, "{key}");
        }
    }

    #[test]
    fn key_for_mark_names_the_digit() {
        let letter = |base, mark| Letter {
            base,
            upper: false,
            mark,
        };
        let keys = |l: Letter| l.keys(key_for_mark(l)).collect::<String>();
        assert_eq!(keys(letter('o', Mark::Horn)), "o7");
        assert_eq!(keys(letter('a', Mark::Breve)), "a8");
        assert_eq!(keys(letter('e', Mark::Circumflex)), "e6");
        assert_eq!(keys(letter('d', Mark::Stroke)), "d9");
        assert_eq!(keys(letter('b', Mark::None)), "b");
    }
}
