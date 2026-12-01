# Contract: `minuxkey-core` public API (v0.1)

This is the only surface that frontends and the CLI may use. Everything else is private.
Types are described in [data-model.md](../data-model.md).

```rust
#![forbid(unsafe_code)]

/// Result of feeding one key to the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyOutcome {
    /// The key was consumed into the word in progress; read `Engine::preedit()`.
    Composing,
    /// The key ended the word. Commit `word` (may be empty), then emit `key` unchanged.
    WordEnded { word: String, key: char },
}

/// Telex input engine for one text field. Holds only the current word.
#[derive(Debug, Default, Clone)]
pub struct Engine { /* private */ }

impl Engine {
    pub fn new() -> Self;
    /// Feed one key. Never panics for any `char`.
    pub fn process_key(&mut self, key: char) -> KeyOutcome;
    /// The word in progress, rendered as precomposed NFC text.
    pub fn preedit(&self) -> String;
    /// Discard the word in progress (e.g. focus change).
    pub fn reset(&mut self);
}

/// Transform the keystrokes of a single word: `transform_word("ddaau") == "đâu"`.
/// Non-letter characters end the word and are copied unchanged, so this equals `transform_text`.
pub fn transform_word(keys: &str) -> String;

/// Transform arbitrary text: each run of ASCII letters is one word; everything else passes
/// through. `transform_text("ddi hocj!") == "đi hocj!"`.
pub fn transform_text(keys: &str) -> String;
```

## Guarantees

| Guarantee | Source |
|---|---|
| After every `process_key`, `preedit()` reflects all keys typed so far in the word | FR-002 |
| Output contains only the input's non-letter chars, ASCII letters, and â ă ê ô ơ ư đ (upper or lower) | FR-001/004/006 |
| Output is NFC | FR-006 |
| No panic, no I/O, no global state | FR-007, FR-009, constitution I/IV |
| Adding variants to `KeyOutcome` later is a breaking change. It is acceptable before 1.0 and must be noted in the journey | constitution V |
