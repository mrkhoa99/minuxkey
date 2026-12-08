//! Where the tone goes: the six new-style placement rules of spec 002 (User Story 2).
//!
//! Pure functions over the letters of a word, so each rule is unit-tested on its own.
//! See specs/002-telex-tone-marks/data-model.md ("Placement algorithm").

use std::ops::Range;

use crate::letter::{Letter, Mark};

/// Where the tone goes in open `oa`, `oe`, `uy` (feature 009): `hoà` (new) or `hòa` (old).
///
/// ```
/// use minuxkey_core::{Config, ToneStyle, transform_text_with};
///
/// let old = Config { tone_style: ToneStyle::Old, ..Config::default() };
/// assert_eq!(transform_text_with("hoaf thuyr", old), "hòa thủy");
/// assert_eq!(transform_text_with("hoaf thuyr", Config::default()), "hoà thuỷ");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ToneStyle {
    /// New style, the default: the second vowel of `oa`, `oe`, `uy` (`hoà`, `khoẻ`, `thuỷ`).
    #[default]
    New,
    /// Old (traditional) style: the first vowel when nothing follows (`hòa`, `khỏe`, `thủy`).
    Old,
}

/// Where the tone goes when a word's vowels are split by consonants (feature 016).
///
/// No Vietnamese syllable has two groups of vowels, so this only matters for other words, and
/// only with restore off: with restore on such a word goes back to its typed keys as soon as its
/// vowels split.
///
/// ```
/// use minuxkey_core::{Config, SplitToneTarget, transform_text_with};
///
/// let off = Config { restore: false, ..Config::DEFAULT };
/// let last = Config { split_tone: SplitToneTarget::LastGroup, ..off };
/// let plain = Config { split_tone: SplitToneTarget::PlainLetter, ..off };
/// assert_eq!(transform_text_with("minus", off), "mínu");
/// assert_eq!(transform_text_with("minus", last), "minú");
/// assert_eq!(transform_text_with("minus", plain), "minus");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum SplitToneTarget {
    /// The first group of vowels, the default (feature 002, FR-008a): `minus` → `mínu`.
    #[default]
    FirstGroup,
    /// The last group of vowels: `minus` → `minú`.
    LastGroup,
    /// No tone: every tone key of the word is a plain letter (or digit) where it was typed:
    /// `minus` → `minus`.
    PlainLetter,
}

/// The letters that can carry the tone: the word's first run of consecutive vowels.
///
/// Returns `None` if the word has no vowel. Rule 1 lives here: in `qu…` and `gi…` the
/// `u`/`i` belongs to the consonant, unless it is the only vowel (`gì`).
///
/// Letter marks (007), spelling and `has_vowel` always use this first group. Only where the
/// *tone* shows can use another group: see [`vowel_group`] (feature 016).
pub(crate) fn first_vowel_group(letters: &[Letter]) -> Option<Range<usize>> {
    // `?` on an `Option`: if there is no vowel, return `None` from the function right here.
    let mut start = letters.iter().position(|letter| letter.is_vowel())?;
    // The group ends at the first non-vowel after `start`, or at the end of the word.
    let end = letters[start..]
        .iter()
        .position(|letter| !letter.is_vowel())
        .map_or(letters.len(), |offset| start + offset);

    // Rule 1: `qu…` / `gi…` with another vowel after the `u`/`i` → skip it. `start == 1`
    // guarantees `letters[0]` and `letters[1]` exist, so the indexing below cannot panic.
    if start == 1 && end - start >= 2 {
        let consonant_pair = matches!((letters[0].base, letters[1].base), ('q', 'u') | ('g', 'i'));
        if consonant_pair {
            start += 1;
        }
    }
    Some(start..end)
}

/// The word's last run of consecutive vowels, or `None` if it has no vowel. When the word has
/// one group (every Vietnamese word), this is [`first_vowel_group`], `qu`/`gi` rule included.
fn last_vowel_group(letters: &[Letter]) -> Option<Range<usize>> {
    let first = first_vowel_group(letters)?;
    // `rposition` searches from the end: the last vowel, then the last non-vowel before it.
    let end = letters.iter().rposition(|letter| letter.is_vowel())? + 1;
    let start = letters[..end]
        .iter()
        .rposition(|letter| !letter.is_vowel())
        .map_or(0, |index| index + 1);
    // The last run starts inside the first group: it *is* the first group.
    if start < first.end {
        Some(first)
    } else {
        Some(start..end)
    }
}

/// The group of vowels that shows the tone for `target` (feature 016, research R4).
///
/// `PlainLetter` uses the first group: once such a word's vowels split, the engine turns its tone
/// keys back into letters (`Engine::split_plain_letters`), so there is no tone left to place.
pub(crate) fn vowel_group(letters: &[Letter], target: SplitToneTarget) -> Option<Range<usize>> {
    match target {
        SplitToneTarget::LastGroup => last_vowel_group(letters),
        SplitToneTarget::FirstGroup | SplitToneTarget::PlainLetter => first_vowel_group(letters),
    }
}

/// `group` grown to the end of its run of vowels in `letters` (feature 016).
///
/// A group found in the first letters of a word (`letters[..n]`) stops at `n`, even when the
/// vowels go on after it: in `eeA` made literal after its first `e`, the group found in `e` is
/// `0..1`, but in the word it is `0..3`.
pub(crate) fn whole_group(letters: &[Letter], group: Range<usize>) -> Range<usize> {
    // `skip(n)` starts the walk at index `n`; `take_while` stops at the first non-vowel.
    let more = letters
        .iter()
        .skip(group.end)
        .take_while(|letter| letter.is_vowel())
        .count();
    group.start..group.end + more
}

/// Whether the word's vowels form more than one group (`minu`, `hotel`): never true of a
/// Vietnamese syllable (feature 016).
pub(crate) fn has_split_vowels(letters: &[Letter]) -> bool {
    first_vowel_group(letters) != last_vowel_group(letters)
}

/// Index of the letter that shows the word's tone, or `None` if the word has no vowel
/// (then a tone key is typed as a plain letter, FR-007). `target` picks the group when the
/// vowels are split (016).
// Only the unit tests below call it: the engine chooses the group itself (`Engine::tone_index`).
#[cfg(test)]
pub(crate) fn tone_position(
    letters: &[Letter],
    style: ToneStyle,
    target: SplitToneTarget,
) -> Option<usize> {
    let group = vowel_group(letters, target)?;
    Some(tone_position_in(letters, group, style))
}

/// Index of the letter of `group` that shows the tone, by rules 2–6 (002, 009). The rules look
/// at the whole word (`letters`), for instance to see whether a final consonant follows.
pub(crate) fn tone_position_in(letters: &[Letter], group: Range<usize>, style: ToneStyle) -> usize {
    // `Range` is not `Copy`, so we clone it to slice with it and still use it afterwards.
    let vowels = &letters[group.clone()];

    // Rule 2: a marked vowel takes the tone; with several (`ươ`), the last one (`ơ`).
    // `rposition` searches from the end and returns the index within `vowels`.
    if let Some(offset) = vowels.iter().rposition(|letter| letter.has_vowel_mark()) {
        return group.start + offset;
    }

    let has_final_consonant = group.end < letters.len();

    // Rules 3–6 as one `match` on the *shape* of the vowel slice. Slice patterns like
    // `[first, second, ..]` bind elements; an `if` after a pattern is a "match guard".
    let offset = match vowels {
        // Rule 3: one vowel.
        [_] => 0,
        // Rule 4: new-style `oa`, `oe`, `uy` → second vowel. Old style (009) has no such rule:
        // the pair falls through to rules 5 and 6 like any other (`hòa`, but still `hoàn`).
        [first, second, ..]
            if style == ToneStyle::New && is_new_style_pair(first.base, second.base) =>
        {
            1
        }
        // Rule 5: vowels followed by a final consonant → last vowel.
        _ if has_final_consonant => vowels.len() - 1,
        // Rule 6: open syllable → first of two, middle (index 1) of three or more.
        [_, _] => 0,
        _ => 1,
    };
    group.start + offset
}

/// Feature 007: `u` + horned `o` shows `uơ` when nothing follows the `o` (`thuở`, `huơ`) and
/// `ươ` as soon as anything does (`đương`, `người`, `rượu`). Run after every key and Backspace,
/// because what follows isn't known when the `w` is typed (`dduow` + `ng`).
///
/// Only inside the vowel group, which already skips the `u` of `qu…` (`quơ` is never touched).
pub(crate) fn normalize_uo_horn(letters: &mut [Letter]) {
    let Some(group) = first_vowel_group(letters) else {
        return;
    };
    let len = letters.len();
    // `index + 1 < group.end` keeps both letters inside the group (and the slice).
    for index in group.start..group.end.saturating_sub(1) {
        // `get_mut(range)` gives both letters at once as a mutable sub-slice, without panicking.
        if let Some([u, o]) = letters.get_mut(index..index + 2) {
            if u.base == 'u' && o.base == 'o' && o.mark == Mark::Horn {
                let something_follows = index + 2 < len;
                u.mark = if something_follows {
                    Mark::Horn
                } else {
                    Mark::None
                };
            }
        }
    }
}

/// The new-style pairs `oa`, `oe`, `uy` (rule 4, new style only; feature 009).
fn is_new_style_pair(first: char, second: char) -> bool {
    matches!((first, second), ('o', 'a') | ('o', 'e') | ('u', 'y'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telex;

    /// Builds a word the way the engine does in feature 001: Telex marks, then plain letters.
    fn word(keys: &str) -> Vec<Letter> {
        let mut letters = Vec::new();
        for key in keys.chars() {
            if telex::mark_key(&mut letters, key) == crate::marks::MarkOutcome::NotMark {
                letters.push(Letter::new(key));
            }
        }
        letters
    }

    fn pos(keys: &str) -> Option<usize> {
        tone_position(&word(keys), ToneStyle::New, SplitToneTarget::FirstGroup)
    }

    // ---- Feature 009: old style ----

    #[test]
    fn old_style_puts_the_tone_on_the_first_vowel_of_open_pairs() {
        for (keys, new, old) in [("hoa", 2, 1), ("hoe", 2, 1), ("thuy", 3, 2), ("uy", 1, 0)] {
            assert_eq!(
                tone_position(&word(keys), ToneStyle::New, SplitToneTarget::FirstGroup),
                Some(new),
                "{keys}"
            );
            assert_eq!(
                tone_position(&word(keys), ToneStyle::Old, SplitToneTarget::FirstGroup),
                Some(old),
                "{keys}"
            );
        }
    }

    #[test]
    fn old_style_changes_nothing_else() {
        for keys in [
            "hoan", "toan", "huyt", "ngoai", "xoay", "khuyu", "qua", "tieeng", "nguowi",
        ] {
            assert_eq!(
                tone_position(&word(keys), ToneStyle::Old, SplitToneTarget::FirstGroup),
                tone_position(&word(keys), ToneStyle::New, SplitToneTarget::FirstGroup),
                "{keys}"
            );
        }
    }

    #[test]
    fn no_vowel_means_no_position() {
        assert_eq!(pos(""), None);
        assert_eq!(pos("nh"), None);
        assert_eq!(pos("str"), None);
    }

    #[test]
    fn rule_1_qu_and_gi_belong_to_the_consonant() {
        assert_eq!(first_vowel_group(&word("qua")), Some(2..3));
        assert_eq!(pos("qua"), Some(2)); // quá
        assert_eq!(pos("quy"), Some(2)); // quý
        assert_eq!(pos("quooc"), Some(2)); // quốc
        assert_eq!(first_vowel_group(&word("gia")), Some(2..3));
        assert_eq!(pos("gia"), Some(2)); // già
        assert_eq!(pos("giuwa"), Some(2)); // giữa
        assert_eq!(pos("giow"), Some(2)); // giờ
    }

    #[test]
    fn rule_1_exception_gi_when_i_is_the_only_vowel() {
        assert_eq!(first_vowel_group(&word("gi")), Some(1..2));
        assert_eq!(pos("gi"), Some(1)); // gì
        assert_eq!(pos("gin"), Some(1)); // gìn
    }

    #[test]
    fn rule_2_marked_vowel_wins_and_uo_horn_uses_the_o() {
        assert_eq!(pos("tieeng"), Some(2)); // tiếng
        assert_eq!(pos("dduowc"), Some(2)); // được: đ ư ơ c → ơ
        assert_eq!(pos("nguowi"), Some(3)); // người
        assert_eq!(pos("ruwowu"), Some(2)); // rượu
        assert_eq!(pos("hoawc"), Some(2)); // hoặc
        assert_eq!(pos("tuaan"), Some(2)); // tuần
    }

    #[test]
    fn rule_3_single_vowel() {
        assert_eq!(pos("ba"), Some(1));
        assert_eq!(pos("ty"), Some(1));
        assert_eq!(pos("ddi"), Some(1));
    }

    #[test]
    fn rule_4_new_style_pairs_take_the_second_vowel() {
        assert_eq!(pos("hoa"), Some(2)); // hoà
        assert_eq!(pos("hoe"), Some(2)); // hoè
        assert_eq!(pos("thuy"), Some(3)); // thuý
        assert_eq!(pos("toan"), Some(2)); // toàn (even with a final consonant)
        assert_eq!(pos("ngoai"), Some(3)); // ngoài (three vowels)
        assert_eq!(pos("xoay"), Some(2)); // xoáy
        assert_eq!(pos("khuyu"), Some(3)); // khuỷu
        assert_eq!(pos("huynh"), Some(2)); // huỳnh
    }

    #[test]
    fn rule_5_final_consonant_takes_the_last_vowel() {
        assert_eq!(pos("cuin"), Some(2)); // cuìn (synthetic: real words hit rule 2 or 4)
        assert_eq!(pos("aon"), Some(1)); // aòn
    }

    #[test]
    fn rule_6_open_syllable_first_of_two_middle_of_three() {
        assert_eq!(pos("mua"), Some(1)); // mùa
        assert_eq!(pos("cua"), Some(1)); // của
        assert_eq!(pos("kia"), Some(1)); // kìa
        assert_eq!(pos("mai"), Some(1)); // mái
        assert_eq!(pos("cae"), Some(1)); // cáe (`case`: the `s` was absorbed)
        assert_eq!(pos("aiu"), Some(1)); // synthetic three-vowel group → middle
    }

    #[test]
    fn only_the_first_vowel_group_counts() {
        assert_eq!(first_vowel_group(&word("bana")), Some(1..2));
        assert_eq!(pos("bana"), Some(1)); // bána
        assert_eq!(pos("banana"), Some(1)); // bánana
    }

    // ---- Feature 007 ----

    fn shown(keys: &str) -> String {
        let mut letters = word(keys);
        normalize_uo_horn(&mut letters);
        letters.iter().map(|letter| letter.to_char()).collect()
    }

    #[test]
    fn uo_horn_on_the_o_only_when_nothing_follows() {
        assert_eq!(shown("thuow"), "thuơ");
        assert_eq!(shown("huow"), "huơ");
    }

    #[test]
    fn uo_horn_on_both_when_something_follows() {
        assert_eq!(shown("dduowng"), "đương");
        assert_eq!(shown("nguowi"), "ngươi");
        assert_eq!(shown("huowu"), "hươu");
    }

    #[test]
    fn uo_after_q_is_left_alone() {
        assert_eq!(shown("quow"), "quơ");
        assert_eq!(shown("quown"), "quơn");
    }

    #[test]
    fn junk_groups_never_panic() {
        assert!(pos("oaoa").is_some());
        assert!(pos("aeiouy").is_some());
        assert!(pos("q").is_none());
        assert!(pos("qu").is_some()); // `u` is the only vowel, so it stays a vowel
    }

    // ---- Feature 016: which group shows the tone ----

    #[test]
    fn last_group_is_the_last_run_of_vowels() {
        let group = |keys, target| vowel_group(&word(keys), target);
        assert_eq!(group("minu", SplitToneTarget::FirstGroup), Some(1..2));
        assert_eq!(group("minu", SplitToneTarget::LastGroup), Some(3..4));
        assert_eq!(group("hotel", SplitToneTarget::LastGroup), Some(3..4));
        assert_eq!(group("hetoa", SplitToneTarget::LastGroup), Some(3..5));
        assert_eq!(group("bnt", SplitToneTarget::LastGroup), None);
    }

    #[test]
    fn one_group_is_the_same_for_every_target() {
        // Including the `qu`/`gi` rule, which only the first group can have.
        for keys in [
            "qua", "quooc", "gia", "gi", "nguowi", "tieeng", "ba", "khuyu",
        ] {
            let first = vowel_group(&word(keys), SplitToneTarget::FirstGroup);
            for target in [SplitToneTarget::LastGroup, SplitToneTarget::PlainLetter] {
                assert_eq!(vowel_group(&word(keys), target), first, "{keys} {target:?}");
            }
        }
    }

    #[test]
    fn split_vowels() {
        for keys in ["minu", "hotel", "bani", "minus"] {
            assert!(has_split_vowels(&word(keys)), "{keys}");
        }
        for keys in ["tieeng", "nguowi", "qua", "gi", "khuyu", "nh", ""] {
            assert!(!has_split_vowels(&word(keys)), "{keys}");
        }
    }

    #[test]
    fn last_group_tone_position_uses_the_usual_rules() {
        let at = |keys, style| tone_position(&word(keys), style, SplitToneTarget::LastGroup);
        assert_eq!(at("minu", ToneStyle::New), Some(3)); // minú
        assert_eq!(at("hetoa", ToneStyle::New), Some(4)); // hetoá
        assert_eq!(at("hetoa", ToneStyle::Old), Some(3)); // hetóa
        assert_eq!(at("hoa", ToneStyle::New), Some(2)); // one group: hoà as always
    }
}
