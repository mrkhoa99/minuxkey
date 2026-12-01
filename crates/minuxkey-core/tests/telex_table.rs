//! Table-driven Telex tests: `keystrokes → expected text`.
//!
//! These tables are the executable version of spec.md (user stories + edge cases).
//! Files in `tests/` are *integration tests*: each is compiled as a separate crate that can
//! only use the public API of `minuxkey_core`, exactly like a real user of the library.
//!
//! Feature 004: the 001–003 tables check the Telex rules alone, so they run with restore off
//! (`telex_only`, `TELEX_ONLY`) and keep their expectations. Restore is tested in the 004 tables.

use minuxkey_core::{BACKSPACE, Config, Engine, KeyOutcome, transform_text, transform_text_with};

/// Engine settings for the 001–003 tables: Telex rules only, no restore (feature 004).
const TELEX_ONLY: Config = Config { restore: false };

/// Transforms `keys` with restore off, as features 001–003 did.
fn telex_only(keys: &str) -> String {
    transform_text_with(keys, TELEX_ONLY)
}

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
    ("uow", "uơ"), // 007: was "ươ"; nothing follows the `o`, so only it takes the horn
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
    ("UOW", "UƠ"), // 007: was "ƯƠ"
    ("Uow", "Uơ"), // 007: was "Ươ"
    ("uOW", "uƠ"), // 007: was "ưƠ"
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
        assert_eq!(telex_only(input), expected, "input: {input:?}");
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
        assert_eq!(telex_only(input), expected, "input: {input:?}");
    }
}

#[test]
fn preedit_is_correct_after_every_key() {
    // FR-002: the word shown after each keystroke is already transformed.
    let mut engine = Engine::with_config(TELEX_ONLY);
    let shown: Vec<String> = "dduowng"
        .chars()
        .map(|key| {
            engine.process_key(key);
            engine.preedit()
        })
        .collect();
    // 007: was "đươ" after the `w`; with nothing after the `o` yet it shows `đuơ` (FR-003).
    assert_eq!(shown, ["d", "đ", "đu", "đuo", "đuơ", "đươn", "đương"]);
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
    // 007: was "bánana". The second `a` now reaches back (`bân`), the third toggles it off and
    // the word turns literal. Restore off only; with restore on, `banana` is still restored.
    ("bananas", "bannas"),
    // Not split: the `s` is absorbed, so `a e` are adjacent → rule 6
    ("case", "cáe"),
];

#[test]
fn tone_keys() {
    for &(input, expected) in TONE_KEYS {
        assert_eq!(telex_only(input), expected, "input: {input:?}");
    }
}

#[test]
fn tone_placement() {
    for &(input, expected) in PLACEMENT {
        assert_eq!(telex_only(input), expected, "input: {input:?}");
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
        assert_eq!(telex_only(input), expected, "input: {input:?}");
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
        assert_eq!(telex_only(input), expected, "input: {input:?}");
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
        assert_eq!(telex_only(input), expected, "input: {input:?}");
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
        assert_eq!(telex_only(input), expected, "input: {input:?}");
    }
}

#[test]
fn english_words_with_cancels() {
    for &(input, expected) in ENGLISH {
        assert_eq!(telex_only(input), expected, "input: {input:?}");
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
    ("dd\u{8}", ""), // the word becomes empty
    // 007: was "đư". The first ⌫ leaves `đươ` → `đuơ` (nothing after the `o`), the second
    // removes the `ơ`: the `u` only has a horn while something follows the `o` (FR-003).
    ("dduowc\u{8}\u{8}", "đu"),
    ("dduw\u{8}", "đ"), // a horn typed on `u` itself stays until the `u` goes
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
        assert_eq!(telex_only(input), expected, "input: {input:?}");
    }
}

#[test]
fn backspace_on_empty_word_passes_through() {
    let mut engine = Engine::with_config(TELEX_ONLY);
    assert_eq!(
        engine.process_key(BACKSPACE),
        KeyOutcome::WordEnded {
            word: String::new(),
            key: BACKSPACE
        }
    );
}

// ---------------------------------------------------------------------------------------------
// Feature 004: Restore English words (restore on: the default `transform_text`)
// ---------------------------------------------------------------------------------------------

/// 004 SC-001: English words typed naturally come out exactly as typed.
const ENGLISH_NATURAL: &[&str] = &[
    "text", "next", "fix", "file", "case", "class", "good", "book", "keep", "address", "success",
    "about", "before", "string", "express",
];

#[test]
fn english_words_typed_naturally_are_restored() {
    for &word in ENGLISH_NATURAL {
        assert_eq!(transform_text(word), word, "input: {word:?}");
    }
}

/// 004 user stories and edge cases (SC-002). Walk-throughs: specs/004-…/data-model.md.
const RESTORE: &[(&str, &str)] = &[
    // Restored as soon as the word can't be Vietnamese (FR-002)
    ("class", "class"),     // at `cla`
    ("fix", "fix"),         // at `fi`
    ("address", "address"), // at `ađ`
    ("express", "express"), // at `ẽpr`
    ("case", "case"),       // at `cáe`
    ("good", "good"),       // at `gôd`
    ("book", "book"),
    ("window", "window"),
    ("bansa", "bansa"), // vowels split by consonants (002 FR-008a) are not a syllable
    ("bananas", "bananas"),
    // Restored when the word ends (FR-003): only incomplete while typing
    ("text", "text"), // `tẽt` could still become `tét`
    ("next", "next"),
    ("keep", "keep"), // stop final `p` needs sắc or nặng
    ("heet", "heet"),
    ("text ", "text "),
    ("text class", "text class"),
    // Case is kept as typed
    ("Text", "Text"),
    ("TEXT", "TEXT"),
    ("FiX", "FiX"),
    ("CLASS", "CLASS"),
    // A cancel keeps what you see (clarification Q1 = B, FR-010)
    ("hass", "has"),
    ("iss", "is"),
    ("Hass", "Has"),
    ("boss", "bos"),
    ("bosss", "boss"),
    ("cofffee", "coffee"),
    ("offf", "off"),
    // Already restored: a repeated key is a letter, not a cancel
    ("classs", "classs"),
    ("adddress", "adddress"),
    ("successs", "successs"),
    // Valid Vietnamese spelling stays Vietnamese (known limit)
    ("mix", "mĩ"),
    ("has", "há"),
    ("tree", "trê"),
    ("see", "sê"),
    ("the", "the"),
    // Never restored: no vowel, or a single vowel letter (FR-005)
    ("ddc", "đc"),
    ("str", "str"),
    ("nh", "nh"),
    ("aa", "â"),
    ("aw", "ă"),
    // Vietnamese words, any accepted key order (FR-006)
    ("tieseng", "tiếng"),
    ("dduowcj", "được"),
    // Backspace (FR-007)
    ("tieex\u{8}t", "tixt"), // `tĩ` is remembered as `tix`; `tĩt` is invalid
    ("fix\u{8}", "fi"),      // still literal after Backspace
    ("fix\u{8}s", "fis"),
    ("text\u{8}", "tẽ"),      // never restored: `tẽ` is valid
    ("thuowr", "thuở"),       // 007: was "thưở" (the 004 stopgap); only the `o` takes the horn
    ("huow", "huơ"),          // 007: was "hươ"
    ("VIEETJ\u{8}", "VIEEJ"), // `VIỆ` is incomplete; the rebuilt tone key follows the word's case
];

#[test]
fn restore_table_has_at_least_40_cases() {
    assert!(RESTORE.len() >= 40);
}

#[test]
fn restore_english_words() {
    for &(input, expected) in RESTORE {
        assert_eq!(transform_text(input), expected, "input: {input:?}");
    }
}

#[test]
fn preedit_shows_the_restore_as_soon_as_the_word_is_hopeless() {
    let mut engine = Engine::new();
    let shown: Vec<String> = "fix"
        .chars()
        .map(|key| {
            engine.process_key(key);
            engine.preedit()
        })
        .collect();
    // `fi` can't start a Vietnamese syllable, so `x` arrives in a literal word.
    assert_eq!(shown, ["f", "fi", "fix"]);
}

/// 004 SC-003: common Vietnamese words in Telex are never restored (FR-006). Covers every initial
/// family, the nuclei of data-model.md, every final, all tones, uppercase and tone-early orders.
const VIETNAMESE_WORDS: &[(&str, &str)] = &[
    ("tooi", "tôi"),
    ("banj", "bạn"),
    ("laf", "là"),
    ("cos", "có"),
    ("khoong", "không"),
    ("nguowif", "người"),
    ("vieetj", "việt"),
    ("nam", "nam"),
    ("tieengs", "tiếng"),
    ("nois", "nói"),
    ("ddi", "đi"),
    ("hocj", "học"),
    ("nhaf", "nhà"),
    ("truwowngf", "trường"),
    ("lafm", "làm"),
    ("vieecj", "việc"),
    ("ngayf", "ngày"),
    ("thangs", "tháng"),
    ("nawm", "năm"),
    ("giowf", "giờ"),
    ("phuts", "phút"),
    ("ddaau", "đâu"),
    ("ddaay", "đây"),
    ("ddos", "đó"),
    ("nafy", "này"),
    ("kia", "kia"),
    ("nhieeuf", "nhiều"),
    ("ist", "ít"),
    ("lowns", "lớn"),
    ("nhor", "nhỏ"),
    ("ddepj", "đẹp"),
    ("xaaus", "xấu"),
    ("toots", "tốt"),
    ("mowis", "mới"),
    ("cux", "cũ"),
    ("nhanh", "nhanh"),
    ("chaamj", "chậm"),
    ("cao", "cao"),
    ("thaaps", "thấp"),
    ("dafi", "dài"),
    ("ngawns", "ngắn"),
    ("mauf", "màu"),
    ("ddor", "đỏ"),
    ("xanh", "xanh"),
    ("vafng", "vàng"),
    ("trawngs", "trắng"),
    ("dden", "đen"),
    ("nuwowcs", "nước"),
    ("luwar", "lửa"),
    ("ddaats", "đất"),
    ("trowif", "trời"),
    ("gios", "gió"),
    ("muwa", "mưa"),
    ("nawngs", "nắng"),
    ("hoa", "hoa"),
    ("caay", "cây"),
    ("las", "lá"),
    ("quar", "quả"),
    ("reex", "rễ"),
    ("con", "con"),
    ("mej", "mẹ"),
    ("boos", "bố"),
    ("cha", "cha"),
    ("anh", "anh"),
    ("chij", "chị"),
    ("em", "em"),
    ("oong", "ông"),
    ("baf", "bà"),
    ("chaus", "cháu"),
    ("ddinhf", "đình"),
    ("yeeu", "yêu"),
    ("thuwowng", "thương"),
    ("nhows", "nhớ"),
    ("queen", "quên"),
    ("bieets", "biết"),
    ("hieeur", "hiểu"),
    ("nghix", "nghĩ"),
    ("nghe", "nghe"),
    ("nhinf", "nhìn"),
    ("thaays", "thấy"),
    ("ddocj", "đọc"),
    ("vieets", "viết"),
    ("chuwx", "chữ"),
    ("soos", "số"),
    ("ddeems", "đếm"),
    ("mootj", "một"),
    ("hai", "hai"),
    ("ba", "ba"),
    ("boons", "bốn"),
    ("saus", "sáu"),
    ("bayr", "bảy"),
    ("tams", "tám"),
    ("chins", "chín"),
    ("muwowif", "mười"),
    ("trawm", "trăm"),
    ("nghinf", "nghìn"),
    ("trieeuj", "triệu"),
    ("tieenf", "tiền"),
    ("mua", "mua"),
    ("bans", "bán"),
    ("chowj", "chợ"),
    ("cuwar", "cửa"),
    ("hangf", "hàng"),
    ("quans", "quán"),
    ("awn", "ăn"),
    ("uoongs", "uống"),
    ("ngur", "ngủ"),
    ("daayj", "dậy"),
    ("chayj", "chạy"),
    ("nhayr", "nhảy"),
    ("bowi", "bơi"),
    ("leo", "leo"),
    ("xe", "xe"),
    ("ddapj", "đạp"),
    ("mays", "máy"),
    ("bay", "bay"),
    ("tafu", "tàu"),
    ("thuyeenf", "thuyền"),
    ("dduwowngf", "đường"),
    ("phoos", "phố"),
    ("langf", "làng"),
    ("thanhf", "thành"),
    ("tinhr", "tỉnh"),
    ("huyeenj", "huyện"),
    ("xax", "xã"),
    ("quoocs", "quốc"),
    ("gia", "gia"),
    ("dduwcs", "đức"),
    ("phaps", "pháp"),
    ("myx", "mỹ"),
    ("nhaatj", "nhật"),
    ("hanf", "hàn"),
    ("trung", "trung"),
    ("khoa", "khoa"),
    ("sinh", "sinh"),
    ("giaos", "giáo"),
    ("vieen", "viên"),
    ("thaafy", "thầy"),
    ("coo", "cô"),
    ("baif", "bài"),
    ("taapj", "tập"),
    ("sachs", "sách"),
    ("vowr", "vở"),
    ("buts", "bút"),
    ("bangr", "bảng"),
    ("phongf", "phòng"),
    ("bafn", "bàn"),
    ("ghees", "ghế"),
    ("giuwowngf", "giường"),
    ("tur", "tủ"),
    ("ddenf", "đèn"),
    ("quatj", "quạt"),
    ("nooif", "nồi"),
    ("chaor", "chảo"),
    ("bats", "bát"),
    ("dduax", "đũa"),
    ("thiaf", "thìa"),
    ("coocs", "cốc"),
    ("cowm", "cơm"),
    ("phowr", "phở"),
    ("buns", "bún"),
    ("banhs", "bánh"),
    ("mif", "mì"),
    ("thitj", "thịt"),
    ("cas", "cá"),
    ("toom", "tôm"),
    ("gaf", "gà"),
    ("vitj", "vịt"),
    ("heo", "heo"),
    ("bof", "bò"),
    ("chos", "chó"),
    ("meof", "mèo"),
    ("chim", "chim"),
    ("nguwaj", "ngựa"),
    ("khir", "khỉ"),
    ("hoor", "hổ"),
    ("voi", "voi"),
    ("rawns", "rắn"),
    ("eechs", "ếch"),
    ("oocs", "ốc"),
    ("cua", "cua"),
    ("sowj", "sợ"),
    ("vui", "vui"),
    ("buoonf", "buồn"),
    ("giaanj", "giận"),
    ("yeen", "yên"),
    ("lawngj", "lặng"),
    ("khoer", "khoẻ"),
    ("ooms", "ốm"),
    ("ddau", "đau"),
    ("thuoocs", "thuốc"),
    ("beenhj", "bệnh"),
    ("vieenj", "viện"),
    ("bacs", "bác"),
    ("six", "sĩ"),
    ("luaatj", "luật"),
    ("suw", "sư"),
    ("kyx", "kỹ"),
    ("thuaatj", "thuật"),
    ("tinhs", "tính"),
    ("ddieenj", "điện"),
    ("thoaij", "thoại"),
    ("mangj", "mạng"),
    ("guwir", "gửi"),
    ("thuw", "thư"),
    ("tin", "tin"),
    ("nhawns", "nhắn"),
    ("goij", "gọi"),
    ("hoir", "hỏi"),
    ("trar", "trả"),
    ("lowif", "lời"),
    ("ddungs", "đúng"),
    ("sai", "sai"),
    ("vaang", "vâng"),
    ("daj", "dạ"),
    ("cuar", "của"),
    ("vowis", "với"),
    ("vaf", "và"),
    ("nhuwng", "nhưng"),
    ("neeus", "nếu"),
    ("thif", "thì"),
    ("vif", "vì"),
    ("ddeer", "để"),
    ("cungx", "cũng"),
    ("ddax", "đã"),
    ("ddang", "đang"),
    ("sex", "sẽ"),
    ("chuwa", "chưa"),
    ("roofi", "rồi"),
    ("laij", "lại"),
    ("nuwax", "nữa"),
    ("raats", "rất"),
    ("quas", "quá"),
    ("hown", "hơn"),
    ("nhaats", "nhất"),
    ("khi", "khi"),
    ("naof", "nào"),
    ("sao", "sao"),
    ("gif", "gì"),
    ("ai", "ai"),
    ("hoawcj", "hoặc"),
    ("tuaafn", "tuần"),
    ("thuees", "thuế"),
    ("thuys", "thuý"),
    ("khuya", "khuya"),
    ("chuyeenj", "chuyện"),
    ("khuyur", "khuỷu"),
    ("tuwowi", "tươi"),
    ("ruwowuj", "rượu"),
    ("tuooir", "tuổi"),
    ("khuaays", "khuấy"),
    ("ngoaif", "ngoài"),
    ("xoays", "xoáy"),
    ("ngoeo", "ngoeo"),
    ("huwu", "hưu"),
    ("chiuj", "chịu"),
    ("chowi", "chơi"),
    ("sau", "sau"),
    ("pin", "pin"),
    ("gin", "gin"),
    ("Quynhf", "Quỳnh"),
    ("quyts", "quýt"),
    ("quyjt", "quỵt"),
    ("quow", "quơ"),
    ("quowr", "quở"),
    ("quowf", "quờ"),
    ("VIEETJ", "VIỆT"),
    ("Nguowif", "Người"),
    ("DDUOWCJ", "ĐƯỢC"),
    ("Haf", "Hà"),
    ("Nooij", "Nội"),
    ("Saif", "Sài"),
    ("Gonf", "Gòn"),
    ("tieseng", "tiếng"),
    ("musa", "múa"),
    ("hosa", "hoá"),
];

#[test]
fn vietnamese_words_table_has_at_least_200_words() {
    assert!(VIETNAMESE_WORDS.len() >= 200);
}

#[test]
fn vietnamese_words_are_never_restored() {
    // Collect every mismatch, so one run shows them all.
    let failures: Vec<String> = VIETNAMESE_WORDS
        .iter()
        .filter_map(|&(input, expected)| {
            let got = transform_text(input);
            (got != expected).then(|| format!("{input:?}: got {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

/// 004 FR-006: rows of the 001–003 tables whose Telex output is a valid Vietnamese syllable give
/// the same output with restore on.
const VALID_EARLIER_ROWS: &[&str] = &[
    "dd", "bowi", "chaan", "teen", "cawn", "tuw", "ddi", "ddaau", "dduowng", "nguowi", "quawn",
    "tieengs", "vieetj", "dduowcj", "nguowif", "quas", "quys", "quoocs", "giaf", "giuwax", "giowf",
    "gif", "ginf", "ruwowuj", "hoawcj", "tuaafn", "muoons", "tys", "hoaf", "hoef", "thuys",
    "toanf", "hoangf", "ngoaif", "xoays", "khuyur", "huynhf", "muaf", "cuar", "kiaf", "mais",
    "caos", "keos", "tuis", "mays", "musa", "hosa", "tieseng", "VIEETJ", "Hoaf", "DDUOWCJ",
    "NGUOWIF", "TIEENGS", "QUAS", "GIAF",
];

#[test]
fn valid_rows_of_earlier_tables_are_unchanged_with_restore_on() {
    for &input in VALID_EARLIER_ROWS {
        assert_eq!(transform_text(input), telex_only(input), "input: {input:?}");
    }
}

// ---------------------------------------------------------------------------------------------
// Feature 007: Free mark placement (restore on: the default `transform_text`)
// ---------------------------------------------------------------------------------------------

/// 007 user stories and edge cases (SC-002). Walk-throughs: specs/007-…/data-model.md.
const FREE_PLACEMENT: &[(&str, &str)] = &[
    // US1: `w` after the rest of the word
    ("xuaw", "xưa"),
    ("muaw", "mưa"),
    ("cuawr", "cửa"),
    ("dduongw", "đương"),
    ("boiw", "bơi"),
    ("nguoiwf", "người"),
    ("hoacwj", "hoặc"), // `w` behind a consonant: breve on the `a` of `oa`
    ("uiwr", "ửi"),     // `ui` + `w` → `ưi` (gửi)
    ("quaw", "quaw"),   // after `q`, the `u` belongs to `qu` (never `qưa`); `quă` alone is restored
    ("quanw", "quăn"),
    ("xuaw ", "xưa "),
    ("XUAW", "XƯA"),
    ("xuaww", "xuaw"), // the same key again cancels, wherever the mark went (003)
    ("bw", "bw"),      // nothing to mark: a plain letter
    // US2: `uơ` when nothing follows the `o`, `ươ` when something does
    ("thuowr", "thuở"),
    ("huow", "huơ"),
    ("quowr", "quở"),
    ("dduowng", "đương"),
    ("dduowcj", "được"),
    ("ruwowuj", "rượu"),
    ("huowu", "hươu"),     // a vowel after the `o`: both horns
    ("huowu\u{8}", "huơ"), // Backspace removes it: back to `uơ`
    ("THUOWR", "THUỞ"),
    // US3: `d` and the circumflex placed later
    ("did", "đi"),
    ("dongd", "đong"),
    ("tiene", "tiên"),
    ("tienes", "tiến"),
    ("toon", "tôn"),       // adjacent still works
    ("dduongd", "duongd"), // `d` again on `đ`: cancel (003), the word becomes literal
    ("didd", "did"),       // cancel a free `đ`
    ("Did", "Đi"),
    ("add", "add"), // `d` only marks the first letter: not Vietnamese, restored
    ("odd", "odd"),
    ("baana", "bana"), // `baan` shows `bân`; the next `a` finds the `â` and toggles it off (003)
    ("banana", "banana"), // English still restored
    ("ddeen", "đên"),
    ("ddenf", "đèn"),
    ("vieetj", "việt"),
    ("vietej", "việt"), // circumflex after the `t`
    ("canaf", "cần"),
    ("toio", "tôi"),
    ("ddongof", "đồng"),
    ("hoangf", "hoàng"), // no mark key: unchanged
    // After a tone key, a repeated vowel only marks the letter before it (maintainer's choice)
    ("express", "express"),
    ("sense", "sense"),
    ("bansa", "bansa"),
    ("tiesne", "tiesne"), // tone first, then `e` after a consonant: not placed, restored
];

#[test]
fn free_placement_table_has_at_least_40_cases() {
    assert!(FREE_PLACEMENT.len() >= 40, "{}", FREE_PLACEMENT.len());
}

#[test]
fn free_mark_placement() {
    let failures: Vec<String> = FREE_PLACEMENT
        .iter()
        .filter_map(|&(input, expected)| {
            let got = transform_text(input);
            (got != expected).then(|| format!("{input:?}: got {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn uo_horn_follows_what_comes_after_the_o_while_typing() {
    // 007 US2 scenario 3: the shape updates as letters arrive.
    let mut engine = Engine::new();
    let shown: Vec<String> = "dduowng"
        .chars()
        .map(|key| {
            engine.process_key(key);
            engine.preedit()
        })
        .collect();
    assert_eq!(shown, ["d", "đ", "đu", "đuo", "đuơ", "đươn", "đương"]);
}

/// 007 SC-003: common words typed with their marks after the letters (tone key last).
const MARKS_AT_END: &[(&str, &str)] = &[
    ("nguoiwf", "người"),
    ("dduocwj", "được"),
    ("tienges", "tiếng"),
    ("vietej", "việt"),
    ("dongd", "đong"),
    ("truongwf", "trường"),
    ("nuocws", "nước"),
    ("duongwd", "đương"),
    ("xuaw", "xưa"),
    ("muaw", "mưa"),
    ("cuawr", "cửa"),
    ("thuongw", "thương"),
    ("huongw", "hương"),
    ("tuoior", "tuổi"),
    ("muonos", "muốn"),
    ("chuyenej", "chuyện"),
    ("thuyenef", "thuyền"),
    ("dayaj", "dậy"),
    ("caya", "cây"),
    ("nhataj", "nhật"),
    ("batas", "bất"),
    ("congo", "công"),
    ("ddongof", "đồng"),
    ("dongofd", "đồng"),
    ("khongo", "không"),
    ("nguoiw", "ngươi"),
    ("tuongwr", "tưởng"),
    ("duocwj", "dược"),
    ("ruouwj", "rượu"),
    ("huouw", "hươu"),
    ("cuocoj", "cuộc"),
    ("thuongwr", "thưởng"),
    ("hoacwj", "hoặc"),
    ("quanw", "quăn"),
    ("xuana", "xuân"),
    ("tuanaf", "tuần"),
    ("ddemef", "đềm"),
    ("nguyenex", "nguyễn"),
    ("chuaw", "chưa"),
    ("luawj", "lựa"),
    ("suawx", "sữa"),
    ("buocws", "bước"),
    ("cuoiwf", "cười"),
    ("toio", "tôi"),
    ("boiw", "bơi"),
    ("Nguoiwf Vietej", "Người Việt"),
];

#[test]
fn marks_at_end_table_has_at_least_40_words() {
    assert!(MARKS_AT_END.len() >= 40);
}

#[test]
fn words_typed_with_marks_at_the_end() {
    let failures: Vec<String> = MARKS_AT_END
        .iter()
        .filter_map(|&(input, expected)| {
            let got = transform_text(input);
            (got != expected).then(|| format!("{input:?}: got {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
