# Contract: `minuxkey-core` public API — changes in feature 004

Builds on [001](../../001-telex-letter-marks/contracts/core-api.md),
[002](../../002-telex-tone-marks/contracts/core-api.md) and
[003](../../003-backspace-cancel/contracts/core-api.md).

## Additions

```rust
/// Engine settings, passed in as plain data (constitution I).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    /// Give back the typed keys for words that can't be Vietnamese (feature 004). Default: `true`.
    pub restore: bool,
}

impl Default for Config { /* restore: true */ }

impl Engine {
    /// Creates an engine with an empty word and the given settings.
    pub fn with_config(config: Config) -> Self;
}

/// Like `transform_text`, with the given settings.
pub fn transform_text_with(keys: &str, config: Config) -> String;

impl Engine {
    /// Ends the word and returns the text to commit, with the end-of-word restore check.
    /// Frontends use this (not `preedit()`) to commit without a key, e.g. on focus loss.
    pub fn commit(&mut self) -> String;
}
```

`commit` was added after code review: without it, a frontend committing on focus loss could only
read `preedit()` and would commit `kêp` where a space gives `keep`.

Unchanged signatures: `Engine::new()` (= `with_config(Config::default())`), `process_key`,
`preedit`, `reset` (keeps the config), `transform_text` (= `transform_text_with(keys,
Config::default())`), `KeyOutcome`, `BACKSPACE`. **No new `KeyOutcome` variant.**

## Behavior with `restore: true` (default)

| Guarantee | Source |
|---|---|
| After a letter key, if the word has a vowel and can no longer become a Vietnamese syllable (tone ignored), `preedit()` becomes the typed keys and the rest of the word is literal | FR-002 |
| When a word ends and it is not a complete valid syllable, `WordEnded.word` is the typed keys | FR-003 |
| Words with no vowel, and one-letter words, are never restored | FR-005 |
| Valid syllables produced by 001–003 are never restored | FR-006 |
| A word with a cancel (003) is never restored | FR-010 (Q1 = B) |
| A restored word is exactly the keys typed for it (case kept), or the canonical keys of what remained after a Backspace | FR-001, FR-007 |

## Behavior with `restore: false`

Exactly features 001–003 (FR-008).

## Behavior change for existing callers

`transform_text` and `Engine::new()` now restore by default. Output changes only for words that
aren't valid Vietnamese syllables (`book` → `book`, was `bôk`). The crate-level doc example
`transform_text("classs") == "class"` becomes `transform_text("class") == "class"`.
