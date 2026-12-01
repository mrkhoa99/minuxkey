//! Letters of the word in progress.
//!
//! The engine does not store the word as a `String`. It stores a list of [`Letter`]s, each
//! remembering *which key* created it (`base`), its case (`upper`), and the diacritic it
//! carries (`mark`). The final characters (`ơ`, `Đ`, …) are produced only when rendering.
//!
//! Why: Vietnamese letters take 2–3 bytes in UTF-8, so editing them inside a `String` is
//! error-prone. Changing a field (`letter.mark = Mark::Horn`) is simple, and later features
//! (tones, backspace, free placement) just add or modify fields. See research.md, R1.

/// A diacritic that changes the shape of a letter. Tones are separate (feature 002).
///
/// `#[derive(...)]` asks the compiler to generate common trait implementations:
/// `Copy` lets a `Mark` be duplicated by simple assignment (it is just a small number), and
/// `PartialEq`/`Eq` allow comparing with `==`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Until the Telex rules exist (T008), only tests construct the non-`None` variants, so the
// compiler would warn "variant is never constructed". `expect` silences that warning *and*
// warns if the warning disappears, which reminds us to delete this line in T008.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "variants are constructed by Telex rules in T008")
)]
pub(crate) enum Mark {
    /// No diacritic: the plain letter.
    None,
    /// `â ê ô`, typed by repeating the vowel (`aa`, `ee`, `oo`).
    Circumflex,
    /// `ă`, typed `aw`.
    Breve,
    /// `ơ ư`, typed `ow`, `uw` (and `uo` + `w` → `ươ`).
    Horn,
    /// `đ`, typed `dd`.
    Stroke,
}

/// One visible letter of the word in progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Letter {
    /// The lowercase ASCII letter that was typed (`'a'`–`'z'`).
    pub(crate) base: char,
    /// Whether the key that created this letter was uppercase. Marks added later never
    /// change it: the first key's case wins (FR-003).
    pub(crate) upper: bool,
    /// The diacritic currently applied.
    pub(crate) mark: Mark,
}

impl Letter {
    /// Creates a plain letter from a typed ASCII letter, remembering its case.
    pub(crate) fn new(key: char) -> Self {
        Letter {
            base: key.to_ascii_lowercase(),
            upper: key.is_ascii_uppercase(),
            mark: Mark::None,
        }
    }

    /// Renders this letter as a single precomposed Unicode character (NFC, FR-006).
    ///
    /// Takes `self` by value: `Letter` is `Copy`, so this costs the same as a reference.
    pub(crate) fn to_char(self) -> char {
        // `match` on a tuple checks both values at once. The last arm, `(base, _)`, catches
        // every other combination, so the match is exhaustive and the compiler is satisfied.
        let lower = match (self.base, self.mark) {
            ('a', Mark::Circumflex) => 'â',
            ('a', Mark::Breve) => 'ă',
            ('e', Mark::Circumflex) => 'ê',
            ('o', Mark::Circumflex) => 'ô',
            ('o', Mark::Horn) => 'ơ',
            ('u', Mark::Horn) => 'ư',
            ('d', Mark::Stroke) => 'đ',
            // Any other pair (including `Mark::None`) renders the plain letter.
            (base, _) => base,
        };

        if self.upper {
            // `to_uppercase()` returns an iterator, because in some languages one lowercase
            // character becomes several uppercase ones (German `ß` → `SS`). For our letters
            // it is always exactly one, but we still handle `None` instead of `unwrap()`.
            lower.to_uppercase().next().unwrap_or(lower)
        } else {
            lower
        }
    }
}

// Unit tests live next to the code they test. `#[cfg(test)]` means this module is compiled
// only by `cargo test`, never into the real library.
#[cfg(test)]
mod tests {
    use super::*;

    fn letter(base: char, upper: bool, mark: Mark) -> Letter {
        Letter { base, upper, mark }
    }

    #[test]
    fn renders_each_marked_letter_in_lower_and_upper_case() {
        let cases = [
            ('a', Mark::Circumflex, 'â', 'Â'),
            ('a', Mark::Breve, 'ă', 'Ă'),
            ('e', Mark::Circumflex, 'ê', 'Ê'),
            ('o', Mark::Circumflex, 'ô', 'Ô'),
            ('o', Mark::Horn, 'ơ', 'Ơ'),
            ('u', Mark::Horn, 'ư', 'Ư'),
            ('d', Mark::Stroke, 'đ', 'Đ'),
        ];
        for (base, mark, lower, upper) in cases {
            assert_eq!(
                letter(base, false, mark).to_char(),
                lower,
                "{base} + {mark:?}"
            );
            assert_eq!(
                letter(base, true, mark).to_char(),
                upper,
                "{base} + {mark:?} (upper)"
            );
        }
    }

    #[test]
    fn unmarked_letter_renders_plain_in_both_cases() {
        assert_eq!(letter('b', false, Mark::None).to_char(), 'b');
        assert_eq!(letter('b', true, Mark::None).to_char(), 'B');
    }

    #[test]
    fn invalid_pair_renders_plain_base() {
        assert_eq!(letter('b', false, Mark::Horn).to_char(), 'b');
        assert_eq!(letter('e', true, Mark::Breve).to_char(), 'E');
    }

    #[test]
    fn new_remembers_case_and_starts_unmarked() {
        assert_eq!(Letter::new('D'), letter('d', true, Mark::None));
        assert_eq!(Letter::new('d'), letter('d', false, Mark::None));
    }

    #[test]
    fn rendered_marked_letters_are_single_precomposed_chars() {
        // Each result is one `char` (one Unicode scalar value), never base + combining mark.
        let s: String = [Mark::Circumflex, Mark::Breve]
            .into_iter()
            .map(|m| letter('a', false, m).to_char())
            .collect();
        assert_eq!(s.chars().count(), 2);
    }
}
