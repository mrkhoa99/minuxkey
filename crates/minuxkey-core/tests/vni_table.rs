//! Table-driven tests for VNI (feature 008): `keys → expected text`, restore on.
//!
//! See specs/008-vni-input-method/spec.md for every row's reason.

// Word lists shared with `telex_table.rs`.
mod common;

use minuxkey_core::{Config, InputMethod, ToneStyle, transform_text, transform_text_with};

/// VNI with restore on (the default for everything but the method).
const VNI: Config = Config {
    restore: true,
    method: InputMethod::Vni,
    tone_style: ToneStyle::New,
};

fn vni(keys: &str) -> String {
    transform_text_with(keys, VNI)
}

/// Runs every row and reports all mismatches at once.
fn check(table: &[(&str, &str)], transform: fn(&str) -> String) {
    let failures: Vec<String> = table
        .iter()
        .filter_map(|&(keys, expected)| {
            let got = transform(keys);
            (got != expected).then(|| format!("{keys:?}: got {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

// ---------------------------------------------------------------------------------------------
// US1: type Vietnamese with VNI digits
// ---------------------------------------------------------------------------------------------

const VNI_BASICS: &[(&str, &str)] = &[
    // The spec's US1 table.
    ("tieng61", "tiếng"),
    ("vie65t", "việt"),
    ("nguoi72", "người"),
    ("d9uong7", "đương"),
    ("duong7", "dương"),
    ("ca8n", "căn"),
    ("Mo65t", "Một"),
    ("MOT65", "MỘT"),
    ("a12", "à"),
    ("toi10", "toi"),
    // The constitution's example (principle II).
    ("tie6ng1", "tiếng"),
    // Each tone digit.
    ("ma1", "má"),
    ("ma2", "mà"),
    ("ma3", "mả"),
    ("ma4", "mã"),
    ("ma5", "mạ"),
    // Each mark digit right after its letter.
    ("a6", "â"),
    ("e6", "ê"),
    ("o6", "ô"),
    ("o7", "ơ"),
    ("u7", "ư"),
    ("a8", "ă"),
    ("d9", "đ"),
    ("D9", "Đ"),
    ("A6", "Â"),
    // Marks and a tone together.
    ("ho7n1", "hớn"),
    ("d9a6u", "đâu"),
    ("chu7a", "chưa"),
    ("Vie65t Nam", "Việt Nam"),
    // Telex keys are plain letters in VNI (FR-007).
    ("aa", "aa"),
    ("ow", "ow"),
    ("dd", "dd"),
    ("as", "as"),
    ("tieesng", "tieesng"),
];

#[test]
fn vni_digits_type_vietnamese() {
    check(VNI_BASICS, vni);
}

#[test]
fn telex_stays_the_default() {
    assert_eq!(transform_text("tieesng"), "tiếng");
    assert_eq!(transform_text_with("tieesng", Config::default()), "tiếng");
    // In Telex a digit ends the word, as before 008.
    assert_eq!(transform_text("tieng61"), "tieng61");
    assert_eq!(transform_text("vieetj2024"), "việt2024");
}

// ---------------------------------------------------------------------------------------------
// US2: marks typed after the rest of the word (free placement, as in 007)
// ---------------------------------------------------------------------------------------------

const VNI_FREE: &[(&str, &str)] = &[
    // The spec's US2 table.
    ("viet65", "việt"),
    ("xua7", "xưa"),
    ("cua73", "cửa"),
    ("duong79", "đương"),
    ("thuo73", "thuở"),
    ("huo7", "huơ"),
    ("huo7u", "hươu"),
    ("quan8", "quăn"),
    // Backspace re-applies the uơ/ươ rule (007).
    ("huo7u\u{8}", "huơ"),
    // The same digit again cancels a free mark (003) and leaves the digit.
    ("xua77", "xua7"),
    // No vowel can take the mark and stay Vietnamese: the digit is typed.
    ("toan6", "toan6"),
    // `6` reaches back even after a tone (research R4).
    ("vie5t6", "việt"),
    ("tien16", "tiến"),
    // More words with every mark typed at the end.
    ("nguoi72", "người"),
    ("duoc795", "được"),
    ("truong72", "trường"),
    ("nuoc71", "nước"),
    ("quoc61", "quốc"),
    ("giu74", "giữ"),
    ("dau69", "đâu"),
];

#[test]
fn vni_marks_typed_after_the_word() {
    check(VNI_FREE, vni);
}

/// VNI keys for a Vietnamese word (research R7): its base letters with the mark digit `6`–`9`
/// right after each marked letter (`at_end: false`), or all mark digits after the letters
/// (`at_end: true`, one `7` for `ươ`); the tone digit last in both.
///
/// NFD (canonical decomposition) splits each precomposed letter into its base letter and
/// combining marks, in a fixed order: `ế` → `e` U+0302 (circumflex) U+0301 (acute).
fn vni_keys(word: &str, at_end: bool) -> String {
    use unicode_normalization::UnicodeNormalization;

    let mut letters = String::new();
    let mut marks = String::new();
    let mut tone = None;
    for c in word.nfd() {
        let digit = match c {
            // `đ` has no decomposition: it is its own letter in Unicode.
            'đ' | 'Đ' => {
                letters.push(if c == 'đ' { 'd' } else { 'D' });
                Some('9')
            }
            '\u{302}' => Some('6'),
            '\u{31B}' => Some('7'),
            '\u{306}' => Some('8'),
            '\u{301}' | '\u{300}' | '\u{309}' | '\u{303}' | '\u{323}' => {
                tone = Some(match c {
                    '\u{301}' => '1',
                    '\u{300}' => '2',
                    '\u{309}' => '3',
                    '\u{303}' => '4',
                    _ => '5',
                });
                None
            }
            letter => {
                letters.push(letter);
                None
            }
        };
        if let Some(digit) = digit {
            if !at_end {
                letters.push(digit);
            } else if !marks.contains(digit) {
                marks.push(digit);
            }
        }
    }
    letters + &marks + tone.map(String::from).as_deref().unwrap_or("")
}

#[test]
fn vni_keys_helper_decomposes_words() {
    assert_eq!(vni_keys("tiếng", false), "tie6ng1");
    assert_eq!(vni_keys("tiếng", true), "tieng61");
    assert_eq!(vni_keys("Đương", false), "D9u7o7ng");
    assert_eq!(vni_keys("Đương", true), "Duong97");
}

/// SC-002: the 004 Vietnamese words, typed in VNI with marks after their letter and with every
/// digit at the end of the word, all come out right (restore on).
#[test]
fn vietnamese_words_in_vni_both_ways() {
    let mut failures = Vec::new();
    for &(_, word) in common::VIETNAMESE_WORDS {
        for at_end in [false, true] {
            let keys = vni_keys(word, at_end);
            let got = vni(&keys);
            if got != word {
                failures.push(format!("{keys:?}: got {got:?}, expected {word:?}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures: {failures:#?}",
        failures.len()
    );
}

// ---------------------------------------------------------------------------------------------
// US3: numbers and non-Vietnamese words stay intact
// ---------------------------------------------------------------------------------------------

/// SC-003: typed exactly as they come out, with restore on.
const VNI_LITERAL: &[&str] = &[
    "2024", "1999", "150000", "404", "007", "12345", "24h", "4g", "5g", "mp3", "mp4", "h2o",
    "h2o2", "h264", "covid19", "abc1", "ba0", "x9", "x86", "v2", "b2b", "pm2", "k8s", "r2d2",
    "c3po", "md5", "utf8", "sha256", "ipv6", "usb3", "iphone15", "win10", "es6", "web3", "html5",
    "css3", "gpt4", "ps5", "f1",
];

#[test]
fn numbers_and_codes_stay_as_typed() {
    assert!(VNI_LITERAL.len() >= 30);
    let failures: Vec<String> = VNI_LITERAL
        .iter()
        .filter_map(|&keys| {
            let got = vni(keys);
            (got != keys).then(|| format!("{keys:?}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

const VNI_CANCEL: &[(&str, &str)] = &[
    ("a11", "a1"),
    ("a66", "a6"),
    ("d99", "d9"),
    ("o77", "o7"),
    ("a88", "a8"),
    // After a cancel the word is literal: later digits are digits.
    ("a111", "a11"),
    ("ma22", "ma2"),
    ("ma221", "ma21"),
];

#[test]
fn the_same_digit_again_cancels() {
    check(VNI_CANCEL, vni);
}

const VNI_NO_RESTORE: &[(&str, &str)] = &[
    // The VNI rules alone (US3 scenario 3).
    ("abc1", "ábc"),
    ("tieng61", "tiếng"),
    // A digit typed as itself makes the rest of the word literal (FR-005, research R3).
    ("h2o2", "h2o2"),
    ("ba01", "ba01"),
    ("x9a1", "x9a1"),
];

#[test]
fn vni_without_restore() {
    check(VNI_NO_RESTORE, |keys| {
        transform_text_with(
            keys,
            Config {
                restore: false,
                ..VNI
            },
        )
    });
}

const VNI_BACKSPACE: &[(&str, &str)] = &[
    ("tieng61\u{8}", "tiến"),
    ("d9\u{8}", ""),
    ("a1\u{8}", ""),
    // After Backspace the engine rebuilds the word's keys in VNI (`vie65`), so a restored word
    // shows VNI keys, not Telex `vieejx` (research R5).
    ("vie65t\u{8}x", "vie65x"),
    // Backspace over a literal digit.
    ("h2\u{8}a1", "há"),
];

#[test]
fn backspace_in_vni() {
    check(VNI_BACKSPACE, vni);
}

#[test]
fn preedit_after_each_key_with_a_literal_digit() {
    let mut engine = minuxkey_core::Engine::with_config(VNI);
    let shown: Vec<String> = "h2o2"
        .chars()
        .map(|key| {
            engine.process_key(key);
            engine.preedit()
        })
        .collect();
    assert_eq!(shown, ["h", "h2", "h2o", "h2o2"]);
}
