//! Vietnamese spelling rules: is this a Vietnamese syllable, or could it still become one?
//!
//! Used by restore (feature 004): words that can't be Vietnamese give back the typed keys.
//! A syllable is `initial? + nucleus + final?` plus a tone. The tables follow Vietnamese
//! orthography, cross-checked against UniKey's vowel and consonant tables (see
//! specs/004-restore-english-words/data-model.md and docs/journey/004-restore-english-words.md).
//!
//! The checks work on the word rendered **lowercase and without tone** (`"tiêng"`), so the
//! tables can be written as plain text.

use crate::letter::{Letter, Mark};
use crate::placement;
use crate::tone::Tone;

// `&'static [&'static str]`: a slice of string slices, all compiled into the program.
// `'static` is the lifetime of data that lives for the whole run, so references to it can never
// dangle and can be used anywhere without copying.

/// Initial consonants. "No initial" is handled by the parser, not listed here.
const INITIALS: &[&str] = &[
    "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh", "nh",
    "p", "ph", "qu", "r", "s", "t", "th", "tr", "v", "x",
];

/// Final consonants.
const FINALS: &[&str] = &["c", "ch", "m", "n", "ng", "nh", "p", "t"];

/// Stop finals: a syllable ending in one of these takes only sắc or nặng.
const STOP_FINALS: &[&str] = &["c", "ch", "p", "t"];

/// A vowel combination and where it may stand.
struct Nucleus {
    /// The vowels, lowercase, with letter marks (`"ươ"`).
    text: &'static str,
    /// May end the syllable (no final consonant).
    open: bool,
    /// May be followed by a final consonant.
    closed: bool,
}

/// Shorthand constructor so the table below stays short.
///
/// `const fn` means the compiler can run this function while compiling, so it can be used to
/// build the `const NUCLEI` table (a plain `fn` can't be called in a `const`).
const fn n(text: &'static str, open: bool, closed: bool) -> Nucleus {
    Nucleus { text, open, closed }
}

/// Vowel combinations (data-model.md, "Nuclei").
///
/// `#[rustfmt::skip]` tells `cargo fmt` to leave this item alone: it would otherwise put each
/// entry on its own line (60 lines instead of 20).
#[rustfmt::skip]
const NUCLEI: &[Nucleus] = &[
    // One vowel. `ă`, `â` need a final. `y` takes one after `qu` (`quýt`, `Quỳnh`).
    n("a", true, true), n("ă", false, true), n("â", false, true), n("e", true, true),
    n("ê", true, true), n("i", true, true), n("o", true, true), n("ô", true, true),
    n("ơ", true, true), n("u", true, true), n("ư", true, true), n("y", true, true),
    // Two vowels.
    n("ai", true, false), n("ao", true, false), n("au", true, false), n("âu", true, false),
    n("ay", true, false), n("ây", true, false), n("eo", true, false), n("êu", true, false),
    n("ia", true, false), n("iu", true, false), n("iê", false, true), n("yê", false, true),
    n("oa", true, true), n("oă", false, true), n("oe", true, true), n("oi", true, false),
    n("ôi", true, false), n("ơi", true, false), n("oo", false, true), n("ua", true, false),
    n("uâ", false, true), n("uê", true, true), n("ui", true, false), n("uô", false, true),
    n("uơ", true, false), n("uy", true, true), n("ưa", true, false), n("ưi", true, false),
    // `ươ` needs something after it; open syllables use `uơ` (`thuở`), see 007 FR-003.
    n("ươ", false, true), n("ưu", true, false),
    // Three vowels.
    n("iêu", true, false), n("yêu", true, false), n("oai", true, false), n("oao", true, false),
    n("oay", true, false), n("oeo", true, false), n("uây", true, false), n("uôi", true, false),
    n("uya", true, false), n("uyê", false, true), n("uyu", true, false), n("ươi", true, false),
    n("ươu", true, false),
];

/// Whether `letters` with `tone` is a complete Vietnamese syllable (FR-003, FR-004).
///
/// Used when a word ends. A stop final (`c ch p t`) needs sắc or nặng: `kêp` is not complete.
pub(crate) fn is_valid_syllable(letters: &[Letter], tone: Tone) -> bool {
    let word = render(letters);
    let tone_ok_before_stop = matches!(tone, Tone::Acute | Tone::DotBelow);
    // `any` stops at the first `true`: "is there some way to read the word as a syllable?"
    after_initials(&word).any(|rest| {
        NUCLEI.iter().any(|nucleus| {
            // `strip_prefix` returns `Some(remainder)` only if `rest` starts with the nucleus.
            match rest.strip_prefix(nucleus.text) {
                Some("") => nucleus.open,
                Some(fin) => {
                    nucleus.closed
                        && FINALS.contains(&fin)
                        && (!STOP_FINALS.contains(&fin) || tone_ok_before_stop)
                }
                None => false,
            }
        })
    })
}

/// Whether more keys could still turn `letters` into a Vietnamese syllable (FR-002).
///
/// The tone is ignored (a later tone key can change it), and the next key may still add a mark
/// to the last letter (001's rules are adjacent-only), so those variants are tried too.
pub(crate) fn could_become_valid(letters: &[Letter]) -> bool {
    variants(letters)
        .iter()
        .any(|word| is_prefix_of_syllable(word))
}

/// `word` (rendered) is the beginning of some syllable.
fn is_prefix_of_syllable(word: &str) -> bool {
    // Still typing the initial: `q` → `qu`, `ng` → `ngh`.
    if INITIALS.iter().any(|initial| initial.starts_with(word)) {
        return true;
    }
    after_initials(word).any(|rest| {
        NUCLEI.iter().any(|nucleus| {
            // Still typing the vowels (`ti` → `tiê…`), or vowels done and typing the final.
            nucleus.text.starts_with(rest)
                || rest
                    .strip_prefix(nucleus.text)
                    .is_some_and(|fin| nucleus.closed && FINALS.iter().any(|f| f.starts_with(fin)))
        })
    })
}

/// Every way to remove an initial from `word`: no initial, and each initial it starts with.
///
/// All matches, not only the longest: `gìn` is `g·i·n`, while `già` is `gi·a`.
/// Returns an iterator borrowing `word`, so nothing is copied (`'_` ties the two lifetimes).
fn after_initials(word: &str) -> impl Iterator<Item = &str> + '_ {
    std::iter::once(word).chain(
        INITIALS
            .iter()
            .filter_map(move |initial| word.strip_prefix(initial)),
    )
}

/// The word lowercase, without tone: what the tables are written in.
fn render(letters: &[Letter]) -> String {
    letters
        .iter()
        .map(|letter| {
            Letter {
                upper: false,
                ..*letter
            }
            .to_char()
        })
        .collect()
}

/// The word as it is, plus each form the *next* key could give it with a letter mark.
///
/// With free placement (feature 007) the next mark key can reach any vowel of the vowel group,
/// not only the last letter: `duon` could still become `đươn…` with one `w`. So every possible
/// mark on every unmarked vowel of the group is tried, plus the `ươ` pair. (This list is built
/// here rather than by calling `telex::mark_key`, which itself asks `could_become_valid`.)
fn variants(letters: &[Letter]) -> Vec<String> {
    let mut out = vec![render(letters)];
    let Some(group) = placement::first_vowel_group(letters) else {
        return out;
    };
    for index in group.clone() {
        let Some(letter) = letters.get(index) else {
            continue;
        };
        if letter.mark != Mark::None {
            continue;
        }
        let marks: &[Mark] = match letter.base {
            'a' => &[Mark::Circumflex, Mark::Breve],
            'e' => &[Mark::Circumflex],
            'o' => &[Mark::Circumflex, Mark::Horn],
            'u' => &[Mark::Horn],
            _ => &[],
        };
        for &mark in marks {
            // `to_vec` copies the letters (`Letter` is `Copy`), so the engine's word is untouched.
            let mut copy = letters.to_vec();
            if let Some(target) = copy.get_mut(index) {
                target.mark = mark;
            }
            out.push(render(&copy));
        }
        // `u o` + `w` → `ươ`.
        let next_is_o = letters.get(index + 1).is_some_and(|next| next.base == 'o');
        if letter.base == 'u' && next_is_o && index + 1 < group.end {
            let mut copy = letters.to_vec();
            if let Some([u, o]) = copy.get_mut(index..index + 2) {
                u.mark = Mark::Horn;
                o.mark = Mark::Horn;
            }
            out.push(render(&copy));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marks::MarkOutcome;
    use crate::telex;

    /// Builds letters the way the engine does (Telex marks, then plain letters).
    fn word(keys: &str) -> Vec<Letter> {
        let mut letters = Vec::new();
        for key in keys.chars() {
            if telex::mark_key(&mut letters, key) == MarkOutcome::NotMark {
                letters.push(Letter::new(key));
            }
        }
        letters
    }

    fn valid(keys: &str, tone: Tone) -> bool {
        is_valid_syllable(&word(keys), tone)
    }

    #[test]
    fn real_syllables_are_valid() {
        let cases = [
            ("tieeng", Tone::Acute),    // tiếng
            ("dduowc", Tone::DotBelow), // được
            ("nguowi", Tone::Grave),    // người
            ("khuyu", Tone::HookAbove), // khuỷu
            ("quooc", Tone::Acute),     // quốc
            ("giuwa", Tone::Tilde),     // giữa
            ("gin", Tone::Grave),       // gìn: `g·i·n`
            ("gia", Tone::Grave),       // già: `gi·a`
            ("y", Tone::Acute),         // ý
            ("ruwowu", Tone::DotBelow), // rượu
            ("hoawc", Tone::DotBelow),  // hoặc
            ("quynh", Tone::Grave),     // Quỳnh: `qu·y·nh`
            ("quyt", Tone::Acute),      // quýt
        ];
        for (keys, tone) in cases {
            assert!(valid(keys, tone), "{keys} {tone:?}");
        }
        // `oo` + `ng` (xoong): built directly, because Telex `oo` makes `ô`.
        assert!(is_valid_syllable(
            &"xoong".chars().map(Letter::new).collect::<Vec<_>>(),
            Tone::None
        ));
    }

    #[test]
    fn non_syllables_are_invalid() {
        assert!(!valid("keep", Tone::None)); // kêp: stop final without sắc/nặng
        assert!(!valid("tet", Tone::Tilde)); // tẽt
        assert!(!valid("book", Tone::None)); // bôk: `k` is not a final
        assert!(!valid("cae", Tone::Acute)); // `ae` is not a nucleus
        assert!(!valid("add", Tone::None)); // ađ
        assert!(!valid("aw", Tone::None)); // ă alone (the engine keeps one-letter words anyway)
        assert!(!valid("fix", Tone::None)); // `f` is not Vietnamese
    }

    #[test]
    fn prefixes_that_can_still_become_syllables() {
        for keys in [
            "t", "ti", "tie", "nguo", "q", "qu", "ngh", "keep", "tet", "dduow", "tuo",
        ] {
            assert!(could_become_valid(&word(keys)), "{keys}");
        }
    }

    #[test]
    fn hopeless_words() {
        for keys in ["cla", "fi", "add", "cae", "epr", "good", "succ", "wi", "ab"] {
            assert!(!could_become_valid(&word(keys)), "{keys}");
        }
        // Plain letters b-a-n-a (vowels split by a consonant). Typed through Telex since 007,
        // `bana` would become `bân` (free circumflex), so build the letters directly.
        let plain: Vec<Letter> = "bana".chars().map(Letter::new).collect();
        assert!(!could_become_valid(&plain));
    }
}
