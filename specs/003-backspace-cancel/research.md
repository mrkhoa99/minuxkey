# Research: Backspace & Cancel

## R1 — One function for "apply or cancel a mark"

- **Decision**: Replace `telex::apply_mark_key(letters, key) -> bool` with
  `telex::mark_key(letters, key) -> MarkOutcome`, where
  `enum MarkOutcome { Applied, Cancelled, NotMark }`. Each rule computes the mark the key
  *would* produce on the last letter (or on the last two for `uo` + `w`):
  - if that letter has **no mark** → set it → `Applied` (001 behavior);
  - if it already has **that same mark** → clear it → `Cancelled`;
  - otherwise → `NotMark` (`aaw` → `âw`, unchanged).
- **Rationale**: Applying and cancelling are the same rule read in two directions, so one place
  keeps them consistent. An enum with three named cases is clearer than two booleans
  (`applied`, `cancelled`), and the compiler forces callers to handle all three.
- **Alternatives considered**: A separate `cancel_mark_key` that re-implements the rules.
  Rejected because the two copies would drift apart.
- **Rust concept**: returning an enum instead of `bool` ("boolean blindness"), exhaustive `match`
  at the call site.

## R2 — Literal mode is one flag

- **Decision**: `Engine.literal: bool`. It is set by any cancel (mark or tone). While it is set,
  `process_key` pushes every ASCII letter as a plain `Letter` and skips the mark and tone rules.
  It is cleared when the word ends, by `reset()`, and when Backspace empties the word.
- **Rationale**: Clarification Q1 (B) says "after any cancel the word is literal". One boolean
  states exactly that. Marks and tones already applied are untouched (FR-004).
- **Alternatives considered**: Remembering *which* marks were cancelled (a set per key). That would
  be needed for Q1 option A, which was rejected.
- **Rust concept**: early `return` to keep the main path flat.

## R3 — Tone cancel replaces 002's "same key again"

- **Decision**: In the tone `match`, the arm "same tone key again" changes from "push the key, keep
  the tone" (002 clarification Q1) to "clear the tone, push the key, set `literal`" (FR-002/FR-003).
  `z` is unchanged.
- **Rationale**: The 003 spec supersedes 002 Q1 explicitly. Only one `match` arm changes.

## R4 — Backspace is a `char`, and "last character shown" is "last `Letter`"

- **Decision**: `pub const BACKSPACE: char = '\u{8}';` (ASCII BS) is exported from
  `minuxkey-core`. `process_key(BACKSPACE)`:
  - letters empty → `WordEnded { word: String::new(), key: BACKSPACE }`, the same pass-through
    path as any non-letter (FR-007);
  - otherwise `letters.pop()`; if `letters` is now empty → `reset()` (FR-008); else if
    `tone_position` is `None` → `tone = Tone::None` (FR-006); return `Composing`.
- **Rationale**: Every `Letter` renders as exactly one `char` (001 R1/R2, 002 rendering), so
  "remove the last character shown" (Q2) is `Vec::pop`. No new `KeyOutcome` variant is needed.
  Frontends (005) already handle `Composing` (update preedit) and `WordEnded` (commit + emit key).
- **Alternatives considered**: (a) A new `Engine::backspace()` method. Rejected because it adds
  API surface for every frontend, while `process_key` is already the single entry point.
  (b) Treating U+007F (DEL) as Backspace in the core. Rejected because the core gets one canonical
  key, and frontends/CLI map their platform's key to it.
- **Rust concept**: `const`, `Vec::pop() -> Option<T>` (no panic on empty), `char` escapes `'\u{8}'`.

## R5 — Order of handling inside `process_key`

```text
key == BACKSPACE            → Backspace rules (R4)
key not ASCII letter        → word ends (001)
literal                     → push plain letter
mark_key(...)               → Applied: done │ Cancelled: push key, literal = true │ NotMark: ↓
tone key with a vowel       → Set(t≠tone): set │ Set(t==tone): cancel (R3) │ Remove w/ tone: clear │ else ↓
otherwise                   → push plain letter
```

Backspace is checked first because BS is not an ASCII letter and would otherwise end the word.

## R6 — CLI: `\b`, U+0008 and U+007F

- **Decision**: Before `transform_text(&line)`, the CLI replaces the two-character sequence `\b`,
  U+0008 and U+007F with `BACKSPACE`.
- **Rationale**: Terminals consume the real Backspace key during line editing (spec assumption).
  U+007F is what many terminals send for the Backspace key in raw mode, so accepting it makes piped
  recordings work. Mapping happens at the edge (CLI), not in the core (R4).
- **Rust concept**: `str::replace` with `&str` and `char` patterns, which returns a new `String`.

## R7 — Testing

- Tables: `CANCEL` (spec US1 + edge cases), `LITERAL` (US2), `BACKSPACE_CASES` (US3 + edge cases,
  written with `\u{8}` in Rust string literals; not `BACKSPACE`, which would clash with the imported
  constant), `ENGLISH` (SC-002 keystrokes). The first three together ≥ 40 (SC-001).
- The 11 superseded 001/002 expectations are updated **in the test task, with a comment**, before the
  code changes. They fail red together with the new tables.
- Property: key alphabet extended with `\u{8}`. Existing invariants (NFC, ≤ 1 tone/word, allowed
  output characters) must still hold. New engine-level property: for any letter-only key sequence,
  pressing Backspace once per character shown empties the word, and one more Backspace passes through.
- CLI: `vieetj\b` → `việ`; a piped line with U+0008 and one with U+007F → `việ`.
