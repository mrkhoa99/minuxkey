//! Telex rules: which key turns which letter(s) into a Vietnamese letter.
//!
//! A mark key (`w`, a repeated `a`/`e`/`o`, `d`) changes one target letter (or the `uo` pair).
//! 001 used only the letter right before the key; feature 007 adds *free placement*: the mark can
//! go to a matching letter anywhere in the word's vowel group (specs/007-…/research.md, R1).

use crate::letter::{Letter, Mark};
use crate::placement;
use crate::spelling;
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

/// Where a mark key could put its mark: one letter, or the `u o` pair (`ươ`).
///
/// `mark_key` builds an ordered list of these *candidates* and picks one (research R1). Indices
/// point into the word's letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    /// The letter at this index gets this mark.
    Single(usize, Mark),
    /// The `u` at this index and the `o` right after it both get a horn.
    UoPair(usize),
}

impl Target {
    /// Applies the mark to `letters`, or removes it if it is already there (003's toggle).
    fn try_apply(self, letters: &mut [Letter]) -> MarkOutcome {
        match self {
            Target::Single(index, mark) => {
                // `get_mut` returns `None` instead of panicking for an index out of range.
                let Some(letter) = letters.get_mut(index) else {
                    return MarkOutcome::NotMark;
                };
                if letter.mark == Mark::None {
                    letter.mark = mark;
                    MarkOutcome::Applied
                } else if letter.mark == mark {
                    letter.mark = Mark::None;
                    MarkOutcome::Cancelled
                } else {
                    // Some other mark (`â` + `w`): not this key's letter.
                    MarkOutcome::NotMark
                }
            }
            Target::UoPair(index) => {
                // A slice pattern on the two letters: `[u, o]` binds both as `&mut Letter`.
                let Some([u, o]) = letters.get_mut(index..index + 2) else {
                    return MarkOutcome::NotMark;
                };
                match (u.mark, o.mark) {
                    (Mark::None, Mark::None) => {
                        u.mark = Mark::Horn;
                        o.mark = Mark::Horn;
                        MarkOutcome::Applied
                    }
                    // `ư` typed first (`uwo` + `w`): the `o` completes `ươ`.
                    (Mark::Horn, Mark::None) => {
                        o.mark = Mark::Horn;
                        MarkOutcome::Applied
                    }
                    // `ươ` or `uơ` already: remove both horns (`uoww` → `uow`, `uwoww` → `uow`).
                    (_, Mark::Horn) => {
                        u.mark = Mark::None;
                        o.mark = Mark::None;
                        MarkOutcome::Cancelled
                    }
                    _ => MarkOutcome::NotMark,
                }
            }
        }
    }
}

/// The mark key's candidate right before it: the 001 rules (the letter before the key, or the
/// `u o` pair ending there). `None` if the key can't mark that letter.
fn adjacent_target(letters: &[Letter], key: char) -> Option<Target> {
    let last = letters.len().checked_sub(1)?;
    let prev = letters.get(last)?;
    // `u o` + `w` → the pair, except after `q`, where the `u` belongs to `qu` and only the `o`
    // takes the horn (`quow` → `quơ`). `matches!` with a guard tests a shape and a condition.
    if key == 'w' && prev.base == 'o' && last >= 1 {
        let before = letters.get(last - 1).map(|letter| letter.base);
        let after_q = matches!(letters, [.., q, _, _] if q.base == 'q');
        if before == Some('u') && !after_q {
            return Some(Target::UoPair(last - 1));
        }
    }
    let mark = match (prev.base, key) {
        ('a', 'a') | ('e', 'e') | ('o', 'o') => Mark::Circumflex,
        ('d', 'd') => Mark::Stroke,
        ('a', 'w') => Mark::Breve,
        ('o', 'w') | ('u', 'w') => Mark::Horn,
        _ => return None,
    };
    Some(Target::Single(last, mark))
}

/// Free placement (feature 007): the other letters of the word's vowel group that `key` could
/// mark, from last to first. The vowel group (002) already skips the `u` of `qu…` and the `i` of
/// `gi…`, so `qua` + `w` never horns that `u`.
///
/// `free_circumflex`: whether a repeated vowel may reach back over consonants. The engine allows
/// it only before a tone key was typed (maintainer's decision in 007: `express`, `sense` and
/// `bansa` stay English or split; `tienes` → `tiến` still works).
fn free_targets(letters: &[Letter], key: char, free_circumflex: bool) -> Vec<Target> {
    let mut targets = Vec::new();
    let Some(group) = placement::first_vowel_group(letters) else {
        return targets;
    };
    let base = |index: usize| letters.get(index).map(|letter| letter.base);
    if key == 'w' {
        // A `u o` pair inside the group (`duong` + `w` → `đương`).
        for index in group.clone() {
            if base(index) == Some('u') && base(index + 1) == Some('o') && index + 1 < group.end {
                targets.push(Target::UoPair(index));
            }
        }
    }
    // `.rev()` walks the range backwards: the vowel nearest the key first.
    for index in group.rev() {
        let mark = match (base(index), key) {
            (Some('a'), 'w') => Mark::Breve,
            (Some('o' | 'u'), 'w') => Mark::Horn,
            // A repeated vowel puts a circumflex on the same vowel (`tiene` → `tiên`).
            (Some(vowel), 'a' | 'e' | 'o') if vowel == key && free_circumflex => Mark::Circumflex,
            _ => continue,
        };
        targets.push(Target::Single(index, mark));
    }
    // `d` only ever marks the word's first letter: `đ` only starts a syllable (research R5).
    if key == 'd' && base(0) == Some('d') {
        targets.push(Target::Single(0, Mark::Stroke));
    }
    targets
}

// Used by unit tests (here and in `placement`/`spelling`) to build words; the engine passes
// the word's tone through `mark_key_with_tone`.
#[cfg(test)]
/// Tries to use `key` as a Telex mark on a word that has no tone yet.
///
/// `letters: &mut [Letter]` is a *mutable borrow of a slice*: a view into the engine's
/// `Vec<Letter>` that lets us change existing letters but not add or remove any.
pub(crate) fn mark_key(letters: &mut [Letter], key: char) -> MarkOutcome {
    mark_key_with_tone(letters, key, Tone::None)
}

/// Tries to use `key` as a Telex mark on the word, whose current tone is `tone`.
pub(crate) fn mark_key_with_tone(letters: &mut [Letter], key: char, tone: Tone) -> MarkOutcome {
    // Case-insensitive matching: `Letter::base` is always lowercase, so we lowercase the key too
    // (shadowing). The case of the result comes from each letter's own `upper` field.
    let key = key.to_ascii_lowercase();
    let adjacent = adjacent_target(letters, key);

    // The candidates in order: the letter before the key (001), then free targets (007).
    // `Option::into_iter` yields zero or one item, so it can start a `Vec`.
    let mut candidates: Vec<Target> = adjacent.into_iter().collect();
    for target in free_targets(letters, key, tone == Tone::None) {
        if !candidates.contains(&target) {
            candidates.push(target);
        }
    }

    // Try each on a copy: a cancel (the mark is already there) wins at once; an applied mark is
    // kept only if the word could still be Vietnamese (`xua` + `w`: `xuă` no, `xưa` yes).
    for target in &candidates {
        let mut copy = letters.to_vec();
        match target.try_apply(&mut copy) {
            MarkOutcome::Cancelled => {
                letters.copy_from_slice(&copy);
                return MarkOutcome::Cancelled;
            }
            MarkOutcome::Applied if spelling::could_become_valid(&copy) => {
                letters.copy_from_slice(&copy);
                return MarkOutcome::Applied;
            }
            _ => {}
        }
    }
    // Nothing keeps the word Vietnamese: fall back to the letter before the key, exactly as in
    // 001–006 (`bao` + `w` → `baơ`), so non-words typed with restore off behave as before.
    match adjacent {
        Some(target) => target.try_apply(letters),
        None => MarkOutcome::NotMark,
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
