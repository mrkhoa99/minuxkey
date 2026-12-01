//! Table-driven Telex tests: `keystrokes → expected text`.
//!
//! These tables are the executable version of spec.md (user stories + edge cases).
//! Files in `tests/` are *integration tests*: each is compiled as a separate crate that can
//! only use the public API of `minuxkey_core`, exactly like a real user of the library.

use minuxkey_core::{BACKSPACE, Engine, KeyOutcome, transform_text};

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
    // Edge cases: the same mark key again cancels the mark (feature 003)
    ("aaa", "aa"), // 003: was "âa" (interim behavior until cancel existed)
    ("eee", "ee"), // 003: was "êe"
    ("ooo", "oo"), // 003: was "ôo"
    ("ddd", "dd"), // 003: was "đd"
    ("aww", "aw"), // 003: was "ăw"
    // Edge case: non-Vietnamese words are altered (restore is roadmap feature 004)
    ("book", "bôk"),
    // 001 expected `hocj` (001 FR-010: tone keys were plain letters); feature 002 adds tones.
    ("hocj", "học"),
    // Word boundaries (FR-005)
    ("ddi hocj", "đi học"),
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
    ("Ddi Hocj", "Đi Học"), // 001 expected `Đi Hocj`; tones arrived in 002
    ("BOOK", "BÔK"),
    ("AAA", "AA"), // 003: was "ÂA"
    ("DDD", "DD"), // 003: was "ĐD"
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

// ---------------------------------------------------------------------------------------------
// Feature 002: Telex tone marks
// ---------------------------------------------------------------------------------------------

/// 002 User Story 1: lowercase tone keys `s f r x j` (FR-001, FR-007).
const TONE_KEYS: &[(&str, &str)] = &[
    // Each tone key on one vowel
    ("bas", "bá"),
    ("baf", "bà"),
    ("bar", "bả"),
    ("bax", "bã"),
    ("baj", "bạ"),
    // Each of the 12 vowels at least once
    ("aws", "ắ"),
    ("aaf", "ầ"),
    ("ef", "è"),
    ("eej", "ệ"),
    ("ees", "ế"),
    ("is", "í"),
    ("ir", "ỉ"),
    ("os", "ó"),
    ("ox", "õ"),
    ("oof", "ồ"),
    ("owj", "ợ"),
    ("us", "ú"),
    ("uj", "ụ"),
    ("uwx", "ữ"),
    ("yr", "ỷ"),
    // US1 acceptance scenarios
    ("vieetj", "việt"),
    ("tieengs", "tiếng"),
    ("dduowcj", "được"),
    ("maf", "mà"),
    ("nguowif", "người"),
    // No vowel yet: tone keys are plain letters
    ("s", "s"),
    ("fl", "fl"),
    ("str", "str"),
    ("nhs", "nhs"),
];

/// 002 User Story 2: the six placement rules, the moving tone, and split vowel groups.
/// Every entry was walked through data-model.md's rules by hand before being added.
const PLACEMENT: &[(&str, &str)] = &[
    // Rule 1: `qu` / `gi`
    ("quas", "quá"),
    ("quys", "quý"),
    ("quoocs", "quốc"),
    ("giaf", "già"),
    ("giuwax", "giữa"),
    ("giowf", "giờ"),
    ("gif", "gì"),
    ("ginf", "gìn"),
    // Rule 2: the marked vowel (in `ươ`, the `ơ`)
    ("tieengs", "tiếng"),
    ("nguowif", "người"),
    ("ruwowuj", "rượu"),
    ("hoawcj", "hoặc"),
    ("tuaafn", "tuần"),
    ("muoons", "muốn"),
    // Rule 3: a single vowel
    ("ddif", "đì"),
    ("tys", "tý"),
    ("bonf", "bòn"),
    // Rule 4: new-style `oa`, `oe`, `uy`
    ("hoaf", "hoà"),
    ("hoef", "hoè"),
    ("thuys", "thuý"),
    ("toanf", "toàn"),
    ("hoangf", "hoàng"),
    ("ngoaif", "ngoài"),
    ("xoays", "xoáy"),
    ("khuyur", "khuỷu"),
    ("huynhf", "huỳnh"),
    // Rule 5: final consonant → last vowel (synthetic: real words reach rule 2 or 4 first)
    ("cuinf", "cuìn"),
    ("aonf", "aòn"),
    ("euts", "eút"),
    ("cuits", "cuít"),
    // Rule 6: open syllable → first of two vowels
    ("muaf", "mùa"),
    ("cuar", "của"),
    ("kiaf", "kìa"),
    ("mais", "mái"),
    ("caos", "cáo"),
    ("keos", "kéo"),
    ("tuis", "túi"),
    ("mays", "máy"),
    // The tone moves as more keys are typed (FR-003)
    ("musa", "múa"),
    ("hosa", "hoá"),
    ("tiese", "tiế"),
    ("tieseng", "tiếng"),
    // Only the first vowel group counts (FR-008a)
    ("bansa", "bána"),
    ("bananas", "bánana"),
    // Not split: the `s` is absorbed, so `a e` are adjacent → rule 6
    ("case", "cáe"),
];

#[test]
fn tone_keys() {
    for &(input, expected) in TONE_KEYS {
        assert_eq!(transform_text(input), expected, "input: {input:?}");
    }
}

#[test]
fn tone_placement() {
    for &(input, expected) in PLACEMENT {
        assert_eq!(transform_text(input), expected, "input: {input:?}");
    }
}

/// 002 User Story 3: change a tone, remove it with `z`, and the same key again
/// (clarification Q1: a plain letter, tone kept). FR-004, FR-005, FR-006.
const CHANGE_REMOVE: &[(&str, &str)] = &[
    // A different tone key replaces the tone
    ("bafs", "bá"),
    ("basf", "bà"),
    ("asr", "ả"),
    ("tieengsf", "tiềng"),
    // `z` removes the tone
    ("basz", "ba"),
    ("tieengsz", "tiêng"),
    ("dduowcjz", "đươc"),
    // `z` without a tone is a plain letter
    ("baz", "baz"),
    ("z", "z"),
    // The same tone key again cancels the tone (feature 003; was "plain letter, tone kept")
    ("ass", "as"),        // 003: was "ás" (002 clarification Q1, superseded)
    ("baff", "baf"),      // 003: was "bàf"
    ("vieetjj", "viêtj"), // 003: was "việtj"
];

#[test]
fn change_and_remove_tone() {
    for &(input, expected) in CHANGE_REMOVE {
        assert_eq!(transform_text(input), expected, "input: {input:?}");
    }
}

/// 002 User Story 4: uppercase and mixed case. Tone keys work in any case and never change
/// the case of the word (FR-001, FR-010).
const TONE_CASE: &[(&str, &str)] = &[
    ("VIEETJ", "VIỆT"),
    ("Hoaf", "Hoà"),
    ("DDUOWCJ", "ĐƯỢC"),
    ("NGUOWIF", "NGƯỜI"),
    ("TIEENGS", "TIẾNG"),
    ("BAS", "BÁ"),
    ("baS", "bá"),
    ("BaF", "Bà"),
    ("QUAS", "QUÁ"),
    ("GIAF", "GIÀ"),
    ("HOAFZ", "HOA"),
    ("ASS", "AS"), // 003: was "ÁS"
    ("Vieetj Nam", "Việt Nam"),
];

#[test]
fn tone_case() {
    for &(input, expected) in TONE_CASE {
        assert_eq!(transform_text(input), expected, "input: {input:?}");
    }
}

// ---------------------------------------------------------------------------------------------
// Feature 003: Backspace & cancel
// ---------------------------------------------------------------------------------------------

/// 003 User Story 1: pressing a mark or tone key again cancels it and types the key (FR-001, FR-002).
const CANCEL: &[(&str, &str)] = &[
    // Every row of the spec's US1 table
    ("aaa", "aa"),
    ("eee", "ee"),
    ("ooo", "oo"),
    ("ddd", "dd"),
    ("aww", "aw"),
    ("oww", "ow"),
    ("uww", "uw"),
    ("uoww", "uow"),
    ("ass", "as"),
    ("aff", "af"),
    ("arr", "ar"),
    ("axx", "ax"),
    ("ajj", "aj"),
    // US1 acceptance: only the tone is cancelled, the mark stays
    ("tieengss", "tiêngs"),
    // Spec edge case: `ươ` typed in two steps is cancelled as a whole
    ("uwoww", "uow"),
    // Uppercase
    ("AAA", "AA"),
    ("DDD", "DD"),
    ("ASS", "AS"),
    ("Ass", "As"),
    // Not cancels
    ("aba", "aba"),   // not adjacent: no mark to cancel
    ("baz", "baz"),   // `z` without a tone is a plain letter
    ("bazz", "bazz"), // `z` is not a cancel key
    ("aaw", "âw"),    // a different mark: NotMark, unchanged from 001
];

#[test]
fn cancel_mark_or_tone() {
    for &(input, expected) in CANCEL {
        assert_eq!(transform_text(input), expected, "input: {input:?}");
    }
}

/// 003 User Story 2: after any cancel the word is literal (clarification Q1, FR-003, FR-004).
const LITERAL: &[(&str, &str)] = &[
    ("asss", "ass"),
    ("aaaa", "aaa"),
    ("dddd", "ddd"),
    ("ddddd", "dddd"),
    ("assf", "asf"), // no other tone after a cancel
    ("aasa", "áa"),  // the tone applied before the cancel stays
    ("tieengsss", "tiêngss"),
    ("uowwa", "uowa"),
    ("assaa", "asaa"), // keys `a s s` give `as`; then literal, so `aa` stays `aa`
    ("ASSS", "ASS"),
];

/// 003 SC-002: English words typed with cancels only (no `z`, no Backspace).
const ENGLISH: &[(&str, &str)] = &[
    ("classs", "class"),
    ("bosss", "boss"),
    ("passs", "pass"),
    ("offf", "off"),
    ("boook", "book"),
    ("asssess", "assess"),
    ("successs", "success"),
    ("adddress", "address"),
    ("cofffee", "coffee"),
];

#[test]
fn literal_after_cancel() {
    for &(input, expected) in LITERAL {
        assert_eq!(transform_text(input), expected, "input: {input:?}");
    }
}

#[test]
fn english_words_with_cancels() {
    for &(input, expected) in ENGLISH {
        assert_eq!(transform_text(input), expected, "input: {input:?}");
    }
}

/// 003 User Story 3: Backspace (`\u{8}`) edits the word in progress (FR-005 to FR-008).
/// Named `BACKSPACE_CASES` because `BACKSPACE` is the imported constant.
const BACKSPACE_CASES: &[(&str, &str)] = &[
    ("vieetj\u{8}", "việ"), // the last character shown is removed (Q2)
    ("hoaf\u{8}", "hò"),    // the tone moves to the remaining vowel
    ("tuaafn\u{8}", "tuầ"),
    ("bas\u{8}", "b"), // no vowel left: the tone is removed
    ("bas\u{8}a", "ba"),
    ("dd\u{8}", ""),            // the word becomes empty
    ("dduowc\u{8}\u{8}", "đư"), // marks on the remaining letters stay
    ("ass\u{8}", "a"),
    ("ass\u{8}s", "as"),      // still literal
    ("ass\u{8}\u{8}as", "á"), // emptied: starts fresh
    ("VIEETJ\u{8}", "VIỆ"),
    ("ab\u{8}\u{8}\u{8}", "\u{8}"), // Backspace on an empty word passes through
    ("ba \u{8}", "ba \u{8}"),       // after a committed word: passes through
];

#[test]
fn backspace_edits_the_word() {
    for &(input, expected) in BACKSPACE_CASES {
        assert_eq!(transform_text(input), expected, "input: {input:?}");
    }
}

#[test]
fn backspace_on_empty_word_passes_through() {
    let mut engine = Engine::new();
    assert_eq!(
        engine.process_key(BACKSPACE),
        KeyOutcome::WordEnded {
            word: String::new(),
            key: BACKSPACE
        }
    );
}
