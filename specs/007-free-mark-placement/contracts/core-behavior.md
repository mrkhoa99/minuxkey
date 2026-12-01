# Contract: `minuxkey-core` behavior — changes in feature 007

No public API change: `Engine`, `KeyOutcome`, `Config`, `transform_text(_with)`, `commit`,
`BACKSPACE` are unchanged. Behavior of mark keys (restore on or off):

| Guarantee | Source |
|---|---|
| A mark key changes the matching letter of the word's vowel group (or the initial `d`), not only the letter before it | FR-001, FR-004, FR-005 |
| The target is the first candidate that keeps the word possibly Vietnamese; otherwise the adjacent letter (as in 001–006) | FR-001, FR-006 |
| After `q`, `u` never takes the horn | FR-002 |
| `uo` + horn shows `uơ` when nothing follows the `o`, `ươ` otherwise, recomputed after every key and Backspace | FR-003 |
| The same mark key on an already-marked target removes the mark and makes the word literal | FR-007 (003) |
| Open `ươ` is not a valid syllable (restore treats it as invalid) | FR-008 |
| Frontends see only the resulting text (CLI and macOS identical) | FR-010 |
