//! Letter marks (`â ă ê ô ơ ư đ`): which letter of the word a mark key changes.
//!
//! The rules here are about Vietnamese, not about keys. Each input method (Telex, VNI) maps its
//! keys to a [`MarkAction`] (Telex `w` → [`MarkAction::HornOrBreve`], VNI `7` →
//! [`MarkAction::Horn`], …) and [`apply`] does the rest: free placement (007) or strict placement
//! (016), cancel (003) and the `qu`/`gi` rules (002), the same for every method
//! (specs/008-…/research.md, R2).

use crate::letter::{Letter, Mark};
use crate::placement;
use crate::spelling;

/// Where a letter-mark key may put its mark (feature 016).
///
/// `#[derive(Default)]` on an enum needs one variant marked `#[default]`: that's the value
/// `MarkPlacement::default()` returns.
///
/// ```
/// use minuxkey_core::{Config, MarkPlacement, transform_text_with};
///
/// let strict = Config { placement: MarkPlacement::Strict, ..Config::DEFAULT };
/// assert_eq!(transform_text_with("dduongw", Config::DEFAULT), "đương");
/// // Strict: `w` isn't right after a letter it can mark, so it's a plain letter, and the
/// // word comes back as typed (restore, feature 004).
/// assert_eq!(transform_text_with("dduongw", strict), "dduongw");
/// assert_eq!(transform_text_with("dduowngf", strict), "đường");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum MarkPlacement {
    /// Free placement, the default (feature 007): the letter right before the key first, then
    /// any matching letter of the word's vowel group (and `đ` at the start), as long as the word
    /// can still be Vietnamese (`dduongw` → `đương`).
    #[default]
    Free,
    /// Strict placement (feature 001's rule): only the letter right before the key, or the
    /// `u o` pair ending there; otherwise the key is a plain letter (Telex) or digit (VNI).
    Strict,
}

/// What happened when a key was tried as a letter mark.
///
/// Why an enum and not a `bool`? A `bool` can only say yes/no, and a reader has to remember
/// what `true` means at each call site. Named variants say it in the code, and when feature 003
/// adds a third outcome (`Cancelled`), the compiler points at every `match` that must handle it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MarkOutcome {
    /// The key added a letter mark (`a` + `a` → `â`).
    Applied,
    /// The key's mark was already there and has been removed (feature 003: `aaa` → `aa`).
    /// The caller adds the key as a plain character.
    Cancelled,
    /// The key is not a mark for this word; the caller decides what to do with it.
    NotMark,
}

/// What a mark key asks for, independent of the key that asked (feature 008).
///
/// Telex and VNI differ only in *which key* means what: Telex `aa` and VNI `a6` both ask for a
/// circumflex, but Telex's `a` may only mark an `a`, while VNI's `6` marks any `a`/`e`/`o`.
/// Carrying that difference as data lets one function place marks for both methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MarkAction {
    /// `â ê ô`. `Some(v)`: only the vowel `v` (Telex `aa`, `ee`, `oo`); `None`: any of `a e o`
    /// (VNI `6`).
    Circumflex(Option<char>),
    /// `ă` on `a`, `ơ`/`ư` on `o`/`u`, both on `uo` (Telex `w`).
    HornOrBreve,
    /// `ơ`/`ư` on `o`/`u`, both on `uo` (VNI `7`).
    Horn,
    /// `ă` on `a` (VNI `8`).
    Breve,
    /// `đ` on `d` (Telex `dd`, VNI `9`).
    Stroke,
}

impl MarkAction {
    /// The mark this action puts on a letter whose base is `base`, or `None` if it can't.
    fn mark_for(self, base: char) -> Option<Mark> {
        // `matches!` with `|` patterns: one arm per letter the action may change.
        match (self, base) {
            (MarkAction::Circumflex(Some(vowel)), base) if base == vowel => {
                matches!(base, 'a' | 'e' | 'o').then_some(Mark::Circumflex)
            }
            (MarkAction::Circumflex(None), 'a' | 'e' | 'o') => Some(Mark::Circumflex),
            (MarkAction::HornOrBreve | MarkAction::Breve, 'a') => Some(Mark::Breve),
            (MarkAction::HornOrBreve | MarkAction::Horn, 'o' | 'u') => Some(Mark::Horn),
            (MarkAction::Stroke, 'd') => Some(Mark::Stroke),
            _ => None,
        }
    }

    /// Whether this action horns the `u o` pair (`ươ`).
    fn horns_uo(self) -> bool {
        matches!(self, MarkAction::HornOrBreve | MarkAction::Horn)
    }
}

/// Where a mark key could put its mark: one letter, or the `u o` pair (`ươ`).
///
/// [`apply`] builds an ordered list of these *candidates* and picks one (007 research R1).
/// Indices point into the word's letters.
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

/// The candidate right before the key: the 001 rules (the letter before the key, or the `u o`
/// pair ending there). `None` if the action can't mark that letter.
fn adjacent_target(letters: &[Letter], action: MarkAction) -> Option<Target> {
    let last = letters.len().checked_sub(1)?;
    let prev = letters.get(last)?;
    // `u o` + horn → the pair, except after `q`, where the `u` belongs to `qu` and only the `o`
    // takes the horn (`quow` → `quơ`). `matches!` with a guard tests a shape and a condition.
    if action.horns_uo() && prev.base == 'o' && last >= 1 {
        let before = letters.get(last - 1).map(|letter| letter.base);
        let after_q = matches!(letters, [.., q, _, _] if q.base == 'q');
        if before == Some('u') && !after_q {
            return Some(Target::UoPair(last - 1));
        }
    }
    let mark = action.mark_for(prev.base)?;
    Some(Target::Single(last, mark))
}

/// Free placement (feature 007): the other letters of the word's vowel group that `action` could
/// mark, from last to first. The vowel group (002) already skips the `u` of `qu…` and the `i` of
/// `gi…`, so `qua` + horn never horns that `u`.
///
/// `free_circumflex`: whether a circumflex may reach back over consonants. The input method
/// decides (Telex: only before a tone key, 007; VNI: always, 008 research R4).
fn free_targets(letters: &[Letter], action: MarkAction, free_circumflex: bool) -> Vec<Target> {
    let mut targets = Vec::new();
    let Some(group) = placement::first_vowel_group(letters) else {
        return targets;
    };
    let base = |index: usize| letters.get(index).map(|letter| letter.base);
    if action.horns_uo() {
        // A `u o` pair inside the group (`duong` + `w` → `đương`).
        for index in group.clone() {
            if base(index) == Some('u') && base(index + 1) == Some('o') && index + 1 < group.end {
                targets.push(Target::UoPair(index));
            }
        }
    }
    let circumflex = matches!(action, MarkAction::Circumflex(_));
    if !circumflex || free_circumflex {
        // `.rev()` walks the range backwards: the vowel nearest the key first.
        for index in group.rev() {
            if let Some(mark) = base(index).and_then(|base| action.mark_for(base)) {
                targets.push(Target::Single(index, mark));
            }
        }
    }
    // A stroke only ever marks the word's first letter: `đ` only starts a syllable (007 R5).
    if action == MarkAction::Stroke && base(0) == Some('d') {
        targets.push(Target::Single(0, Mark::Stroke));
    }
    targets
}

/// Applies `action` to the word: picks the target (007), applies or cancels the mark there.
///
/// With [`MarkPlacement::Strict`] (016) only the letter right before the key counts, as in 001.
pub(crate) fn apply(
    letters: &mut [Letter],
    action: MarkAction,
    free_circumflex: bool,
    placement: MarkPlacement,
) -> MarkOutcome {
    let adjacent = adjacent_target(letters, action);

    if placement == MarkPlacement::Strict {
        // `Option::map_or(default, f)`: `default` if there is no adjacent target, otherwise
        // `f(target)`. No validity check: 001 marked the letter before the key whatever came of it.
        return adjacent.map_or(MarkOutcome::NotMark, |target| target.try_apply(letters));
    }

    // The candidates in order: the letter before the key (001), then free targets (007).
    // `Option::into_iter` yields zero or one item, so it can start a `Vec`.
    let mut candidates: Vec<Target> = adjacent.into_iter().collect();
    for target in free_targets(letters, action, free_circumflex) {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn word(s: &str) -> Vec<Letter> {
        s.chars().map(Letter::new).collect()
    }

    fn marks(letters: &[Letter]) -> Vec<Mark> {
        letters.iter().map(|letter| letter.mark).collect()
    }

    #[test]
    fn any_vowel_circumflex_finds_the_vowel_that_fits() {
        // VNI `6` (008): `tieng` → `tiêng`, the `e`, behind consonants.
        let mut letters = word("tieng");
        assert_eq!(
            apply(
                &mut letters,
                MarkAction::Circumflex(None),
                true,
                MarkPlacement::Free
            ),
            MarkOutcome::Applied
        );
        assert_eq!(letters[2].mark, Mark::Circumflex);
    }

    #[test]
    fn horn_never_breves_and_breve_never_horns() {
        let mut letters = word("a");
        assert_eq!(
            apply(&mut letters, MarkAction::Horn, true, MarkPlacement::Free),
            MarkOutcome::NotMark
        );
        let mut letters = word("o");
        assert_eq!(
            apply(&mut letters, MarkAction::Breve, true, MarkPlacement::Free),
            MarkOutcome::NotMark
        );
        let mut letters = word("ca");
        assert_eq!(
            apply(&mut letters, MarkAction::Breve, true, MarkPlacement::Free),
            MarkOutcome::Applied
        );
        assert_eq!(marks(&letters), [Mark::None, Mark::Breve]);
    }

    #[test]
    fn horn_marks_the_uo_pair_like_telex_w() {
        let mut letters = word("nguoi");
        assert_eq!(
            apply(&mut letters, MarkAction::Horn, true, MarkPlacement::Free),
            MarkOutcome::Applied
        );
        assert_eq!((letters[2].mark, letters[3].mark), (Mark::Horn, Mark::Horn));
    }

    #[test]
    fn without_free_circumflex_only_the_adjacent_vowel_counts() {
        let mut letters = word("tien");
        assert_eq!(
            apply(
                &mut letters,
                MarkAction::Circumflex(None),
                false,
                MarkPlacement::Free
            ),
            MarkOutcome::NotMark
        );
    }

    // ---- Feature 016: strict placement ----

    #[test]
    fn strict_marks_the_letter_right_before_the_key() {
        let mut letters = word("ca");
        let outcome = apply(&mut letters, MarkAction::Breve, true, MarkPlacement::Strict);
        assert_eq!(outcome, MarkOutcome::Applied);
        assert_eq!(marks(&letters), [Mark::None, Mark::Breve]);
    }

    #[test]
    fn strict_never_reaches_further_back() {
        // Free placement would horn the `uo` of `duong` (`đương`); strict sees only the `g`.
        let mut letters = word("duong");
        let outcome = apply(&mut letters, MarkAction::Horn, true, MarkPlacement::Strict);
        assert_eq!(outcome, MarkOutcome::NotMark);
        assert!(marks(&letters).iter().all(|&mark| mark == Mark::None));
        // VNI `6` in `tieng`: free reaches the `e`, strict doesn't.
        let mut letters = word("tieng");
        let outcome = apply(
            &mut letters,
            MarkAction::Circumflex(None),
            true,
            MarkPlacement::Strict,
        );
        assert_eq!(outcome, MarkOutcome::NotMark);
        // `d` + stroke at the start only when it is right before the key.
        let mut letters = word("di");
        let outcome = apply(
            &mut letters,
            MarkAction::Stroke,
            true,
            MarkPlacement::Strict,
        );
        assert_eq!(outcome, MarkOutcome::NotMark);
    }

    #[test]
    fn strict_keeps_the_uo_pair_and_the_qu_exception() {
        let mut letters = word("nguo");
        let outcome = apply(
            &mut letters,
            MarkAction::HornOrBreve,
            true,
            MarkPlacement::Strict,
        );
        assert_eq!(outcome, MarkOutcome::Applied);
        assert_eq!((letters[2].mark, letters[3].mark), (Mark::Horn, Mark::Horn));
        let mut letters = word("quo");
        let outcome = apply(
            &mut letters,
            MarkAction::HornOrBreve,
            true,
            MarkPlacement::Strict,
        );
        assert_eq!(outcome, MarkOutcome::Applied);
        assert_eq!(marks(&letters), [Mark::None, Mark::None, Mark::Horn]);
    }

    #[test]
    fn strict_still_cancels() {
        let mut letters = word("ca");
        apply(&mut letters, MarkAction::Breve, true, MarkPlacement::Strict);
        let outcome = apply(&mut letters, MarkAction::Breve, true, MarkPlacement::Strict);
        assert_eq!(outcome, MarkOutcome::Cancelled);
        assert_eq!(marks(&letters), [Mark::None, Mark::None]);
    }
}
