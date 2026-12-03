# Implementation Plan: Telex Tone Marks

**Branch**: `002-telex-tone-marks` | **Date**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/002-telex-tone-marks/spec.md`

## Summary

Add the five Vietnamese tones (Telex `s f r x j`, remove with `z`) to `minuxkey-core`.
The tone is stored **once per word** (`Engine.tone`), not on a letter. Each time the word is
rendered, a pure function `tone_position(&[Letter]) -> Option<usize>` applies the spec's six
placement rules to pick the vowel that shows it. Because the position is recomputed on every
render, the tone moves automatically as the user types (FR-003). The only design work needed
is new code in three small modules. The public API (`Engine`, `KeyOutcome`, `transform_text`) and
the CLI are unchanged.

## Technical Context

**Language/Version**: Rust stable (1.100 locally), edition 2024, MSRV 1.85. Unchanged from 001.

**Primary Dependencies**: none at runtime. Dev-only: `proptest`, `unicode-normalization` (now also
used to count tone marks via NFD), `criterion`. No new crates.

**Storage**: N/A.

**Testing**: `cargo test --workspace`. Four new tables in `tests/telex_table.rs`:
`TONE_KEYS`, `PLACEMENT`, `CHANGE_REMOVE`, `TONE_CASE` (≥ 60 entries together, SC-002), a 120-entry render test (SC-001), placement unit tests per rule, a new property
"≤ 1 tone mark per word" (SC-004). All 001 tests unchanged (SC-003).

**Target Platform**: any (no OS APIs).

**Project Type**: library + CLI (existing workspace).

**Performance Goals**: < 1 ms per key (constitution VI). Placement is O(letters in word), which is
less than about 10 letters, so the cost should stay in nanoseconds. The benchmark gets toned words.

**Constraints**: `#![forbid(unsafe_code)]`, no panics, NFC output, no logging (unchanged).

**Scale/Scope**: about 250–350 new lines plus tests; ≤ 15 tasks.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| # | Principle | Gate | Status |
|---|---|---|---|
| I | Platform-agnostic core | All tone logic in `minuxkey-core`; CLI untouched | ✅ |
| II | Test-first | Placement rules and render table tested before implementation; behavior tables fail first | ✅ |
| III | Correct Vietnamese, Unicode | Precomposed NFC for all 120 toned vowels; new-style placement documented with rules + examples. Restore still deferred to 004 | ⚠ deferred (same as 001), see Complexity Tracking |
| IV | Privacy & safety | No I/O, no logging, no `unsafe`, no new dependencies | ✅ |
| V | Idiomatic, learnable Rust | Enums, `match`, `Option`, `Range`, iterator `position`; no macros or generics | ✅ |
| VI | Responsive | Benchmark extended with toned words | ✅ |
| VII | Spec-driven & transparent | Artifacts in `specs/002-…`; journey entry 002 | ✅ |
| — | Small features first | 4 stories, ≤ 15 tasks expected | ✅ |
| — | CI on 3 OSes | Still not set up (separate roadmap item) | ⚠ deferred, see Complexity Tracking |

**Post-design re-check (after Phase 1)**: ✅ No new violations. Making the vowel group
configurable (clarification Q2) is deliberately **not** built now. It is isolated in one function
(`first_vowel_group`), so roadmap item 015 can add a setting without restructuring.

## Project Structure

### Documentation (this feature)

```text
specs/002-telex-tone-marks/
├── plan.md              # This file
├── research.md          # Phase 0: decisions + Rust concepts
├── data-model.md        # Phase 1: Tone, Engine.tone, placement algorithm
├── quickstart.md        # Phase 1: validation guide
├── contracts/
│   └── core-api.md      # Public API unchanged; behavior additions
├── checklists/requirements.md
└── tasks.md             # Created by /speckit-tasks
```

### Source Code (changes only)

```text
crates/minuxkey-core/
├── src/
│   ├── lib.rs            # + mod tone; mod placement; crate docs example with tones
│   ├── tone.rs           # NEW: Tone enum, apply(char, Tone) -> char (60-entry table)
│   ├── placement.rs      # NEW: first_vowel_group(), tone_position() — the six rules
│   ├── letter.rs         # + Letter::is_vowel(), Letter::to_char_with(Tone)
│   ├── telex.rs          # + tone_key(char) -> Option<ToneKey>
│   └── engine.rs         # + tone: Tone field; tone keys in process_key; render with tone
├── tests/
│   ├── telex_table.rs    # + TONE_KEYS, PLACEMENT, CHANGE_REMOVE, TONE_CASE (≥ 60 total)
│   └── properties.rs     # + at most one tone mark per word
└── benches/process_key.rs  # + toned words
```

**Structure Decision**: Same workspace. Two new private modules keep each concern small and
separately testable. `tone.rs` covers what a toned character looks like, and `placement.rs`
covers where the tone goes. `engine.rs` only wires them together.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| Principle III: non-Vietnamese words not restored (`case` → `cáe`) | Restore needs syllable validation, which is roadmap 004 | Same justification as 001. With tones, English words are altered more often, so 004 should follow soon (see roadmap) |
| CI on Windows/macOS/Linux not set up | Separate roadmap item | Unchanged from 001; local quickstart runs the same checks |
