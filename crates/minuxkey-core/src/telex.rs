//! Telex rules: which key turns which letter(s) into a Vietnamese letter.
//!
//! Scope of feature 001 (clarification Q1 = B): a mark key only affects the letter
//! *immediately before it*, plus one special case, `u` `o` + `w` → `ươ`.
//! Free placement anywhere in the word is roadmap feature 007.
//! The rule table is in specs/001-telex-letter-marks/data-model.md ("Rule").

use crate::letter::{Letter, Mark};
use crate::tone::Tone;

/// What happened when a key was tried as a Telex letter mark.
///
/// Why an enum and not a `bool`? A `bool` can only say yes/no, and a reader has to remember
/// what `true` means at each call site. Named variants say it in the code, and when feature 003
/// adds a third outcome (`Cancelled`), the compiler points at every `match` that must handle it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MarkOutcome {
    /// The key added a letter mark (`a` + `a` → `â`).
    Applied,
    /// The key's mark was already there and has been removed (feature 003: `aaa` → `aa`).
    /// The caller adds the key as a plain letter.
    Cancelled,
    /// The key is not a mark for the end of this word; the caller decides what to do with it.
    NotMark,
}

/// Tries to use `key` as a Telex mark on the end of the word.
///
/// `letters: &mut [Letter]` is a *mutable borrow of a slice*: a view into the engine's
/// `Vec<Letter>` that lets us change existing letters but not add or remove any. Taking a
/// slice instead of `&mut Vec<Letter>` documents exactly what this function may do.
pub(crate) fn mark_key(letters: &mut [Letter], key: char) -> MarkOutcome {
    // Case-insensitive matching (user story 2): `Letter::base` is always lowercase, so we
    // lowercase the key too. Variable *shadowing*: this new `key` hides the parameter.
    //
    // The case of the result comes from the letter's `upper` field, which this function
    // never changes: the FIRST key's case wins (FR-003): `Aa` → `Â`, `aA` → `â`.
    let key = key.to_ascii_lowercase();

    // After `q`, the `u` belongs to the consonant `qu`, so rule 1 doesn't apply and the last-letter
    // rule horns only the `o`: `quow` → `quơ`, `quowr` → `quở` (UniKey does the same; found in
    // the 004 review). `matches!` with a guard (`if ...`) tests the shape and a condition at once.
    let after_q = matches!(&*letters, [.., q, _, _] if q.base == 'q');

    // Rule 1: `u` `o` + `w` → `ươ` (both vowels get a horn).
    if key == 'w' && !after_q {
        // A *slice pattern*: `[.., u, o]` matches when the slice has at least two elements
        // and binds the last two (as `&mut Letter`, because the slice is `&mut`).
        if let [.., u, o] = letters {
            if u.base == 'u' && o.base == 'o' {
                // Same rule, read in both directions: unmarked → add horns; horned → cancel.
                // (`uwoww` also lands here: the word doesn't record which key made each horn.)
                match (u.mark, o.mark) {
                    (Mark::None, Mark::None) => {
                        u.mark = Mark::Horn;
                        o.mark = Mark::Horn;
                        return MarkOutcome::Applied;
                    }
                    (Mark::Horn, Mark::Horn) => {
                        u.mark = Mark::None;
                        o.mark = Mark::None;
                        return MarkOutcome::Cancelled;
                    }
                    _ => {}
                }
            }
        }
    }

    // All other rules look only at the last letter. `let ... else` handles the empty word:
    // if there is no last letter, there is nothing to mark.
    let Some(prev) = letters.last_mut() else {
        return MarkOutcome::NotMark;
    };

    // Rules 2–5 as one `match` on (previous letter, key): the mark this key *would* produce.
    // Arms can combine patterns with `|`.
    let mark = match (prev.base, key) {
        ('a', 'a') | ('e', 'e') | ('o', 'o') => Mark::Circumflex,
        ('d', 'd') => Mark::Stroke,
        ('a', 'w') => Mark::Breve,
        ('o', 'w') | ('u', 'w') => Mark::Horn,
        // `return` inside a match arm leaves the whole function.
        _ => return MarkOutcome::NotMark,
    };

    // The same rule in both directions (feature 003): no mark yet → apply it; exactly this
    // mark already → cancel it (`aaa` → `aa`); some other mark → not a mark key here.
    if prev.mark == Mark::None {
        prev.mark = mark;
        MarkOutcome::Applied
    } else if prev.mark == mark {
        prev.mark = Mark::None;
        MarkOutcome::Cancelled
    } else {
        MarkOutcome::NotMark
    }
}

/// What a Telex tone key asks for (feature 002).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToneKey {
    /// `s f r x j`: put this tone on the word.
    Set(Tone),
    /// `z`: remove the word's tone.
    Remove,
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
