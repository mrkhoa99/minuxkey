# Implementation Plan: Old-Style Tone Placement Option

**Branch**: `009-old-style-tone` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/009-old-style-tone/spec.md`

## Summary

`ToneStyle { New, Old }` in `Config` (default `New`), passed to `placement::tone_position`, where
old style simply skips rule 4 (`oa`/`oe`/`uy` → second vowel); rules 5 and 6 then give `hòa`,
`thủy`, and still `hoàn`, `ngoài` (research R2). The CLI gains `--tone-style new|old`. macOS
unchanged.

## Technical Context

**Language/Version**: Rust stable, edition 2024, MSRV 1.85. Unchanged.

**Primary Dependencies**: none new.

**Storage**: N/A.

**Testing**: old-style tables in `tests/telex_table.rs` (both spec tables, VNI and free-placement
rows) and the 270 words in old style with an explicit list of differences (R5); unit tests for
`tone_position` with each style in `placement.rs`; a random style in the properties; CLI tests.

**Target Platform**: any (core, CLI).

**Project Type**: library + CLI demo.

**Performance Goals**: < 1 ms per key; one more comparison per render.

**Constraints**: `#![forbid(unsafe_code)]`; no panics; no logging.

**Scale/Scope**: ~60–100 changed lines plus tests; ≤ 8 tasks.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| # | Principle | Gate | Status |
|---|---|---|---|
| I | Platform-agnostic core | Style is plain data in `Config`; rule in `placement.rs` | ✅ |
| II | Test-first | Old-style tables red first | ✅ |
| III | Correct Vietnamese | **Fulfils** "both old and new style selectable" | ✅ |
| IV | Privacy & safety | No I/O, no `unsafe`, no logging | ✅ |
| V | Idiomatic Rust | Enum in `Config`, `match` with guards | ✅ |
| VI | Responsive | Negligible cost | ✅ |
| VII | Spec-driven | Artifacts + journey 009 | ✅ |
| — | Small features first | 2 stories, one rule | ✅ |

**Post-design re-check**: ✅ No violations.

## Project Structure

### Documentation (this feature)

```text
specs/009-old-style-tone/
├── plan.md, research.md, data-model.md, quickstart.md
├── contracts/core-api.md, contracts/cli.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code (changes only)

```text
crates/minuxkey-core/src/
├── placement.rs   # ToneStyle; tone_position(letters, style); rule 4 only in New
├── engine.rs      # Config::tone_style; has-vowel checks via first_vowel_group (R3)
└── lib.rs         # pub use ToneStyle; crate doc example
crates/minuxkey-core/tests/telex_table.rs, properties.rs
crates/minuxkey-cli/src/main.rs, tests/cli.rs   # --tone-style
docs/journey/009-old-style-tone.md, ROADMAP.md, README.md
```

**Structure Decision**: `ToneStyle` lives in `placement.rs`, the module whose rule it selects
(like `InputMethod` in `method.rs`).

## Expectations changed on purpose

None (FR-008).

## Complexity Tracking

None.
