//! Telex keys: which letter keys are mark keys and tone keys.
//!
//! A mark key (`w`, a repeated `a`/`e`/`o`, `d`) asks for a [`MarkAction`]; *where* the mark goes
//! (free placement, 007) is decided in [`crate::marks`], shared with VNI (feature 008).

use crate::letter::{Letter, Mark};
use crate::marks::MarkAction;
#[cfg(test)]
use crate::marks::{self, MarkOutcome, MarkPlacement};
use crate::tone::{Tone, ToneKey};

/// The mark a Telex key asks for, or `None` if the key is not a mark key.
///
/// Case-insensitive: `W` works like `w`. The case of the result comes from each letter's own
/// `upper` field.
pub(crate) fn mark_action(key: char) -> Option<MarkAction> {
    // Shadowing: a new `key` (lowercased) hides the parameter for the rest of the function.
    let key = key.to_ascii_lowercase();
    match key {
        // A repeated vowel: only that vowel takes the circumflex (`aa` → `â`, never `ê`).
        'a' | 'e' | 'o' => Some(MarkAction::Circumflex(Some(key))),
        'w' => Some(MarkAction::HornOrBreve),
        'd' => Some(MarkAction::Stroke),
        _ => None,
    }
}

// Used by unit tests (here and in `placement`/`spelling`) to build words the Telex way.
#[cfg(test)]
/// Tries to use `key` as a Telex mark on a word that has no tone yet.
///
/// `letters: &mut [Letter]` is a *mutable borrow of a slice*: a view into a `Vec<Letter>` that
/// lets us change existing letters but not add or remove any.
pub(crate) fn mark_key(letters: &mut [Letter], key: char) -> MarkOutcome {
    match mark_action(key) {
        Some(action) => marks::apply(letters, action, true, MarkPlacement::Free),
        None => MarkOutcome::NotMark,
    }
}

/// The Telex key that adds `letter`'s mark after its base key: `ơ` → `w`, `â` → `a`, `đ` → `d`.
pub(crate) fn key_for_mark(letter: Letter) -> Option<char> {
    match letter.mark {
        Mark::None => None,
        // `aa`, `ee`, `oo`, `dd`: the letter's own key again.
        Mark::Circumflex | Mark::Stroke => Some(letter.base),
        Mark::Breve | Mark::Horn => Some('w'),
    }
}

/// Maps a key to its tone meaning, or `None` if it is not a tone key.
///
/// Case-insensitive: `S` works like `s`. A tone key never changes the case of the word,
/// because the case of each letter is stored on the letter itself (FR-010).
pub(crate) fn tone_key(key: char) -> Option<ToneKey> {
    // Shadowing, as in `mark_key`: the same key, lowercased.
    let key = key.to_ascii_lowercase();
    match key {
        's' => Some(ToneKey::Set(Tone::Acute)),
        'f' => Some(ToneKey::Set(Tone::Grave)),
        'r' => Some(ToneKey::Set(Tone::HookAbove)),
        'x' => Some(ToneKey::Set(Tone::Tilde)),
        'j' => Some(ToneKey::Set(Tone::DotBelow)),
        'z' => Some(ToneKey::Remove),
        _ => None,
    }
}

/// The Telex key that types `tone` (`s f r x j`), or `None` for no tone. The inverse of
/// [`tone_key`], used to rebuild the keys of a word after Backspace (feature 004).
pub(crate) fn key_for_tone(tone: Tone) -> Option<char> {
    match tone {
        Tone::None => None,
        Tone::Acute => Some('s'),
        Tone::Grave => Some('f'),
        Tone::HookAbove => Some('r'),
        Tone::Tilde => Some('x'),
        Tone::DotBelow => Some('j'),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(s: &str) -> Vec<Letter> {
        s.chars().map(Letter::new).collect()
    }

    #[test]
    fn empty_word_absorbs_nothing() {
        assert_eq!(mark_key(&mut [], 'w'), MarkOutcome::NotMark);
    }

    #[test]
    fn horn_on_uo_marks_both_vowels() {
        let mut letters = word("nguo");
        assert_eq!(mark_key(&mut letters, 'w'), MarkOutcome::Applied);
        assert_eq!(letters[2].mark, Mark::Horn);
        assert_eq!(letters[3].mark, Mark::Horn);
    }

    // 003: replaces `already_marked_letter_is_not_marked_again` (the same key now cancels).
    #[test]
    fn same_mark_key_again_cancels_the_mark() {
        let mut letters = word("a");
        assert_eq!(mark_key(&mut letters, 'a'), MarkOutcome::Applied);
        assert_eq!(mark_key(&mut letters, 'a'), MarkOutcome::Cancelled);
        assert_eq!(letters[0].mark, Mark::None);
    }

    #[test]
    fn uo_horn_is_cancelled_on_both_vowels() {
        let mut letters = word("uo");
        assert_eq!(mark_key(&mut letters, 'w'), MarkOutcome::Applied);
        assert_eq!(mark_key(&mut letters, 'w'), MarkOutcome::Cancelled);
        assert_eq!((letters[0].mark, letters[1].mark), (Mark::None, Mark::None));
    }

    #[test]
    fn a_different_existing_mark_is_not_a_cancel() {
        let mut letters = word("a");
        assert_eq!(mark_key(&mut letters, 'a'), MarkOutcome::Applied); // â
        assert_eq!(mark_key(&mut letters, 'w'), MarkOutcome::NotMark); // â + w: Breve ≠ Circumflex
        assert_eq!(letters[0].mark, Mark::Circumflex);
    }

    #[test]
    fn after_q_uo_w_horns_only_the_o() {
        let mut letters = word("quo");
        assert_eq!(mark_key(&mut letters, 'w'), MarkOutcome::Applied);
        assert_eq!((letters[1].mark, letters[2].mark), (Mark::None, Mark::Horn));
        // The same key again cancels it, as for any last-letter mark.
        assert_eq!(mark_key(&mut letters, 'w'), MarkOutcome::Cancelled);
        assert_eq!(letters[2].mark, Mark::None);
    }

    // ---- Feature 007: free placement ----

    #[test]
    fn d_marks_the_first_letter_from_anywhere() {
        let mut letters = word("di");
        assert_eq!(mark_key(&mut letters, 'd'), MarkOutcome::Applied);
        assert_eq!(letters[0].mark, Mark::Stroke);
        // A `d` that isn't first is never a target (`ad` + `d` uses the adjacent rule only).
        let mut letters = word("od");
        assert_eq!(mark_key(&mut letters, 'd'), MarkOutcome::Applied);
        assert_eq!(
            (letters[0].mark, letters[1].mark),
            (Mark::None, Mark::Stroke)
        );
    }

    #[test]
    fn a_repeated_vowel_reaches_back_over_consonants() {
        let mut letters = word("tien");
        assert_eq!(mark_key(&mut letters, 'e'), MarkOutcome::Applied);
        assert_eq!(letters[2].mark, Mark::Circumflex);
    }

    #[test]
    fn w_goes_to_the_vowel_that_keeps_the_word_vietnamese() {
        // `xua` + `w`: the adjacent `a` would give `xuă` (not Vietnamese), so the `u` gets it.
        let mut letters = word("xua");
        assert_eq!(mark_key(&mut letters, 'w'), MarkOutcome::Applied);
        assert_eq!((letters[1].mark, letters[2].mark), (Mark::Horn, Mark::None));
    }

    #[test]
    fn w_reaches_the_uo_pair_behind_consonants() {
        let mut letters = word("duong");
        assert_eq!(mark_key(&mut letters, 'w'), MarkOutcome::Applied);
        assert_eq!((letters[1].mark, letters[2].mark), (Mark::Horn, Mark::Horn));
    }

    #[test]
    fn with_no_valid_choice_the_adjacent_letter_wins_as_before() {
        // `bao` + `w`: neither `baơ` nor `băo` is Vietnamese, so 001's rule applies (`baơ`).
        let mut letters = word("bao");
        assert_eq!(mark_key(&mut letters, 'w'), MarkOutcome::Applied);
        assert_eq!((letters[1].mark, letters[2].mark), (Mark::None, Mark::Horn));
    }

    #[test]
    fn the_same_key_again_cancels_a_free_mark() {
        let mut letters = word("xua");
        mark_key(&mut letters, 'w');
        assert_eq!(mark_key(&mut letters, 'w'), MarkOutcome::Cancelled);
        assert_eq!(letters[1].mark, Mark::None);
    }

    #[test]
    fn key_for_tone_is_the_inverse_of_tone_key() {
        for key in ['s', 'f', 'r', 'x', 'j'] {
            let Some(ToneKey::Set(tone)) = tone_key(key) else {
                panic!("{key} is a tone key");
            };
            assert_eq!(key_for_tone(tone), Some(key));
        }
        assert_eq!(key_for_tone(Tone::None), None);
    }
}
