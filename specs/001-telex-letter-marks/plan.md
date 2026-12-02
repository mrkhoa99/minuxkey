# Implementation Plan: Telex Letter Marks

**Branch**: `001-telex-letter-marks` | **Date**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/001-telex-letter-marks/spec.md`

## Summary

Turn Telex key pairs (`aa aw ee oo ow uw dd`, plus `uo`+`w` → `ươ`) into Vietnamese letters,
one keystroke at a time, preserving the case of the first key. This creates the project's Cargo
workspace and two crates:

- `minuxkey-core`: a pure, dependency-free library. Its `Engine` takes one `char` at a time and
  keeps the word in progress as a list of structured letters (base letter + case + optional
  mark). The visible word is rendered from that list. Storing structure instead of final
  characters is what lets later features (tones 002, backspace 003, restore 004, free placement
  007) be added without a rewrite.
- `minuxkey-cli`: a small binary that reads lines from stdin and prints the transformed text.

## Technical Context

**Language/Version**: Rust stable, edition 2024. MSRV 1.85, the first release with edition 2024.
`rust-toolchain.toml` pins the `stable` channel with `rustfmt` and `clippy`.

**Primary Dependencies**: none at runtime, for both core and CLI (std only). Dev-only:
`proptest` (property tests, SC-003), `unicode-normalization` (NFC check in tests, FR-006),
`criterion` (benchmark, SC-004 / constitution VI).

**Storage**: N/A. Nothing is persisted (FR-009).

**Testing**: `cargo test --workspace`. Table-driven unit tests in core, property tests in
`crates/minuxkey-core/tests/`, a CLI end-to-end test that runs the built binary.

**Target Platform**: any OS with a Rust toolchain (macOS, Windows, Linux). No OS APIs are used.

**Project Type**: library + CLI (Cargo workspace).

**Performance Goals**: < 1 ms p99 per key in `Engine::process_key`. The expected cost is
microseconds, since a word holds fewer than about 10 letters.

**Constraints**: core is `#![forbid(unsafe_code)]`, never panics on any `char`, and does no
I/O or logging.

**Scale/Scope**: about 300–500 lines of Rust plus tests. ≤ 15 tasks (constitution: small features first).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| # | Principle | Gate | Status |
|---|---|---|---|
| I | Platform-agnostic core | All Telex rules in `minuxkey-core`; core has no OS/file/network/clock deps; CLI only does I/O | ✅ |
| II | Test-first | Table tests (≥ 50 cases, SC-001) and property tests written before engine code; tasks must order tests first | ✅ |
| III | Correct Vietnamese, Unicode | Output is precomposed NFC (FR-006), checked with `is_nfc` in tests; non-Vietnamese restore deferred to 004 per roadmap | ⚠ deferred, see Complexity Tracking |
| IV | Privacy & safety | No logging or persistence of input; `#![forbid(unsafe_code)]` in core and CLI; deps are dev-only and audited by `cargo deny` | ✅ |
| V | Idiomatic, learnable Rust | `fmt` + `clippy -D warnings`; enums + `match`, no macros or generics beyond std; `///` docs on public items; no `unwrap` on input paths | ✅ |
| VI | Responsive | Criterion benchmark `process_key` < 1 ms | ✅ |
| VII | Spec-driven & transparent | Artifacts in `specs/001-…`; journey entry 001 updated each phase | ✅ |
| — | Small features first | 3 user stories, ≤ 15 tasks expected | ✅ |
| — | CI on 3 OSes | CI is a separate roadmap item; until then `fmt`/`clippy`/`test`/`deny` run locally (quickstart) | ⚠ deferred, see Complexity Tracking |

**Post-design re-check (after Phase 1)**: ✅ All gates still pass. The data model keeps rules in
core, and the API contract exposes no OS types.

## Project Structure

### Documentation (this feature)

```text
specs/001-telex-letter-marks/
├── plan.md              # This file
├── research.md          # Phase 0: decisions + Rust concepts
├── data-model.md        # Phase 1: Letter, Mark, Engine state
├── quickstart.md        # Phase 1: how to validate the feature
├── contracts/
│   ├── core-api.md      # Public Rust API of minuxkey-core
│   └── cli.md           # Behavior of the minuxkey-cli binary
├── checklists/requirements.md
└── tasks.md             # Created by /speckit-tasks
```

### Source Code (repository root)

```text
Cargo.toml                    # [workspace] members, shared lints and package metadata
rust-toolchain.toml           # channel = "stable", components = rustfmt, clippy
clippy.toml                   # allow-unwrap-in-tests, allow-expect-in-tests
deny.toml                     # cargo-deny: licenses (MIT/Apache-2.0 compatible), advisories
LICENSE-MIT, LICENSE-APACHE

crates/
├── minuxkey-core/
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs            # crate docs, #![forbid(unsafe_code)], pub use
│   │   ├── letter.rs         # Mark, Letter, rendering to char (lookup table)
│   │   ├── telex.rs          # Telex rules: (letter(s), key) -> new mark(s)
│   │   └── engine.rs         # Engine: process_key, preedit, reset; transform_* helpers
│   ├── tests/
│   │   ├── telex_table.rs    # ≥ 50 table-driven cases (stories 1 & 2, edge cases)
│   │   └── properties.rs     # proptest: never panics, output is NFC, ASCII passthrough
│   └── benches/
│       └── process_key.rs    # criterion
└── minuxkey-cli/
    ├── Cargo.toml            # [[bin]] name = "minuxkey-cli"
    ├── src/main.rs           # stdin lines -> transform_text -> stdout
    └── tests/cli.rs          # runs the binary with piped input
```

**Structure Decision**: A Cargo workspace under `crates/`, as the constitution's Technology
Constraints require. Platform frontend crates will be added next to these in features 005, 011 and 012.
Unit tests for private helpers stay in `#[cfg(test)] mod tests` blocks inside each source file.
Behavior tests go in `tests/` so they can only use the public API (contract).

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| Principle III: non-Vietnamese words are not restored (`book` → `bôk`) | Keeps 001 to letter marks only; restore needs syllable validation, which is roadmap feature 004 | Building restore now would need Vietnamese spelling rules and roughly triple the scope. The engine data model already reserves space for raw keys (data-model.md, Engine), so 004 adds it without a rewrite. 001 is a CLI demo, not an installed IME, so no user's text is affected |
| CI on Windows/macOS/Linux not set up in this feature | Keeps 001 small; CI is its own roadmap item | Adding CI now would roughly double the scope of the first feature. The local quickstart runs the same checks |
