# Contract: `minuxkey-core` API — changes in feature 008

Additive. Everything from 001–007 (`Engine`, `KeyOutcome`, `transform_text(_with)`, `commit`,
`BACKSPACE`) is unchanged.

```rust
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum InputMethod {
    #[default]
    Telex,
    Vni,
}

pub struct Config {
    pub restore: bool,        // 004, default true
    pub method: InputMethod,  // 008, default Telex
}
```

| Guarantee | Source |
|---|---|
| `Config::default()` and `Engine::new()` behave exactly as in 007 (Telex) | FR-001, FR-011 |
| With `method: Vni`, letters are plain and digits `0`–`9` are tone/mark keys per data-model.md | FR-002, FR-003, FR-007 |
| VNI marks are placed freely with 007's candidate choice; `uơ`/`ươ` as in 007 | FR-004 |
| A digit that can't apply is typed as itself; the word is then literal | FR-005 |
| The same tone/mark digit again cancels it and types the digit; the word is then literal | FR-006 |
| Backspace and restore behave as in Telex; restored VNI words show the typed keys | FR-008 |
| In Telex, a digit ends the word (unchanged) | spec, Assumptions |

Callers that build `Config` with a struct literal must add `method` (or use
`..Config::default()`); in this repo only tests and the bench do.
