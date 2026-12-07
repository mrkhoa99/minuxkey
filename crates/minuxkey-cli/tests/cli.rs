//! End-to-end tests: run the real `minuxkey-cli` binary with piped input
//! (specs/001-telex-letter-marks/contracts/cli.md).

// clippy.toml's `allow-expect-in-tests` covers `#[test]` functions, but not helpers like
// `run` below. In test code, failing to start the binary should abort the test, so `expect`
// is the right tool here. A `reason` documents why the lint is allowed.
#![allow(
    clippy::expect_used,
    reason = "test helper: setup failures should abort the test"
)]

use std::ffi::OsStr;
use std::io::Write;
use std::process::{Command, Output, Stdio};

/// Runs the binary, writes `input` to its stdin, closes stdin (end of input), and waits.
fn run(input: &[u8]) -> Output {
    run_with(&[], input)
}

/// Like [`run`], with command-line arguments (feature 004: `--no-restore`, `--help`).
fn run_with(args: &[&str], input: &[u8]) -> Output {
    run_with_os(&args.iter().map(OsStr::new).collect::<Vec<_>>(), input)
}

/// Like [`run_with`], for arguments that may not be valid UTF-8.
fn run_with_os(args: &[&OsStr], input: &[u8]) -> Output {
    // Cargo sets `CARGO_BIN_EXE_<name>` for integration tests: the path of the built binary.
    let mut child = Command::new(env!("CARGO_BIN_EXE_minuxkey-cli"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to start minuxkey-cli");

    // `take()` moves the stdin handle out of `child`; when it is dropped at the end of this
    // statement the pipe closes, which the program sees as end of input.
    child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(input)
        .expect("failed to write stdin");

    child
        .wait_with_output()
        .expect("failed to wait for minuxkey-cli")
}

#[test]
fn transforms_each_line_as_in_the_contract() {
    let output = run(b"ddaau\nCHAAN\nddi hocj\nnguowif\n");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        // 001 expected `đi hocj` and `ngươif`; feature 002 adds tones.
        "đâu\nCHÂN\nđi học\nngười\n"
    );
    assert!(output.status.success(), "exit status: {}", output.status);
    assert!(output.stderr.is_empty(), "stderr: {:?}", output.stderr);
}

#[test]
fn last_line_without_newline_is_still_transformed() {
    let output = run(b"dduowng");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "đương\n");
    assert!(output.status.success());
}

#[test]
fn empty_input_exits_cleanly_with_no_output() {
    let output = run(b"");
    assert!(output.stdout.is_empty());
    assert!(output.status.success());
}

#[test]
fn invalid_utf8_input_fails_with_message_on_stderr() {
    let output = run(&[0xff, b'\n']);
    assert_eq!(output.status.code(), Some(1));
    assert!(!output.stderr.is_empty());
}

#[test]
fn shows_tones_feature_002() {
    // Guard test: the CLI itself is unchanged; tones come from the engine.
    let output = run(b"tieengs vieetj\nDDUOWCJ\n");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "tiếng việt\nĐƯỢC\n"
    );
    assert!(output.status.success());
}

// ---- Feature 003: Backspace in the demo ----
// 004: these run with `--no-restore`. They test how Backspace is typed in the demo; with
// restore on, `việ` (from `vieetj⌫`) is not a complete syllable and would be restored.

#[test]
fn backslash_b_is_backspace() {
    // The terminal consumes the real Backspace key, so the demo accepts `\b` (two characters).
    let output = run_with(&["--no-restore"], b"vieetj\\b\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "việ\n");
}

#[test]
fn bs_control_character_is_backspace() {
    let output = run_with(&["--no-restore"], b"vieetj\x08\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "việ\n");
}

#[test]
fn del_control_character_is_backspace() {
    // Many terminals send DEL (U+007F) for the Backspace key.
    let output = run_with(&["--no-restore"], b"vieetj\x7f\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "việ\n");
}

#[test]
fn backspace_at_line_start_passes_through() {
    let output = run(b"\\bba\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "\u{8}ba\n");
}

#[test]
fn contract_example_feature_003() {
    let output = run_with(
        &["--no-restore"],
        b"vieetj\\b\nhoaf\\b\nbas\\ba\nclasss bosss\nadddress cofffee\n",
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "việ\nhò\nba\nclass boss\naddress coffee\n"
    );
    assert!(output.status.success());
}

// ---- Feature 004: restore English words ----

#[test]
fn restores_english_words_by_default() {
    let output = run(b"text class fix\nhass bosss boss\n");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "text class fix\nhas boss bos\n"
    );
    assert!(output.status.success());
}

#[test]
fn feature_003_example_with_restore_on() {
    // 004: restore is on by default. `việ` is incomplete (iê needs a final), so it comes back
    // as the keys of what was left; `classs`/`adddress` were restored before any cancel.
    let output = run(b"vieetj\\b\nhoaf\\b\nclasss bosss\nadddress cofffee\n");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "vieej\nhò\nclasss boss\nadddress coffee\n"
    );
}

#[test]
fn no_restore_gives_telex_only_output() {
    let output = run_with(&["--no-restore"], b"text class fix\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "tẽt clas fĩ\n");
    assert!(output.status.success());
}

#[test]
fn help_prints_usage_and_exits_0() {
    let output = run_with(&["--help"], b"");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("--no-restore"));
}

#[test]
fn unknown_argument_is_a_usage_error() {
    // Empty input: the program exits without reading stdin, so writing to it could race
    // with the pipe closing (EPIPE) and fail the test helper.
    let output = run_with(&["--bogus"], b"");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--no-restore"));
}

// `#[cfg(unix)]` compiles this test only on Unix-like systems (macOS, Linux): the raw-bytes
// `OsStr` it needs doesn't exist on Windows, where arguments are UTF-16.
#[cfg(unix)]
#[test]
fn non_utf8_argument_is_a_usage_error_not_a_crash() {
    // `OsStrExt::from_bytes` builds an `OsStr` from raw bytes; it only exists on Unix.
    use std::os::unix::ffi::OsStrExt;
    let output = run_with_os(&[OsStr::from_bytes(b"\xff")], b"");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("--no-restore"));
}

// ---- Feature 008: --method ----

#[test]
fn method_vni_types_with_digits() {
    for args in [&["--method", "vni"][..], &["--method=vni"][..]] {
        let output = run_with(args, b"tieng61 vie65t\n");
        assert_eq!(String::from_utf8_lossy(&output.stdout), "tiếng việt\n");
        assert!(output.status.success(), "exit status: {}", output.status);
    }
}

#[test]
fn method_telex_is_the_default_and_can_be_named() {
    for args in [&[][..], &["--method", "telex"][..], &["--method=telex"][..]] {
        let output = run_with(args, b"tieesng 2024\n");
        assert_eq!(String::from_utf8_lossy(&output.stdout), "tiếng 2024\n");
    }
}

#[test]
fn method_combines_with_no_restore() {
    let output = run_with(&["--no-restore", "--method", "vni"], b"abc1\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ábc\n");
}

#[test]
fn bad_or_missing_method_is_a_usage_error() {
    for args in [
        &["--method", "foo"][..],
        &["--method"][..],
        &["--method="][..],
    ] {
        // No input: the program exits before reading stdin, so writing to it could race with
        // the exit and fail with a broken pipe.
        let output = run_with(args, b"");
        assert_eq!(output.status.code(), Some(2), "args: {args:?}");
        assert!(output.stdout.is_empty(), "nothing on stdout: {args:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("--method"),
            "usage on stderr: {args:?}"
        );
    }
}

#[test]
fn help_lists_method() {
    let output = run_with(&["--help"], b"");
    assert!(String::from_utf8_lossy(&output.stdout).contains("--method telex|vni"));
}

// ---- Feature 009: --tone-style ----

#[test]
fn tone_style_old_moves_the_tone() {
    for args in [&["--tone-style", "old"][..], &["--tone-style=old"][..]] {
        let output = run_with(args, b"hoaf khoer thuyr hoanf\n");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "hòa khỏe thủy hoàn\n"
        );
        assert!(output.status.success(), "exit status: {}", output.status);
    }
}

#[test]
fn tone_style_new_is_the_default_and_can_be_named() {
    for args in [
        &[][..],
        &["--tone-style", "new"][..],
        &["--tone-style=new"][..],
    ] {
        let output = run_with(args, b"hoaf\n");
        assert_eq!(String::from_utf8_lossy(&output.stdout), "hoà\n");
    }
}

#[test]
fn tone_style_combines_with_vni() {
    let output = run_with(&["--method", "vni", "--tone-style", "old"], b"hoa2\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "hòa\n");
}

#[test]
fn bad_or_missing_tone_style_is_a_usage_error() {
    for args in [
        &["--tone-style", "foo"][..],
        &["--tone-style"][..],
        &["--tone-style="][..],
    ] {
        // No input: the program exits before reading stdin (see the 008 lesson in the journey).
        let output = run_with(args, b"");
        assert_eq!(output.status.code(), Some(2), "args: {args:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("--tone-style"),
            "usage on stderr: {args:?}"
        );
    }
}

#[test]
fn help_lists_tone_style() {
    let output = run_with(&["--help"], b"");
    assert!(String::from_utf8_lossy(&output.stdout).contains("--tone-style new|old"));
}

// ---- Feature 016: --placement ----

#[test]
fn placement_strict_marks_only_right_after_a_letter() {
    for args in [&["--placement", "strict"][..], &["--placement=strict"][..]] {
        let output = run_with(args, b"dduongw did xuaw dduowngf\n");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "dduongw did xuaw đường\n"
        );
        assert!(output.status.success(), "exit status: {}", output.status);
    }
}

#[test]
fn placement_free_is_the_default_and_can_be_named() {
    for args in [&[][..], &["--placement", "free"][..]] {
        let output = run_with(args, b"dduongw\n");
        assert_eq!(String::from_utf8_lossy(&output.stdout), "đương\n");
    }
}

#[test]
fn bad_or_missing_placement_is_a_usage_error() {
    for args in [&["--placement", "loose"][..], &["--placement"][..]] {
        let output = run_with(args, b"");
        assert_eq!(output.status.code(), Some(2), "args: {args:?}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("--placement"));
    }
}

// ---- Feature 016: --split-tone ----

#[test]
fn split_tone_last_and_plain_with_no_restore() {
    let cases = [
        ("last", "minú hotél baní\n"),
        ("plain", "minus hotels bansi\n"),
        ("first", "mínu hótel báni\n"),
    ];
    for (target, expected) in cases {
        let output = run_with(
            &["--no-restore", "--split-tone", target],
            b"minus hotels bansi\n",
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected,
            "{target}"
        );
        assert!(output.status.success(), "exit status: {}", output.status);
    }
}

#[test]
fn split_tone_with_restore_on_changes_nothing() {
    let output = run_with(&["--split-tone=last"], b"minus\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "minus\n");
}

#[test]
fn bad_or_missing_split_tone_is_a_usage_error() {
    for args in [&["--split-tone", "middle"][..], &["--split-tone"][..]] {
        let output = run_with(args, b"");
        assert_eq!(output.status.code(), Some(2), "args: {args:?}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("--split-tone"));
    }
}

#[test]
fn help_lists_the_016_options() {
    let output = run_with(&["--help"], b"");
    let help = String::from_utf8_lossy(&output.stdout);
    assert!(help.contains("--placement free|strict"));
    assert!(help.contains("--split-tone first|last|plain"));
}
