# Data Model: macOS Release (010)

No engine change: `minuxkey_core::Config { restore, method, tone_style }` (008, 009) is reused.

## Settings (pure, `crates/minuxkey-macos/src/settings.rs`)

| Field | Type | Default | Saved as (`NSUserDefaults` key = value) |
|---|---|---|---|
| `method` | `InputMethod` (`Telex` \| `Vni`) | `Telex` | `inputMethod` = `"telex"` \| `"vni"` |
| `tone_style` | `ToneStyle` (`New` \| `Old`) | `New` | `toneStyle` = `"new"` \| `"old"` |

- Domain: `io.github.mrkhoa99.inputmethod.MinuxKey` (the bundle identifier), the same file as
  005's `vietnameseEnabled` (on/off mode, unchanged).
- **Reading**: each key separately; missing, not a string, or an unknown value → that field's
  default (never an error, never a panic).
- **Converting**: `Settings::config()` → `Config { method, tone_style, ..Config::default() }`
  (restore stays on: its switch is roadmap 013).
- **Never stored**: typed text, words, keys (FR-007).

## Current config (macOS only, `imk/preferences.rs`)

One `Config` for the whole app, on the main thread (`thread_local!` + `Cell`):

```text
startup        → load(): read both keys → Settings → Config
radio clicked  → set_method(m) / set_tone_style(s): update Cell, write the one key
every key      → current(): copy of the Config, passed to Session::handle
```

## Session (changed, `session.rs`)

| Field | Type | Meaning |
|---|---|---|
| `engine` | `Engine` | as in 005 |
| `config` | `Config` (new) | the config `engine` was built with |

Rule (R3): on a letter or Backspace, if `engine.preedit()` is empty and `config` ≠ the given
config, then `engine = Engine::with_config(given)`, `config = given`. A word in progress never
changes config.

## Release

| Item | Value |
|---|---|
| Version | `[workspace.package] version` in `Cargo.toml` (`0.1.0`) |
| Tag | `v` + version (`v0.1.0`) |
| Installer | `MinuxKey-<version>.pkg` (universal, signed, notarized, stapled) |
| Disk image | `MinuxKey-<version>.dmg`, volume "MinuxKey <version>": `Install MinuxKey.pkg` + `Read Me.txt` (signed, notarized, stapled) |
| Checksums | `MinuxKey-<version>.pkg.sha256`, `MinuxKey-<version>.dmg.sha256` (`shasum -a 256` format) |
| Package identifier | `io.github.mrkhoa99.inputmethod.MinuxKey` |
| Installs | `~/Library/Input Methods/MinuxKey.app` |
