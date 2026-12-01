# Contract: `Session` (crate-internal, `crates/minuxkey-macos/src/session.rs`)

Pure Rust, compiled and tested on every OS. Not a public library API (the crate is a binary),
but the boundary between macOS code and the engine, so it is pinned here.

```rust
pub enum KeyInput { Letter(char), Backspace, Toggle, Other }
pub enum ClientAction { SetMarked(String), Insert(String) }
pub struct Response { pub actions: Vec<ClientAction>, pub consumed: bool, pub toggled: bool }

pub struct Session { /* engine: minuxkey_core::Engine */ }
impl Session {
    pub fn new() -> Self;
    pub fn handle(&mut self, key: KeyInput, enabled: bool) -> Response;
    pub fn commit(&mut self) -> Response;
    pub fn cancel(&mut self); // the app discarded the marked text: forget the word, insert nothing
}
```

Behavior: the key-handling table in [data-model.md](../data-model.md#key-handling-table-handle).

## Guarantees (each is a unit test)

| Guarantee | Spec |
|---|---|
| Letters produce `SetMarked` with the engine's preedit, consumed | FR-002, Q2 |
| `Other` commits (`Insert`, with restore) and is not consumed | FR-003, FR-006 |
| `Backspace` edits the word, or is not consumed when there is none | FR-004 |
| `commit()` inserts the word with the restore check (`kêp` → `keep`) | FR-005 |
| `Toggle` commits, is consumed, sets `toggled` | FR-007 |
| With `enabled = false`, every key except `Toggle` is not consumed; a word left in progress (mode turned off from the menu-bar icon) is committed first, otherwise no action | FR-007 |
| A word typed then ended equals `transform_text` of its keys | FR-002, constitution I |
| An empty word never produces `Insert("")` | — |
