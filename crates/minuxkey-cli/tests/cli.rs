//! End-to-end tests: run the real `minuxkey-cli` binary with piped input
//! (specs/001-telex-letter-marks/contracts/cli.md).

// clippy.toml's `allow-expect-in-tests` covers `#[test]` functions, but not helpers like
// `run` below. In test code, failing to start the binary should abort the test, so `expect`
// is the right tool here. A `reason` documents why the lint is allowed.
#![allow(
    clippy::expect_used,
    reason = "test helper: setup failures should abort the test"
)]

use std::io::Write;
use std::process::{Command, Output, Stdio};

/// Runs the binary, writes `input` to its stdin, closes stdin (end of input), and waits.
fn run(input: &[u8]) -> Output {
    // Cargo sets `CARGO_BIN_EXE_<name>` for integration tests: the path of the built binary.
    let mut child = Command::new(env!("CARGO_BIN_EXE_minuxkey-cli"))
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

#[test]
fn backslash_b_is_backspace() {
    // The terminal consumes the real Backspace key, so the demo accepts `\b` (two characters).
    let output = run(b"vieetj\\b\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "việ\n");
}

#[test]
fn bs_control_character_is_backspace() {
    let output = run(b"vieetj\x08\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "việ\n");
}

#[test]
fn del_control_character_is_backspace() {
    // Many terminals send DEL (U+007F) for the Backspace key.
    let output = run(b"vieetj\x7f\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "việ\n");
}

#[test]
fn backspace_at_line_start_passes_through() {
    let output = run(b"\\bba\n");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "\u{8}ba\n");
}

#[test]
fn contract_example_feature_003() {
    let output = run(b"vieetj\\b\nhoaf\\b\nbas\\ba\nclasss bosss\nadddress cofffee\n");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "việ\nhò\nba\nclass boss\naddress coffee\n"
    );
    assert!(output.status.success());
}
