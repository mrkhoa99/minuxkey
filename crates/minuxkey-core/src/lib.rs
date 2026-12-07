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
//! VNI (feature 008) uses digits instead: `1`–`5` tones, `0` no tone, `6 7 8 9` → `â ơ ă đ`.
//!
//! ```
//! use minuxkey_core::{Config, InputMethod, transform_text_with};
//!
//! let vni = Config { method: InputMethod::Vni, ..Config::default() };
//! assert_eq!(transform_text_with("tieng61 vie65t", vni), "tiếng việt");
//! // Digits that can't apply stay digits.
//! assert_eq!(transform_text_with("2024 mp3", vni), "2024 mp3");
//! ```
//!
//! Old-style tone placement (feature 009) is a setting too: `hòa` instead of `hoà`.
//!
//! ```
//! use minuxkey_core::{Config, ToneStyle, transform_text_with};
//!
//! let old = Config { tone_style: ToneStyle::Old, ..Config::default() };
//! assert_eq!(transform_text_with("hoaf hoanf", old), "hòa hoàn");
//! ```
//!
//! Feature 016 adds two more: strict mark placement ([`MarkPlacement`]) and where the tone goes
//! when a word's vowels are split ([`SplitToneTarget`]). The defaults keep the behavior above.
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
pub use marks::MarkPlacement;
pub use method::InputMethod;
pub use placement::{SplitToneTarget, ToneStyle};
