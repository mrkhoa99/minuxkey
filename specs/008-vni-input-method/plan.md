# Implementation Plan: VNI Input Method

**Branch**: `008-vni-input-method` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/008-vni-input-method/spec.md`

## Summary

A second input method in `minuxkey-core`, chosen with `Config::method`, plus `--method` in the
CLI. The macOS frontend is unchanged (Telex).

1. **Refactor first (no behavior change)**: move 007's mark machinery from `telex.rs` into a new
   `marks.rs`, driven by a *mark action* (`Circumflex`, `HornOrBreve`, `Horn`, `Breve`,
   `Stroke`) instead of a key (research R2). `telex.rs` keeps only Telex key → action/tone tables.
2. **`InputMethod { Telex, Vni }`** in `Config` (R1); the engine asks the method whether a key
   belongs to the word, what mark/tone it means, and which keys rebuild a letter after Backspace
   (R5).
3. **`vni.rs`**: `1`–`5` tones, `0` remove, `6`/`7`/`8`/`9` marks; `6` reaches back even after a
   tone (R4).
4. **Digits in VNI words** (R3): a digit that can't apply is typed as itself and the word becomes
   literal (today's `Mode::Cancelled`).
5. **CLI** `--method telex|vni` (R6).

## Technical Context

**Language/Version**: Rust stable, edition 2024, MSRV 1.85. Unchanged.

**Primary Dependencies**: none new (no `clap`, R6).

**Storage**: N/A.

**Testing**: new `tests/vni_table.rs` (US1–US3 tables, ≥ 30 literal inputs, the 270 words of 004
in two VNI passes generated from the expected words, R7); `tests/common/mod.rs` shares the word
lists with `telex_table.rs`. Properties gain a random method; a new property: text with no digits
is unchanged in VNI. Unit tests in `vni.rs` and `marks.rs`. CLI tests for `--method`.

**Target Platform**: any (core, CLI).

**Project Type**: library (engine) + CLI demo.

**Performance Goals**: < 1 ms per key; VNI does the same work per key as Telex. Bench gains a VNI line.

**Constraints**: `#![forbid(unsafe_code)]`; no panics; no logging; no new dependency.

**Scale/Scope**: ~250–350 changed lines plus tests; ≤ 14 tasks.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| # | Principle | Gate | Status |
|---|---|---|---|
| I | Platform-agnostic core | VNI rules only in `minuxkey-core`; method passed in as plain data (`Config`) | ✅ |
| II | Test-first | VNI tables written red first; constitution's own example `tie6ng1` → `tiếng` is a row | ✅ |
| III | Correct Vietnamese | Same placement, spelling and restore rules as Telex | ✅ |
| IV | Privacy & safety | No I/O, no `unsafe`, no logging, no new dependency | ✅ |
| V | Idiomatic Rust | Enum dispatch, shared test module; concepts in journey 008 | ✅ |
| VI | Responsive | Bench line for VNI | ✅ |
| VII | Spec-driven | Artifacts in `specs/008-…`; journey 008 | ✅ |
| — | CI on 3 OSes | Enforced by `ci` (006) | ✅ |
| — | Small features first | 3 stories, macOS untouched, settings deferred to 010 | ✅ |

**Post-design re-check**: ✅ No violations. Complexity Tracking empty.

## Project Structure

### Documentation (this feature)

```text
specs/008-vni-input-method/
├── plan.md, research.md, data-model.md, quickstart.md
├── contracts/core-api.md, contracts/cli.md
├── checklists/requirements.md
└── tasks.md                     # /speckit-tasks
```

### Source Code (changes only)

```text
crates/minuxkey-core/
├── src/
│   ├── lib.rs          # pub use InputMethod; mod marks, method, vni
│   ├── method.rs       # NEW: InputMethod + dispatch (word key, mark action, tone key, letter keys)
│   ├── marks.rs        # NEW: Target, MarkOutcome, MarkAction, candidates, choice (from telex.rs)
│   ├── telex.rs        # Telex keys → MarkAction / ToneKey; key_for_tone
│   ├── vni.rs          # NEW: VNI digits → MarkAction / ToneKey; digit_for_tone/mark
│   ├── letter.rs       # Letter::keys takes the method's mark keys (or moves to method.rs)
│   └── engine.rs       # Config::method; digits as word keys in VNI; literal digit; canonical keys
├── tests/common/mod.rs # NEW: VIETNAMESE_WORDS, ENGLISH_NATURAL (moved)
├── tests/telex_table.rs  # uses common; Config literals gain `method`
├── tests/vni_table.rs    # NEW
├── tests/properties.rs   # random method; VNI no-digit property
└── benches/process_key.rs
crates/minuxkey-cli/src/main.rs  # --method
docs/journey/008-vni-input-method.md, ROADMAP.md, README.md
```

**Structure Decision**: placement is shared (`marks.rs`, `placement.rs`, `spelling.rs`); each
method is a small key table (`telex.rs`, `vni.rs`); `method.rs` is the one place that matches on
`InputMethod`.

## Expectations changed on purpose

None. Every 001–007 expectation stays (FR-011). The only edits to existing tests are mechanical:
`Config { restore }` literals gain `method: InputMethod::Telex`, and the word lists move to
`tests/common/mod.rs`.

## Complexity Tracking

None.
