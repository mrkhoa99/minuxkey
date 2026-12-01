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
//! // Telex rules arrive in tasks T006–T010; for now letters pass through unchanged.
//! assert_eq!(transform_text("xin chao!"), "xin chao!");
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
mod telex;

pub use engine::{Engine, KeyOutcome, transform_text};
