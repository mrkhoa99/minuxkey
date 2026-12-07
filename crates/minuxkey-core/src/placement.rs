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

/// The letters that can carry the tone: the word's first run of consecutive vowels.
///
/// Returns `None` if the word has no vowel. Rule 1 lives here: in `qu…` and `gi…` the
/// `u`/`i` belongs to the consonant, unless it is the only vowel (`gì`).
///
/// **Single choke point** for the future "which vowel group" setting (roadmap 016,
/// clarification Q2): only this function decides that the *first* group is used.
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

/// Index of the letter that shows the word's tone, or `None` if the word has no vowel
/// (then a tone key is typed as a plain letter, FR-007).
pub(crate) fn tone_position(letters: &[Letter], style: ToneStyle) -> Option<usize> {
    let group = first_vowel_group(letters)?;
    // `Range` is not `Copy`, so we clone it to slice with it and still use it afterwards.
    let vowels = &letters[group.clone()];

    // Rule 2: a marked vowel takes the tone; with several (`ươ`), the last one (`ơ`).
    // `rposition` searches from the end and returns the index within `vowels`.
    if let Some(offset) = vowels.iter().rposition(|letter| letter.has_vowel_mark()) {
        return Some(group.start + offset);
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
    Some(group.start + offset)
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
        tone_position(&word(keys), ToneStyle::New)
    }

    // ---- Feature 009: old style ----

    #[test]
    fn old_style_puts_the_tone_on_the_first_vowel_of_open_pairs() {
        for (keys, new, old) in [("hoa", 2, 1), ("hoe", 2, 1), ("thuy", 3, 2), ("uy", 1, 0)] {
            assert_eq!(
                tone_position(&word(keys), ToneStyle::New),
                Some(new),
                "{keys}"
            );
            assert_eq!(
                tone_position(&word(keys), ToneStyle::Old),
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
                tone_position(&word(keys), ToneStyle::Old),
                tone_position(&word(keys), ToneStyle::New),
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
}
