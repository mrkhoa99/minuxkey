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
//! assert_eq!(transform_text("dduowng!"), "đương!");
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
// Feature 002 building blocks: only tests use them until T006 wires them into the engine.
// `expect(dead_code)` silences the "never used" warning and complains once it is unnecessary.
#[cfg_attr(not(test), expect(dead_code, reason = "wired into the engine in T006"))]
mod placement;
#[cfg_attr(not(test), expect(dead_code, reason = "wired into the engine in T006"))]
mod tone;

pub use engine::{Engine, KeyOutcome, transform_text};
