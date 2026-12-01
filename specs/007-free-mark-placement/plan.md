# Implementation Plan: Free Mark Placement (Telex)

**Branch**: `007-free-mark-placement` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/007-free-mark-placement/spec.md`

## Summary

Engine-only change in `minuxkey-core`; the CLI and the macOS input method pick it up unchanged.

1. **`telex::mark_key` chooses a target in the vowel group.** For a mark key (`w`, `a`/`e`/`o`,
   `d`) it builds an ordered list of *candidates* (the letter before the key first, as today;
   then the other matching vowels of the word's vowel group, last to first; for `d`, the word's
   first letter). It applies the first candidate after which the word **could still be
   Vietnamese** (`spelling::could_become_valid`, from 004). If none qualifies, it falls back to
   the adjacent candidate (exactly today's behavior) or reports `NotMark`.
2. **Cancel stays a toggle**: if the chosen target already has that mark, the mark is removed
   (`Cancelled`, 003). That is how `xuaww` → `xuaw` works without new state.
3. **`uo` + horn depends on what follows** (FR-003): `w` on `u o` always marks both; a new
   `placement::normalize_uo_horn` step after every key and after Backspace sets the `u`'s horn
   **only if something follows the `o`** (`thuở`, `huơ` vs `đương`, `người`, `rượu`).
4. **Remove the 004 stopgap**: `ươ` is closed-only again in `spelling.rs`.

No public API change.

## Technical Context

**Language/Version**: Rust stable, edition 2024, MSRV 1.85. Unchanged.

**Primary Dependencies**: none new.

**Storage**: N/A.

**Testing**: new tables in `tests/telex_table.rs`: `FREE_PLACEMENT` (≥ 40, SC-002, all three
stories and edge cases) and `MARKS_AT_END` (≥ 40, SC-003). Updated expectations from earlier
features, each with a `// 007:` comment (see "Expectations changed on purpose"). Unit tests for
candidate choice in `telex.rs` and for `normalize_uo_horn`. Existing properties (SC-005) and the
benchmark (SC-006).

**Target Platform**: any (core only).

**Project Type**: library (engine); CLI and macOS frontend unchanged.

**Performance Goals**: < 1 ms per key. A mark key now runs `could_become_valid` once per
candidate (at most 3–4 per key; ~0.4 µs each per 004's benchmark).

**Constraints**: `#![forbid(unsafe_code)]`; no panics; no logging.

**Scale/Scope**: ~150–250 changed lines plus tests; ≤ 12 tasks.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| # | Principle | Gate | Status |
|---|---|---|---|
| I | Platform-agnostic core | All placement rules in `minuxkey-core`; frontends unchanged (FR-010) | ✅ |
| II | Test-first | `FREE_PLACEMENT`, `MARKS_AT_END` and the changed expectations are written red first | ✅ |
| III | Correct Vietnamese | Fixes `thuở`, `xưa`, `cửa`; removes a stopgap that accepted a non-syllable | ✅ |
| IV | Privacy & safety | No I/O, no `unsafe`, no logging | ✅ |
| V | Idiomatic Rust | Candidate list as a small `Vec`/iterator, `Option` for "no target" | ✅ |
| VI | Responsive | Bench re-run with end-marked words | ✅ |
| VII | Spec-driven | Artifacts in `specs/007-…`; journey 007 | ✅ |
| — | CI on 3 OSes | **Now enforced** by the `ci` check (006) | ✅ |
| — | Small features first | 3 stories, ≤ 12 tasks | ✅ |

**Post-design re-check**: ✅ No violations. Complexity Tracking empty.

## Project Structure

### Documentation (this feature)

```text
specs/007-free-mark-placement/
├── plan.md, research.md, data-model.md, quickstart.md
├── contracts/core-behavior.md   # the placement rules as a behavior contract (no API change)
├── checklists/requirements.md
└── tasks.md                     # /speckit-tasks
```

### Source Code (changes only)

```text
crates/minuxkey-core/
├── src/
│   ├── telex.rs       # mark_key: candidate list + validity choice + fallback; unit tests
│   ├── placement.rs   # + normalize_uo_horn(letters) (FR-003); unit tests
│   ├── spelling.rs    # ươ closed-only again (FR-008)
│   └── engine.rs      # call normalize after letter keys and Backspace (Normal mode only)
├── tests/telex_table.rs  # + FREE_PLACEMENT, MARKS_AT_END; 007-commented expectation changes
└── benches/process_key.rs  # + end-marked words
docs/journey/007-free-mark-placement.md, ROADMAP.md
```

**Structure Decision**: No new module. Choosing *where* a mark goes is a Telex rule
(`telex.rs`); the `uơ`/`ươ` shape depends on the syllable's layout, like tone placement
(`placement.rs`); `mark_key` borrows the spelling check from 004.

## Expectations changed on purpose

| Table (feature) | Input | Old | New (007) | Why |
|---|---|---|---|---|
| LOWERCASE (001) | `uow` | `ươ` | `uơ` | nothing follows the `o` (FR-003) |
| MIXED_CASE (001) | `UOW`, `Uow`, `uOW` | `ƯƠ`, `Ươ`, `ưƠ` | `UƠ`, `Uơ`, `uƠ` | same |
| RESTORE (004 review fixes) | `thuowr`, `huow` | `thưở`, `hươ` (stopgap) | `thuở`, `huơ` | FR-003, FR-008 |
| preedit test (001) | `dduowng` after `w` | `đươ` | `đuơ` (then `đươn` after `n`) | FR-003 |
| BACKSPACE_CASES (003) | `dduowc⌫⌫` | `đư` | `đu` | the `u`'s horn exists only while something follows the `o` |
| PLACEMENT (002, restore off) | `bananas` | `bánana` | `bannas` | the second `a` reaches back (`bân`), the third toggles it off and the word turns literal; with restore on `banana` is still restored |

The implementation task re-runs every earlier table and adds any further change here, with a
reason, before changing code (test-first).

## Complexity Tracking

None.
