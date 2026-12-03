# Contract: `minuxkey-frontend` (shared adapter logic)

A library crate with no OS dependency, `#![forbid(unsafe_code)]`, tested on every OS. Both
`minuxkey-macos` and `minuxkey-windows` depend on it. It holds what was `pub(crate)` in
`minuxkey-macos` (005, 010), made `pub` and otherwise **unchanged in behavior**. The existing
tests move with it.

## `session` (from `minuxkey-macos/src/session.rs`)

```rust
pub enum KeyInput { Char(char), Backspace, Toggle, Other }
pub enum ClientAction { SetMarked(String), Insert(String) }
pub struct Response { pub actions: Vec<ClientAction>, pub consumed: bool, pub toggled: bool }
pub struct Session { /* engine + config */ }
impl Session {
    pub fn new() -> Self;
    pub fn handle(&mut self, key: KeyInput, enabled: bool, config: Config) -> Response;
    pub fn commit(&mut self) -> Response;   // word end without a key (focus change, click)
    pub fn cancel(&mut self);               // the app ended the composition itself
}
```

## `toggle` (from `minuxkey-macos/src/keymap.rs`)

```rust
pub struct Modifiers { pub control: bool, pub shift: bool, pub other: bool }
pub struct ToggleDetector { /* armed_at: Option<f64> */ }
pub const TOGGLE_MAX_HOLD: f64 = 0.6;
impl ToggleDetector {
    pub fn modifiers_changed(&mut self, modifiers: Modifiers, time_secs: f64) -> bool;
    pub fn cancel(&mut self);
}
```

- **`other`**: any modifier that turns it into another shortcut. macOS sets it for ⌘ or ⌥;
  Windows sets it for Alt or Win.
- **Rename**: `flags_changed` becomes `modifiers_changed`, a neutral name. The macOS caller is
  updated.
- **Behavior and tests are unchanged**: it fires on the release of Ctrl+Shift held ≤ 0.6 s with
  nothing else in between.

## `settings` (from `minuxkey-macos/src/settings.rs`)

```rust
pub struct Settings { pub method: InputMethod, pub tone_style: ToneStyle }
impl Settings {
    pub fn from_saved(method: Option<&str>, tone_style: Option<&str>) -> Self;
    pub fn config(self) -> Config;
}
pub fn method_name(InputMethod) -> &'static str;   // "telex" | "vni"
pub fn tone_style_name(ToneStyle) -> &'static str; // "new" | "old"
```

- The macOS storage key constants (`METHOD_KEY`, `TONE_STYLE_KEY`) stay in `minuxkey-macos`:
  they're `NSUserDefaults` names.
- Windows has its own registry value names (data-model.md).

## `about` (added in 012, at the maintainer's request)

```rust
pub const VERSION: &str;      // the workspace version
pub const AUTHOR: &str;       // "Khoa Dinh Truong"
pub const LICENSE: &str;      // "MIT OR Apache-2.0"
pub const PROJECT_URL: &str;  // "https://github.com/mrkhoa99/minuxkey"
pub fn title() -> String;     // "MinuxKey 0.1.0"
pub fn details() -> String;   // description, "Made by …", license, link
```

Both frontends' "About MinuxKey…" menu items show exactly this text: an `NSAlert` on macOS, and
a `MessageBoxW` on Windows.

## What stays per OS

- **Key classification**, from native events to `KeyInput`:
  - `minuxkey-macos/src/keymap.rs` (key codes);
  - `minuxkey-windows/src/keymap.rs` (virtual keys).
- **Storage, menus, and applying `ClientAction`s** to the OS's text APIs.
