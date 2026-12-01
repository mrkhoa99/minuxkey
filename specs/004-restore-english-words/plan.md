# Implementation Plan: Restore English Words

**Branch**: `004-restore-english-words` | **Date**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/004-restore-english-words/spec.md`

## Summary

Four engine changes in `minuxkey-core`, plus one in the CLI:

1. **Remember the keys.** `Engine` gains `keys: Vec<char>`, the keys of the word in progress as
   typed (FR-001). Backspace rebuilds it from what is shown (FR-007).
2. **Spelling rules.** A new private module `spelling.rs` answers two questions about the letters
   of a word: *could this still become a Vietnamese syllable?* (while typing, tone ignored) and
   *is this a complete Vietnamese syllable?* (when the word ends, tone rule included). The rules
   are small static tables: initials, vowel combinations, finals (FR-004).
3. **One mode instead of a `bool`.** 003's `literal: bool` becomes
   `enum Mode { Normal, Cancelled, Restored }`. Both `Cancelled` and `Restored` are literal, but
   only `Normal` words may be restored (clarification Q1 = B, FR-010).
4. **Configuration as plain data.** `pub struct Config { pub restore: bool }` (default `true`),
   `Engine::with_config` and `transform_text_with`. `Engine::new()` and `transform_text` keep
   their signatures and use the default (FR-008).
5. **CLI**: a `--no-restore` flag (FR-009).

`KeyOutcome` is unchanged. A restore while typing is just a different `preedit()`; a restore at
the end of the word is just a different `word` in `WordEnded`.

## Technical Context

**Language/Version**: Rust stable, edition 2024, MSRV 1.85. Unchanged.

**Primary Dependencies**: none at runtime. Dev-only crates unchanged (`proptest`,
`unicode-normalization`, `criterion`). The CLI parses its one flag with `std::env::args`; no
argument-parsing crate.

**Storage**: N/A. The key record lives only as long as the word (FR-011).

**Testing**: `cargo test --workspace`. New tables in `tests/telex_table.rs`: `RESTORE` (spec
stories, edge cases, ≥ 40 cases, SC-002), `ENGLISH_NATURAL` (SC-001), `VIETNAMESE_WORDS` (≥ 200
common words, SC-003). The 001–003 tables switch to a restore-off helper and keep every
expectation (SC-004). Unit tests for `spelling.rs`. New properties (SC-005). CLI tests for the
default and `--no-restore`.

**Target Platform**: any (no OS APIs).

**Project Type**: library + CLI (existing workspace).

**Performance Goals**: < 1 ms per key (SC-006). The checks scan a word of a few letters against
tables of ~70 entries: expected well under 1 µs. Benchmarked.

**Constraints**: `#![forbid(unsafe_code)]`; no panics (no unchecked indexing in the parser); the
key record never leaves the engine except as the restored word, and is never logged.

**Scale/Scope**: about 300–400 changed lines plus tests (the spelling tables are most of it);
≤ 15 tasks.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| # | Principle | Gate | Status |
|---|---|---|---|
| I | Platform-agnostic core | Spelling rules, the key record and restore all live in `minuxkey-core`; the CLI only parses `--no-restore`. `Config` is plain data passed in (principle I, last bullet) | ✅ |
| II | Test-first | `RESTORE`, `ENGLISH_NATURAL`, `VIETNAMESE_WORDS` and `spelling` unit tests are written red first. The 001–003 tables move to the restore-off helper in the same test task, so they stay green | ✅ |
| III | Correct Vietnamese, Unicode | **Closes the deferral from 001–003**: non-Vietnamese words are restored to their raw keys. NFC unchanged (restored text is ASCII letters) | ✅ |
| IV | Privacy & safety | The key record is part of the word in progress and cleared with it; no logging; `Debug` on `Engine` is unchanged in kind (it already shows the letters) | ✅ |
| V | Idiomatic, learnable Rust | Enum instead of a second `bool` (`Mode`), `Default` + struct update syntax for `Config`, `&'static` tables, iterator `any`; no macros or generics | ✅ |
| VI | Responsive | Benchmark extended with English words and restore off/on | ✅ |
| VII | Spec-driven & transparent | Artifacts in `specs/004-…`; journey entry 004 | ✅ |
| — | Small features first | 3 stories; ≤ 15 tasks expected | ✅ |
| — | CI on 3 OSes | Roadmap **006**; checks run locally | ⚠ deferred, see Complexity Tracking |

**Post-design re-check (after Phase 1)**: ✅ No new violations. The public API only gains
`Config`, `Engine::with_config` and `transform_text_with`. **Behavior** of `transform_text` changes
for non-words (restore is on by default), which is the point of the feature; the crate-level doc
example `classs → class` is updated (it becomes `classs`; `class` now types `class`).

## Project Structure

### Documentation (this feature)

```text
specs/004-restore-english-words/
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1: Mode, key record, spelling tables, check algorithm
├── quickstart.md        # Phase 1
├── contracts/
│   ├── core-api.md      # + Config, Engine::with_config, transform_text_with, restore behavior
│   └── cli.md           # + --no-restore
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (changes only)

```text
crates/minuxkey-core/
├── src/
│   ├── lib.rs        # + mod spelling; pub use Config, transform_text_with; doc example
│   ├── spelling.rs   # NEW: tables + could_become_valid(letters) + is_valid_syllable(letters, tone)
│   ├── letter.rs     # + Letter::keys(): the canonical keys that type this letter (for Backspace)
│   └── engine.rs     # literal: bool → mode: Mode; + keys: Vec<char>; + config; restore checks
├── tests/
│   ├── telex_table.rs  # 001–003 tables → restore-off helper; + RESTORE, ENGLISH_NATURAL, VIETNAMESE_WORDS
│   └── properties.rs   # + "restore on gives restore-off output or the raw keys"; run old properties both ways
└── benches/process_key.rs  # + English words; restore on and off
crates/minuxkey-cli/
├── src/main.rs     # --no-restore flag; usage error on unknown arguments
└── tests/cli.rs    # + default restores, --no-restore keeps 003 output, bad flag → exit 2
docs/journey/004-restore-english-words.md   # NEW
ROADMAP.md                                   # 004 ✅ when done
```

**Structure Decision**: Same workspace. One new private module, `spelling.rs`, because the
spelling tables are a separate concern from Telex keys (`telex.rs`) and tone placement
(`placement.rs`), and VNI (roadmap 008) will reuse them unchanged.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| CI on Windows/macOS/Linux not set up | Roadmap 006, after the macOS release (005) by the maintainer's priority | Checks run locally via quickstart |
