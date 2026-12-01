# Contract: `minuxkey-core` public API — changes in feature 003

Builds on [001's contract](../../001-telex-letter-marks/contracts/core-api.md) and
[002's additions](../../002-telex-tone-marks/contracts/core-api.md).

## Addition

```rust
/// The key frontends pass to `Engine::process_key` for Backspace (ASCII BS, U+0008).
pub const BACKSPACE: char = '\u{8}';
```

`Engine`, `KeyOutcome` and `transform_text` are unchanged. **No new `KeyOutcome` variant.**

## Behavior of `process_key(BACKSPACE)`

| Word in progress | Returns | Effect |
|---|---|---|
| empty | `WordEnded { word: "", key: BACKSPACE }` | nothing changes; the frontend passes Backspace to the application (FR-007) |
| non-empty | `Composing` | last character shown is removed (Q2); tone kept if a vowel remains, else removed (FR-006); if the word becomes empty, it starts fresh (FR-008) |

Frontends map their platform's Backspace key (macOS `kVK_Delete`, Windows `VK_BACK`, Linux
`BackSpace`) to `BACKSPACE`. That's feature 005 and later.

## Behavior additions for letter keys

| Guarantee | Source |
|---|---|
| A repeated mark key removes the mark it created and is added as a letter (`aaa` → `aa`, `uoww` → `uow`) | FR-001 |
| A repeated tone key removes the tone and is added as a letter (`ass` → `as`) | FR-002 (supersedes 002 Q1) |
| After any cancel, every letter key is added as typed until the word ends or is emptied | FR-003 (Q1) |
| Marks and tones applied before a cancel stay (`tieengss` → `tiêngs`) | FR-004 |

`transform_text` treats `BACKSPACE` characters in its input like any other key: they edit the
word in progress, or pass through to the output when there is none.
