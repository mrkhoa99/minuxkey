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
//! // Cancel: the same key again removes the mark or tone (`ass` → `as`, `classs` → `class`).
//! assert_eq!(transform_text("classs"), "class");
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
mod placement;
mod telex;
mod tone;

pub use engine::{BACKSPACE, Engine, KeyOutcome, transform_text};
