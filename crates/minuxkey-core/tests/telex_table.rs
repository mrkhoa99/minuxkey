//! Table-driven Telex tests: `keystrokes → expected text`.
//!
//! These tables are the executable version of spec.md (user stories + edge cases).
//! Files in `tests/` are *integration tests*: each is compiled as a separate crate that can
//! only use the public API of `minuxkey_core`, exactly like a real user of the library.

use minuxkey_core::{Engine, transform_text};

/// User Story 1: lowercase Telex letter marks (FR-001, FR-001a, FR-004, FR-005, FR-010).
const LOWERCASE: &[(&str, &str)] = &[
    // US1 acceptance scenarios
    ("dd", "đ"),
    ("bowi", "bơi"),
    ("chaan", "chân"),
    ("teen", "tên"),
    ("cawn", "căn"),
    ("hooc", "hôc"),
    ("tuw", "tư"),
    // Each pair on its own
    ("aa", "â"),
    ("aw", "ă"),
    ("ee", "ê"),
    ("oo", "ô"),
    ("ow", "ơ"),
    ("uw", "ư"),
    // Each pair at the start, middle and end of a word
    ("aan", "ân"),
    ("baan", "bân"),
    ("baa", "bâ"),
    ("mawt", "măt"),
    ("maw", "mă"),
    ("meen", "mên"),
    ("mee", "mê"),
    ("oong", "ông"),
    ("coong", "công"),
    ("bown", "bơn"),
    ("bow", "bơ"),
    ("uwt", "ưt"),
    ("tuwt", "tưt"),
    ("ddi", "đi"),
    ("eddi", "eđi"),
    ("ddaau", "đâu"),
    ("ddoo", "đô"),
    ("nhaa", "nhâ"),
    ("heet", "hêt"),
    ("quawn", "quăn"),
    ("hoawc", "hoăc"),
    // `uo` + `w` → `ươ` (clarification Q1 = B)
    ("uow", "ươ"),
    ("dduowng", "đương"),
    ("nguowi", "ngươi"),
    // Edge cases: keys that do not form a pair stay as typed
    ("ae", "ae"),
    ("dw", "dw"),
    ("ew", "ew"),
    ("iw", "iw"),
    ("w", "w"),
    // Edge cases: an already-marked letter is not marked again
    ("aaa", "âa"),
    ("eee", "êe"),
    ("ooo", "ôo"),
    ("ddd", "đd"),
    ("aww", "ăw"),
    // Edge case: non-Vietnamese words are altered (restore is roadmap feature 004)
    ("book", "bôk"),
    // Tone keys are plain letters in this feature (FR-010)
    ("hocj", "hocj"),
    // Word boundaries (FR-005)
    ("ddi hocj", "đi hocj"),
    ("dd.dd", "đ.đ"),
    ("a a", "a a"),
];

/// User Story 2: uppercase and mixed case. The first key's case wins (FR-003);
/// in `uo` + `w`, each vowel keeps its own case.
const MIXED_CASE: &[(&str, &str)] = &[
    // US2 acceptance scenarios
    ("Dd", "Đ"),
    ("AA", "Â"),
    ("aA", "â"),
    ("CHAAN", "CHÂN"),
    // Every pair in upper, title and "lower + upper" case
    ("DD", "Đ"),
    ("dD", "đ"),
    ("Aa", "Â"),
    ("AW", "Ă"),
    ("Aw", "Ă"),
    ("aW", "ă"),
    ("EE", "Ê"),
    ("Ee", "Ê"),
    ("eE", "ê"),
    ("OO", "Ô"),
    ("Oo", "Ô"),
    ("oO", "ô"),
    ("OW", "Ơ"),
    ("Ow", "Ơ"),
    ("oW", "ơ"),
    ("UW", "Ư"),
    ("Uw", "Ư"),
    ("uW", "ư"),
    // `uo` + `w`
    ("UOW", "ƯƠ"),
    ("Uow", "Ươ"),
    ("uOW", "ưƠ"),
    ("DDUOWNG", "ĐƯƠNG"),
    ("NGUOWI", "NGƯƠI"),
    // Words and edge cases
    ("DDaau", "Đâu"),
    ("Bowi", "Bơi"),
    ("Ddi Hocj", "Đi Hocj"),
    ("BOOK", "BÔK"),
    ("AAA", "ÂA"),
    ("DDD", "ĐD"),
];

#[test]
fn mixed_case_telex_letter_marks() {
    for &(input, expected) in MIXED_CASE {
        assert_eq!(transform_text(input), expected, "input: {input:?}");
    }
}

#[test]
fn table_has_at_least_50_cases() {
    // SC-001: the published table covers at least 50 examples.
    assert!(LOWERCASE.len() + MIXED_CASE.len() >= 50);
}

#[test]
fn lowercase_telex_letter_marks() {
    for &(input, expected) in LOWERCASE {
        assert_eq!(transform_text(input), expected, "input: {input:?}");
    }
}

#[test]
fn preedit_is_correct_after_every_key() {
    // FR-002: the word shown after each keystroke is already transformed.
    let mut engine = Engine::new();
    let shown: Vec<String> = "dduowng"
        .chars()
        .map(|key| {
            engine.process_key(key);
            engine.preedit()
        })
        .collect();
    assert_eq!(shown, ["d", "đ", "đu", "đuo", "đươ", "đươn", "đương"]);
}
