//! Table-driven tests for the engine options of feature 016: `keystrokes → expected text`.
//!
//! These tables are the executable version of specs/016-engine-options/spec.md: one section per
//! user story (restore switch, strict placement, split-vowel tone target). Every row is a whole
//! word followed by a space, as the user would type it, so the restore step at the end of the
//! word (004) is part of what is tested.

use minuxkey_core::{
    BACKSPACE, Config, InputMethod, MarkPlacement, SplitToneTarget, ToneStyle, transform_text_with,
};

const VNI: Config = Config {
    method: InputMethod::Vni,
    ..Config::DEFAULT
};
const NO_RESTORE: Config = Config {
    restore: false,
    ..Config::DEFAULT
};

/// Types `keys` and a space with `config`; returns the text without the space.
fn typed(keys: &str, config: Config) -> String {
    let text = transform_text_with(&format!("{keys} "), config);
    // `strip_suffix` returns `None` if the text doesn't end with a space, which would be a bug.
    text.strip_suffix(' ')
        .map(str::to_string)
        .unwrap_or_else(|| panic!("{keys:?} with {config:?} gave {text:?}, no trailing space"))
}

/// Checks each `(keys, expected)` row with `config`.
fn check(rows: &[(&str, &str)], config: Config) {
    for &(keys, expected) in rows {
        assert_eq!(typed(keys, config), expected, "keys {keys:?}, {config:?}");
    }
}

// ---------------------------------------------------------------------------------------------
// User Story 1: the restore switch. The engine has had it since 004; these rows pin what the
// macOS checkbox exposes.
// ---------------------------------------------------------------------------------------------

/// (keys, restore on, restore off), Telex.
const RESTORE_TELEX: &[(&str, &str, &str)] = &[
    ("text", "text", "tẽt"),
    ("fix", "fix", "fĩ"),
    ("case", "case", "cáe"),
    ("tieengs", "tiếng", "tiếng"),
    ("dduowcj", "được", "được"),
];

/// (keys, restore on, restore off), VNI (spec US1 scenario 5).
const RESTORE_VNI: &[(&str, &str, &str)] = &[
    ("te4xt", "te4xt", "tẽxt"),
    ("fi4x", "fi4x", "fĩx"),
    ("mo1de", "mo1de", "móde"),
    ("tie6ng1", "tiếng", "tiếng"),
];

#[test]
fn us1_restore_on_and_off() {
    for &(keys, on, off) in RESTORE_TELEX {
        assert_eq!(typed(keys, Config::DEFAULT), on, "on, {keys:?}");
        assert_eq!(typed(keys, NO_RESTORE), off, "off, {keys:?}");
    }
    for &(keys, on, off) in RESTORE_VNI {
        assert_eq!(typed(keys, VNI), on, "VNI on, {keys:?}");
        let vni_off = Config {
            restore: false,
            ..VNI
        };
        assert_eq!(typed(keys, vni_off), off, "VNI off, {keys:?}");
    }
}

// ---------------------------------------------------------------------------------------------
// User Story 2: strict mark placement. A mark key only marks the letter right before it (001);
// otherwise it is a plain letter (Telex) or a digit (VNI). Tones are not affected.
// ---------------------------------------------------------------------------------------------

const STRICT: Config = Config {
    placement: MarkPlacement::Strict,
    ..Config::DEFAULT
};
const STRICT_VNI: Config = Config {
    placement: MarkPlacement::Strict,
    ..VNI
};

/// (keys, free (default), strict), Telex, restore on: the spec's US2 table.
const PLACEMENT_TELEX: &[(&str, &str, &str)] = &[
    ("dduongw", "đương", "dduongw"),
    ("did", "đi", "did"),
    ("xuaw", "xưa", "xuaw"),
    ("cuawr", "cửa", "cuawr"),
    ("muaw", "mưa", "muaw"),
    // A mark right after its letter works in both modes.
    ("dduowngf", "đường", "đường"),
    ("tieengs", "tiếng", "tiếng"),
    ("thuowr", "thuở", "thuở"),
    ("nguowif", "người", "người"),
    ("quoocs", "quốc", "quốc"),
    // Uppercase follows the same rules.
    ("DDUONGW", "ĐƯƠNG", "DDUONGW"),
    ("DDUOWNGF", "ĐƯỜNG", "ĐƯỜNG"),
];

/// (keys, free (default), strict), VNI, restore on.
const PLACEMENT_VNI: &[(&str, &str, &str)] = &[
    ("dung9", "đung", "dung9"),
    ("d9ung", "đung", "đung"),
    ("mua7", "mưa", "mua7"),
    ("mu7a", "mưa", "mưa"),
    ("tie6ng1", "tiếng", "tiếng"),
    ("tieng61", "tiếng", "tieng61"),
];

#[test]
fn us2_free_and_strict_placement() {
    for &(keys, free, strict) in PLACEMENT_TELEX {
        assert_eq!(typed(keys, Config::DEFAULT), free, "free, {keys:?}");
        assert_eq!(typed(keys, STRICT), strict, "strict, {keys:?}");
    }
    for &(keys, free, strict) in PLACEMENT_VNI {
        assert_eq!(typed(keys, VNI), free, "VNI free, {keys:?}");
        assert_eq!(typed(keys, STRICT_VNI), strict, "VNI strict, {keys:?}");
    }
}

#[test]
fn us2_strict_with_restore_off_keeps_the_plain_key() {
    let strict_off = Config {
        restore: false,
        ..STRICT
    };
    check(
        &[
            // `w` has nothing to mark right before it: a plain letter, and nothing restores it.
            ("dduongw", "đuongw"),
            ("muaw", "muă"),
            ("did", "did"),
        ],
        strict_off,
    );
}

#[test]
fn us2_strict_keeps_cancel_and_tones() {
    check(
        &[
            // Cancel by doubling (003).
            ("aaa", "aa"),
            ("caaan", "caan"),
            ("uww", "uw"),
            // Tones are placed as always (strict is about letter marks only).
            ("hoaf", "hoà"),
            ("toans", "toán"),
            ("tieengs", "tiếng"),
        ],
        STRICT,
    );
}

// ---------------------------------------------------------------------------------------------
// User Story 3: where the tone goes when a word's vowels are split by consonants. Only words that
// can't be Vietnamese have split vowels, so this shows only with restore off.
// ---------------------------------------------------------------------------------------------

const LAST: Config = Config {
    split_tone: SplitToneTarget::LastGroup,
    ..NO_RESTORE
};
const PLAIN: Config = Config {
    split_tone: SplitToneTarget::PlainLetter,
    ..NO_RESTORE
};

/// (keys, first group (default), last group, plain letter), Telex, restore off: the spec's US3
/// table plus more shapes.
const SPLIT_TELEX: &[(&str, &str, &str, &str)] = &[
    ("minus", "mínu", "minú", "minus"),
    ("hotels", "hótel", "hotél", "hotels"),
    // The tone typed before the split: it moves (last) or turns back into its letter (plain).
    ("bansi", "báni", "baní", "bansi"),
    // Two tone keys: the second replaces the first; as letters, both stay where they were typed.
    ("minusf", "mìnu", "minù", "minusf"),
    // `z` removes the tone; in a plain-letter word it is a letter like the other tone keys.
    ("minusz", "minu", "minu", "minusz"),
    // Uppercase.
    ("MINUS", "MÍNU", "MINÚ", "MINUS"),
    // Letter marks still work in all three (`dd` → `đ`).
    ("ddinus", "đínu", "đinú", "đinus"),
];

#[test]
fn us3_split_vowel_tone_target_telex() {
    for &(keys, first, last, plain) in SPLIT_TELEX {
        assert_eq!(typed(keys, NO_RESTORE), first, "first group, {keys:?}");
        assert_eq!(typed(keys, LAST), last, "last group, {keys:?}");
        assert_eq!(typed(keys, PLAIN), plain, "plain letter, {keys:?}");
    }
}

#[test]
fn us3_split_vowel_tone_target_vni() {
    let vni = |split_tone| Config {
        split_tone,
        restore: false,
        ..VNI
    };
    for (keys, first, last, plain) in [
        ("minu1", "mínu", "minú", "minu1"),
        ("hotel2", "hòtel", "hotèl", "hotel2"),
        // A tone digit that became a digit makes the rest of the word literal, as any digit with
        // nothing to change (008): the `6` stays a digit too (research R5).
        ("minu16", "mínu6", "minú6", "minu16"),
    ] {
        assert_eq!(
            typed(keys, vni(SplitToneTarget::FirstGroup)),
            first,
            "first, {keys:?}"
        );
        assert_eq!(
            typed(keys, vni(SplitToneTarget::LastGroup)),
            last,
            "last, {keys:?}"
        );
        assert_eq!(
            typed(keys, vni(SplitToneTarget::PlainLetter)),
            plain,
            "plain, {keys:?}"
        );
    }
}

#[test]
fn us3_one_vowel_group_is_unaffected() {
    for keys in [
        "tieengs", "hoaf", "dduowcj", "nguowif", "quoocs", "giuwax", "khuyur",
    ] {
        let expected = typed(keys, NO_RESTORE);
        assert_eq!(typed(keys, LAST), expected, "last group, {keys:?}");
        assert_eq!(typed(keys, PLAIN), expected, "plain letter, {keys:?}");
    }
}

#[test]
fn us3_last_group_follows_the_tone_style() {
    // `hetoas` (h-e-t-o-a + s): the last group is the open `oa`, new style `á`, old style `ó`.
    assert_eq!(typed("hetoas", LAST), "hetoá");
    let old = Config {
        tone_style: ToneStyle::Old,
        ..LAST
    };
    assert_eq!(typed("hetoas", old), "hetóa");
}

#[test]
fn us3_with_restore_on_the_target_changes_nothing() {
    for keys in ["minus", "hotels", "bansi", "minusf", "ddinus"] {
        let expected = typed(keys, Config::DEFAULT);
        for split_tone in [SplitToneTarget::LastGroup, SplitToneTarget::PlainLetter] {
            let config = Config {
                split_tone,
                ..Config::DEFAULT
            };
            assert_eq!(typed(keys, config), expected, "{split_tone:?}, {keys:?}");
        }
    }
}

#[test]
fn us3_plain_letter_then_backspace() {
    // Backspace removes the last character shown (003): `bansi` ⌫ → `bans`, the `s` stays a
    // letter (as after a cancel).
    let bs = BACKSPACE;
    check(&[(&format!("bansi{bs}"), "bans")], PLAIN);
    // Last group: `bansi` ⌫ → `bán`, the tone is back on the only group.
    check(&[(&format!("bansi{bs}"), "bán")], LAST);
}

#[test]
fn us3_a_literal_word_keeps_its_tone_where_it_is() {
    // VNI, restore on: `u1` → `ú`; the `6` has nothing to change, so the word is literal (008)
    // and is never restored; the `y` after it must not pull the tone to a new group.
    for split_tone in [
        SplitToneTarget::FirstGroup,
        SplitToneTarget::LastGroup,
        SplitToneTarget::PlainLetter,
    ] {
        let config = Config { split_tone, ..VNI };
        assert_eq!(typed("u16y", config), "ú6y", "{split_tone:?}");
    }
    // Telex, restore off: after a cancel (`aaa` → `aa`) the word is literal too. The tone stays
    // in the `aaa` group (not on the later `i`), where the first group puts it too (the row said
    // `báaani` until 2026-12-08: the group was cut where the word became literal).
    check(&[("basaaani", "baaáni")], LAST);
    check(&[("basaaani", "baaáni")], NO_RESTORE);
}

#[test]
fn us3_a_literal_word_keeps_its_whole_vowel_group() {
    // Found by `with_restore_on_the_split_tone_target_changes_nothing` on CI (2026-12-08): `ee`
    // → `ê`, `j` → `ệ`, the next `e` cancels the circumflex and makes the word literal after its
    // first letter. Its vowels `eeA` are one group, so every target must place the tone alike;
    // last group used to stop the group where the word became literal (`ẹeA`).
    for split_tone in [
        SplitToneTarget::FirstGroup,
        SplitToneTarget::LastGroup,
        SplitToneTarget::PlainLetter,
    ] {
        let config = Config {
            split_tone,
            ..Config::DEFAULT
        };
        assert_eq!(typed("eEJeA", config), "eẹA", "{split_tone:?}");
    }
}
