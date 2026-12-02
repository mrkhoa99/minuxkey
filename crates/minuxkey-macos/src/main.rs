//! `minuxkey-macos`: the MinuxKey Vietnamese input method for macOS.
//!
//! It runs as a background app inside `MinuxKey.app` in `~/Library/Input Methods/`; macOS starts
//! it when the user selects MinuxKey as an input source. Install with `scripts/macos/install.sh`.
//!
//! Two layers (specs/005-macos-input-method/plan.md):
//! - [`session`]: pure Rust, on every OS: routes keys to the engine and says what to show.
//! - `imk` (macOS only): the `unsafe` bridge to Apple's InputMethodKit.
//!
//! Privacy: nothing typed is logged, stored or sent anywhere (constitution IV).

// On other systems only the tests use these (the macOS adapter is compiled out), so allow the
// "never used" warnings there instead of failing `clippy -D warnings` on Linux/Windows CI.
#[cfg_attr(
    not(target_os = "macos"),
    allow(dead_code, reason = "used only by the macOS adapter")
)]
mod keymap;
#[cfg_attr(
    not(target_os = "macos"),
    allow(dead_code, reason = "used only by the macOS adapter")
)]
mod session;
#[cfg_attr(
    not(target_os = "macos"),
    allow(dead_code, reason = "used only by the macOS adapter")
)]
mod settings;

// `#[cfg(...)]` is *conditional compilation*: the item below only exists when building for
// macOS. On Windows and Linux the module isn't compiled at all, so its macOS-only dependencies
// aren't needed there.
#[cfg(target_os = "macos")]
mod imk;

#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    imk::run()
}

/// On other systems the binary only explains itself, so `cargo build --workspace` still works
/// everywhere (research.md R7).
#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    eprintln!("MinuxKey's input method runs on macOS only.");
    std::process::ExitCode::FAILURE
}
