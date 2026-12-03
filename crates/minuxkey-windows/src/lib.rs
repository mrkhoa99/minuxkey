//! `minuxkey`: the MinuxKey Vietnamese input method for Windows, a Text Services Framework (TSF)
//! text input processor (specs/012-windows-input-method).
//!
//! Windows loads `minuxkey.dll` into each app that has keyboard focus, once MinuxKey is
//! registered (`regsvr32`, or `scripts/windows/dev-install.ps1`) and picked as a keyboard.
//!
//! Layers, as in `minuxkey-macos` (plan.md "Source Code"):
//! - `minuxkey_frontend` (shared with macOS): key routing, the on/off shortcut, settings names.
//! - [`keymap`], [`settings_store`] and [`forwarder`]: pure Rust, compiled and tested on every OS.
//! - `tsf` (Windows only): the `unsafe` bridge to TSF and COM.
//!
//! Privacy: nothing typed is logged, stored or sent anywhere (constitution IV). The only things
//! stored are the on/off mode, the input method and the tone style.

pub mod forwarder;
pub mod keymap;
pub mod settings_store;

// `#[cfg(windows)]`: this module exists only when building for Windows. Elsewhere the crate is
// just the pure modules above, so `cargo test --workspace` works on macOS and Linux too.
#[cfg(windows)]
pub mod tsf;
