//! Property-based guard tests (SC-003, FR-006, FR-007).
//!
//! Instead of hand-picked examples, `proptest` generates many random inputs and checks that
//! a rule ("property") holds for all of them. When one fails, it *shrinks* the input to the
//! smallest failing case. Run more cases with `PROPTEST_CASES=10000 cargo test --test properties`.
//!
//! These are *guard* tests: they already hold for the pass-through engine and must keep
//! holding as Telex rules are added. Feature 004: every property also gets a random
//! `restore: bool`, so it is checked with restore on and off (SC-005). Feature 016: also a random
//! mark placement and split-vowel tone target.

use minuxkey_core::{
    BACKSPACE, Config, Engine, InputMethod, KeyOutcome, MarkPlacement, SplitToneTarget, ToneStyle,
    transform_text, transform_text_with,
};
use proptest::prelude::*;
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::{UnicodeNormalization, is_nfc};

/// The only characters the engine may introduce that were not typed: the 14 letters of
/// feature 001 plus the 120 toned vowels of feature 002 (lower and upper case).
const VIETNAMESE_LETTERS: &str = concat!(
    "âăêôơưđÂĂÊÔƠƯĐ",
    "áàảãạắằẳẵặấầẩẫậéèẻẽẹếềểễệíìỉĩịóòỏõọốồổỗộớờởỡợúùủũụứừửữựýỳỷỹỵ",
    "ÁÀẢÃẠẮẰẲẴẶẤẦẨẪẬÉÈẺẼẸẾỀỂỄỆÍÌỈĨỊÓÒỎÕỌỐỒỔỖỘỚỜỞỠỢÚÙỦŨỤỨỪỬỮỰÝỲỶỸỴ",
);

/// Feature 008: either input method, so every property below holds for Telex and VNI.
fn any_method() -> impl Strategy<Value = InputMethod> {
    // `prop_oneof!` picks one of the strategies at random; `Just(x)` always yields `x`.
    prop_oneof![Just(InputMethod::Telex), Just(InputMethod::Vni)]
}

/// Feature 009: either tone style.
fn any_tone_style() -> impl Strategy<Value = ToneStyle> {
    prop_oneof![Just(ToneStyle::New), Just(ToneStyle::Old)]
}

/// Feature 016: either mark placement.
fn any_placement() -> impl Strategy<Value = MarkPlacement> {
    prop_oneof![Just(MarkPlacement::Free), Just(MarkPlacement::Strict)]
}

/// Feature 016: any split-vowel tone target.
fn any_split_tone() -> impl Strategy<Value = SplitToneTarget> {
    prop_oneof![
        Just(SplitToneTarget::FirstGroup),
        Just(SplitToneTarget::LastGroup),
        Just(SplitToneTarget::PlainLetter),
    ]
}

proptest! {
    /// Any text at all (any Unicode `char`, including combining marks): no panic.
    #[test]
    fn never_panics(keys in prop::collection::vec(any::<char>(), 0..=32), restore in any::<bool>(), method in any_method(), tone_style in any_tone_style(), placement in any_placement(), split_tone in any_split_tone()) {
        let input: String = keys.into_iter().collect();
        let _ = transform_text_with(&input, Config { restore, method, tone_style, placement, split_tone });
    }

    /// NFC text without combining marks (what a keyboard sends) gives NFC output.
    ///
    /// Combining marks are excluded on purpose: the engine passes them through, so typing
    /// `o`, `w`, U+0309 gives `ơ` + U+0309, which is not NFC (`ở` exists). Typed tones are
    /// handled by the engine itself from feature 002 on.
    #[test]
    fn output_is_nfc(keys in prop::collection::vec(any::<char>(), 0..=32), restore in any::<bool>(), method in any_method(), tone_style in any_tone_style(), placement in any_placement(), split_tone in any_split_tone()) {
        let input: String = keys
            .into_iter()
            .filter(|&c| !is_combining_mark(c))
            .collect::<String>()
            .nfc()
            .collect();
        let output = transform_text_with(&input, Config { restore, method, tone_style, placement, split_tone });
        prop_assert!(is_nfc(&output), "not NFC: {output:?} (input {input:?})");
    }

    /// Text without any Telex key passes through unchanged: no mark keys (a e o u d w)
    /// and, since feature 002, no tone keys (s f r x j z).
    #[test]
    fn text_without_telex_keys_is_unchanged(input in "[bcghiklmnpqtvy0-9 .,]{0,32}", restore in any::<bool>()) {
        prop_assert_eq!(transform_text_with(&input, Config { restore, ..Config::default() }), input);
    }

    /// The output contains only characters that were typed, or Vietnamese marked letters.
    ///
    /// 004: letters are compared ignoring ASCII case. After Backspace, a restored word gives the
    /// keys that would type what was left (FR-007), and the case of a typed tone key isn't kept.
    #[test]
    fn output_chars_come_from_input_or_marked_letters(input in "[a-zA-Z0-9 .\\x08]{0,32}", restore in any::<bool>(), method in any_method(), tone_style in any_tone_style(), placement in any_placement(), split_tone in any_split_tone()) {
        let output = transform_text_with(&input, Config { restore, method, tone_style, placement, split_tone });
        let typed = input.to_ascii_lowercase();
        for c in output.chars() {
            prop_assert!(
                typed.contains(c.to_ascii_lowercase()) || VIETNAMESE_LETTERS.contains(c),
                "unexpected {c:?} in {output:?} (input {input:?})"
            );
        }
    }

    /// SC-004 (feature 002): no output word carries more than one tone mark.
    ///
    /// Checked from the output alone: each toned vowel is decomposed (NFD) into base letter
    /// + combining marks, and the five tone marks are counted per word.
    #[test]
    fn at_most_one_tone_per_word(input in "[a-zA-Z0-9 .\\x08]{0,32}", restore in any::<bool>(), method in any_method(), tone_style in any_tone_style(), placement in any_placement(), split_tone in any_split_tone()) {
        let output = transform_text_with(&input, Config { restore, method, tone_style, placement, split_tone });
        // Split where the engine ends words: in Telex a digit ends the word too (008).
        let ends_word = |c: char| c == ' ' || c == '.' || (method == InputMethod::Telex && c.is_ascii_digit());
        for word in output.split(ends_word) {
            let tones = word.nfd().filter(|&c| TONE_MARKS.contains(&c)).count();
            prop_assert!(tones <= 1, "{tones} tones in {word:?} (input {input:?})");
        }
    }
}

/// Combining tone marks: grave, acute, tilde, hook above, dot below.
const TONE_MARKS: [char; 5] = ['\u{0300}', '\u{0301}', '\u{0303}', '\u{0309}', '\u{0323}'];

proptest! {
    /// Feature 003 guard: one Backspace per character shown empties the word, and one more
    /// Backspace is passed through (Q2: Backspace removes the last character shown).
    #[test]
    fn backspace_per_character_empties_the_word(input in "[a-zA-Z]{1,16}", restore in any::<bool>(), method in any_method(), tone_style in any_tone_style(), placement in any_placement(), split_tone in any_split_tone()) {
        let mut engine = Engine::with_config(Config { restore, method, tone_style, placement, split_tone });
        for key in input.chars() {
            engine.process_key(key);
        }
        let shown = engine.preedit().chars().count();
        for _ in 0..shown {
            prop_assert_eq!(engine.process_key(BACKSPACE), KeyOutcome::Composing);
        }
        prop_assert_eq!(engine.preedit(), "");
        prop_assert_eq!(
            engine.process_key(BACKSPACE),
            KeyOutcome::WordEnded { word: String::new(), key: BACKSPACE }
        );
    }
}

proptest! {
    /// Feature 004 (SC-005): restore either changes nothing, or gives back exactly the typed
    /// keys. Without Backspace, a restored word is always its keys, letter for letter.
    #[test]
    fn restore_gives_telex_output_or_the_typed_keys(word in "[a-zA-Z]{1,16}") {
        let restored = transform_text(&word);
        let telex = transform_text_with(&word, Config { restore: false, ..Config::default() });
        prop_assert!(
            restored == telex || restored == word,
            "{word:?}: restore on {restored:?}, off {telex:?}"
        );
    }
}

proptest! {
    /// Feature 008: in VNI only digits are tone and mark keys, so text without digits comes out
    /// exactly as typed, with restore on or off.
    #[test]
    fn vni_text_without_digits_is_unchanged(input in "[a-zA-Z .,]{0,32}", restore in any::<bool>()) {
        let vni = Config { restore, method: InputMethod::Vni, ..Config::default() };
        prop_assert_eq!(transform_text_with(&input, vni), input);
    }

    /// Feature 008: in VNI too, restore either changes nothing or gives back the typed keys.
    #[test]
    fn vni_restore_gives_vni_output_or_the_typed_keys(word in "[a-z0-9]{1,16}") {
        let on = Config { restore: true, method: InputMethod::Vni, ..Config::default() };
        let off = Config { restore: false, method: InputMethod::Vni, ..Config::default() };
        let restored = transform_text_with(&word, on);
        let plain = transform_text_with(&word, off);
        prop_assert!(
            restored == plain || restored == word,
            "{word:?}: restore on {restored:?}, off {plain:?}"
        );
    }
}

proptest! {
    /// Feature 016 (research R6): with restore on, the split-vowel tone target never shows: a word
    /// whose vowels split goes back to its typed keys at once, whatever the target.
    #[test]
    fn with_restore_on_the_split_tone_target_changes_nothing(input in "[a-zA-Z0-9 .\\x08]{0,32}", method in any_method(), tone_style in any_tone_style(), placement in any_placement()) {
        let config = |split_tone| Config { restore: true, method, tone_style, placement, split_tone };
        let first = transform_text_with(&input, config(SplitToneTarget::FirstGroup));
        prop_assert_eq!(&transform_text_with(&input, config(SplitToneTarget::LastGroup)), &first);
        prop_assert_eq!(&transform_text_with(&input, config(SplitToneTarget::PlainLetter)), &first);
    }
}
