//! # minuxkey-core
//!
//! The platform-independent engine of MinuxKey, a Vietnamese input method.
//!
//! The engine receives one key at a time and keeps the *word in progress*. Operating-system
//! frontends (macOS, Windows, Linux) show that word as "preedit" text while the user types,
//! then commit it when a non-letter key ends the word.
//!
//! ```
//! use minuxkey_core::transform_text;
//!
//! // Telex letter marks: `dd` → `đ`, `aa` → `â`, `uow` → `ươ`, …
//! assert_eq!(transform_text("ddaau"), "đâu");
//! // Tones: `s f r x j` (sắc, huyền, hỏi, ngã, nặng), placed on the right vowel.
//! assert_eq!(transform_text("tieengs vieetj!"), "tiếng việt!");
//! // Restore: words that can't be Vietnamese come back as typed (feature 004).
//! assert_eq!(transform_text("text class"), "text class");
//! // Cancel: the same key again removes the mark or tone, and keeps what you see (`hass` → `has`).
//! assert_eq!(transform_text("hass"), "has");
//! ```
//!
//! ## Privacy
//!
//! This crate performs no I/O, keeps no history beyond the current word, and never logs
//! what is typed (constitution, principle IV).

// `forbid` is stronger than `deny`: no module in this crate can re-allow `unsafe` code.
#![forbid(unsafe_code)]

// Modules are private by default in Rust. Only the items re-exported below are the public API
// (see specs/001-telex-letter-marks/contracts/core-api.md).
mod engine;
mod letter;
mod marks;
mod method;
mod placement;
mod spelling;
mod telex;
mod tone;
mod vni;

pub use engine::{BACKSPACE, Config, Engine, KeyOutcome, transform_text, transform_text_with};
pub use method::InputMethod;
