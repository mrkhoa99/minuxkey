# Contract: engine configuration (public API of `minuxkey-core`)

```rust
pub struct Config {
    pub restore: bool,
    pub method: InputMethod,
    pub tone_style: ToneStyle,
    pub placement: MarkPlacement,      // new
    pub split_tone: SplitToneTarget,   // new
}

impl Config {
    /// restore on, Telex, new style, free placement, first group.
    pub const DEFAULT: Config;
}
impl Default for Config { /* returns Config::DEFAULT */ }

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum MarkPlacement { #[default] Free, Strict }

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum SplitToneTarget { #[default] FirstGroup, LastGroup, PlainLetter }
```

Both enums are re-exported from the crate root next to `ToneStyle`, with `///` docs and a
doctest each (`transform_text_with` examples from the spec tables).

## Guarantees

- `Config::DEFAULT` gives byte-identical output to today for every key sequence (SC-001: all
  existing tests pass unchanged, apart from `const` literals switching to `..Config::DEFAULT`).
- With `restore: true`, `split_tone` has no visible effect (research R6).
- Every combination never panics, outputs NFC, at most one tone per word (property tests).
- `process_key` stays under 1 ms p99 with any combination (benchmark).

## Call sites to update

- `crates/minuxkey-core/tests/*.rs` and `benches/process_key.rs`: `Config { … }` literals →
  `..Config::DEFAULT`.
- `crates/minuxkey-cli`: two flags (contracts/cli.md).
- `crates/minuxkey-frontend/src/settings.rs`: three fields, names, `with_engine_options`.
- `crates/minuxkey-macos`: preferences + Settings window (contracts/settings-ui.md).
- `crates/minuxkey-windows`, `crates/minuxkey-linux`: no change (defaults through
  `Settings::from_saved`).
