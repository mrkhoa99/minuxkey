//! `minuxkey-frontend`: the part of an input method that is the same on every OS
//! (specs/012-windows-input-method/contracts/frontend.md).
//!
//! Each platform frontend (`minuxkey-macos`, `minuxkey-windows`, `minuxkey-linux`) turns its native
//! key events into a [`session::KeyInput`] and applies the [`session::ClientAction`]s it gets back.
//! Everything in between lives here, written once and tested on every OS, so the frontends behave
//! alike:
//! - [`session`]: routes keys to the engine and says what to show or insert;
//! - [`toggle`]: recognizes the on/off shortcut (Control+Shift pressed and released alone);
//! - [`settings`]: the user's choices (input method, tone style) and their saved names;
//! - [`about`]: what "About MinuxKey…" shows.
//!
//! No Vietnamese rule lives here either (constitution I): that is `minuxkey-core`'s job.
//! Privacy: nothing here stores or logs typed text (constitution IV).

pub mod about;
pub mod session;
pub mod settings;
pub mod toggle;
