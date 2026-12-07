//! `minuxkey_linux`: the MinuxKey Vietnamese input method for Linux, an IBus engine
//! (specs/014-linux-input-method).
//!
//! ibus-daemon starts the program `ibus-engine-minuxkey --ibus` (listed in the IBus component
//! file that `scripts/linux/dev-install.sh` installs) and talks to it over D-Bus: "this key was
//! pressed", "the text field lost focus". MinuxKey answers with "show this underlined word" or
//! "insert this text".
//!
//! Layers, as in `minuxkey-windows`:
//! - `minuxkey_frontend` (shared with macOS and Windows): key routing, the on/off shortcut,
//!   settings names, the About text.
//! - [`keymap`], [`settings_store`], [`props`] and [`bus_address`]: pure Rust, compiled and
//!   tested on every OS.
//! - [`log`]: MinuxKey's few log lines, to stderr and the systemd journal.
//! - `ibus` (Linux only): the D-Bus objects IBus calls, built with `zbus`.
//!
//! Privacy: nothing typed is logged, stored or sent anywhere (constitution IV). The only things
//! stored are the on/off mode, the input method and the tone style.

pub mod bus_address;
pub mod keymap;
pub mod log;
pub mod props;
pub mod settings_store;

// `#[cfg(target_os = "linux")]`: this module exists only when building for Linux, because its
// `zbus` dependency is Linux-only (Cargo.toml). Elsewhere the crate is just the pure modules
// above, so `cargo test --workspace` still works on macOS and Windows.
#[cfg(target_os = "linux")]
pub mod ibus;
