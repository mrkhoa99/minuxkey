//! Table-driven tests for VNI (feature 008): `keys → expected text`, restore on.
//!
//! See specs/008-vni-input-method/spec.md for every row's reason.

// Word lists shared with `telex_table.rs`.
mod common;

use minuxkey_core::{Config, InputMethod, transform_text, transform_text_with};

/// VNI with restore on (the default for everything but the method).
const VNI: Config = Config {
    restore: true,
    method: InputMethod::Vni,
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
