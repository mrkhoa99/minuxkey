# Implementation Plan: Backspace & Cancel

**Branch**: `003-backspace-cancel` | **Date**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/003-backspace-cancel/spec.md`

## Summary

Three engine changes in `minuxkey-core`, plus one in the CLI:

1. **Cancel**: the 001 mark rules become a single function that reports *applied*, *cancelled*
   or *not a mark*. A repeated mark key (`aaa`, `ddd`, `aww`, `uoww`) clears the mark it created.
   A repeated tone key (`ass`) clears the tone, replacing 002's "plain letter, tone kept".
2. **Literal mode**: any cancel sets `Engine.literal = true`. From then on, every letter key is
   pushed as typed until the word ends or Backspace empties it (clarification Q1).
3. **Backspace**: `process_key(BACKSPACE)` pops the last `Letter`, which is the last character shown
   (clarification Q2), because one letter renders as one character. It drops the tone if no vowel
   is left, and resets everything when the word becomes empty. On an empty word it returns the
   existing `KeyOutcome::WordEnded { word: "", key }`, so it passes through. **No new `KeyOutcome`
   variant is needed.**
4. **CLI**: translate `\b` and the control characters U+0008 / U+007F to `BACKSPACE` before
   transforming each line.

The only public API addition is a constant, `minuxkey_core::BACKSPACE`.

## Technical Context

**Language/Version**: Rust stable, edition 2024, MSRV 1.85. Unchanged.

**Primary Dependencies**: none at runtime. Dev-only crates unchanged (`proptest`,
`unicode-normalization`, `criterion`).

**Storage**: N/A.

**Testing**: `cargo test --workspace`. New tables `CANCEL`, `LITERAL` and `BACKSPACE_CASES` in
`tests/telex_table.rs` (≥ 40 cases together, SC-001; not named `BACKSPACE`, which would clash with
the imported constant), an `ENGLISH` table for SC-002, updated 001/002
expectations (spec: "Expectations replaced on purpose"), new property tests with Backspace in the
key alphabet (SC-004), and CLI tests for `\b` and U+0008/U+007F.

**Target Platform**: any (no OS APIs).

**Project Type**: library + CLI (existing workspace).

**Performance Goals**: < 1 ms per key, including Backspace (`Vec::pop` + one placement pass).

**Constraints**: `#![forbid(unsafe_code)]`, no panics (Backspace on an empty word must not pop
from an empty `Vec` unchecked), no logging.

**Scale/Scope**: about 150–250 changed lines plus tests; ≤ 15 tasks.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| # | Principle | Gate | Status |
|---|---|---|---|
| I | Platform-agnostic core | Cancel, literal mode and Backspace all live in `minuxkey-core`; the CLI only maps `\b`/control chars to `BACKSPACE` | ✅ |
| II | Test-first | New tables fail first; superseded 001/002 expectations are updated in the *test* task, before the code changes them | ✅ |
| III | Correct Vietnamese, Unicode | NFC preserved; restore of English words still deferred to **004** (cancel lets users type them by hand meanwhile) | ⚠ deferred, see Complexity Tracking |
| IV | Privacy & safety | No I/O in core; Backspace keeps nothing beyond the current word | ✅ |
| V | Idiomatic, learnable Rust | Enum result instead of `bool` (`MarkOutcome`), `Vec::pop` → `Option`, `const`; no macros or generics | ✅ |
| VI | Responsive | Benchmark extended with cancel + Backspace sequences | ✅ |
| VII | Spec-driven & transparent | Artifacts in `specs/003-…`; journey entry 003 | ✅ |
| — | Small features first | 4 stories; ≤ 15 tasks expected | ✅ |
| — | CI on 3 OSes | Roadmap **006** (spec draft in `docs/drafts/`); checks run locally | ⚠ deferred, see Complexity Tracking |

**Post-design re-check (after Phase 1)**: ✅ No new violations. The public API only *gains*
a constant; existing callers are unaffected.

## Project Structure

### Documentation (this feature)

```text
specs/003-backspace-cancel/
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1: Engine.literal, MarkOutcome, key handling order, Backspace
├── quickstart.md        # Phase 1
├── contracts/
│   ├── core-api.md      # + BACKSPACE constant and its behavior
│   └── cli.md           # + `\b`, U+0008, U+007F
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (changes only)

```text
crates/minuxkey-core/
├── src/
│   ├── lib.rs        # + pub use engine::BACKSPACE; docs example with cancel
│   ├── telex.rs      # apply_mark_key → mark_key(...) -> MarkOutcome { Applied, Cancelled, NotMark }
│   └── engine.rs     # + literal: bool; BACKSPACE const; cancel + literal + Backspace handling
├── tests/
│   ├── telex_table.rs  # + CANCEL, LITERAL, BACKSPACE_CASES, ENGLISH; 11 superseded expectations updated
│   └── properties.rs   # + Backspace in key alphabet; "N backspaces empty the word" property
└── benches/process_key.rs  # + cancel and Backspace sequences
crates/minuxkey-cli/
├── src/main.rs     # map `\b`, U+0008, U+007F → BACKSPACE
└── tests/cli.rs    # + `\b` and control-character tests
```

**Structure Decision**: Same workspace, no new modules. Cancel belongs with the mark rules in
`telex.rs`, and Backspace and literal mode are word state in `engine.rs`.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| Principle III: non-Vietnamese words not restored automatically | Restore is roadmap 004, the next feature | Unchanged from 001/002. 003 reduces the impact: users can now type English words by hand with cancels (`classs` → `class`) |
| CI on Windows/macOS/Linux not set up | Roadmap 006, after the macOS release (005) by the maintainer's priority | Checks run locally via quickstart |
