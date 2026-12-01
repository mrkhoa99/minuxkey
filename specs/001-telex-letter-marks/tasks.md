---
description: "Task list for feature 001 — Telex letter marks"
---

# Tasks: Telex Letter Marks

**Input**: Design documents from `specs/001-telex-letter-marks/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: REQUIRED. Constitution principle II (Test-First, NON-NEGOTIABLE) applies to
`minuxkey-core`. In every story, the test task comes first. Behavior tests (table and CLI
tests) MUST fail before the implementation task starts. Guard tests (properties/invariants,
marked *guard*) may already pass and protect against regressions.

**Organization**: Tasks are grouped by user story so each story can be implemented and tested on its own.
Budget: ≤ 15 tasks (constitution: small features first).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story from spec.md (US1, US2, US3)

## Path Conventions

Cargo workspace (see plan.md → Project Structure): `crates/minuxkey-core/`, `crates/minuxkey-cli/`.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Create the workspace and toolchain so `cargo build` works.

- [X] T001 Create workspace root files: `Cargo.toml` (`[workspace]` with `members = ["crates/*"]`, `resolver = "3"`; `[workspace.package]` with `edition = "2024"`, `rust-version = "1.85"`, `license = "MIT OR Apache-2.0"`, no `repository` until the GitHub repo exists; `[workspace.lints.rust]` `unsafe_code = "forbid"`, `missing_docs = "warn"`; `[workspace.lints.clippy]` `unwrap_used = "warn"`, `expect_used = "warn"`), `rust-toolchain.toml` (`channel = "stable"`, `components = ["rustfmt", "clippy"]`), `clippy.toml` (`allow-unwrap-in-tests = true`, `allow-expect-in-tests = true`, so tests may use `unwrap` while production code may not, per constitution V), `LICENSE-MIT`, `LICENSE-APACHE` (holder: "MinuxKey contributors")
- [X] T002 [P] Create the `minuxkey-core` crate: `crates/minuxkey-core/Cargo.toml` (inherits workspace package fields and `[lints] workspace = true`; no `[dependencies]`; `[dev-dependencies]` added by the tasks that first use them with `cargo add --dev`, so the latest versions are picked: `proptest` and `unicode-normalization` in T007, `criterion` and `[[bench]] name = "process_key"`, `harness = false` in T013. A `[[bench]]` entry without its file would break the build) and `crates/minuxkey-core/src/lib.rs` (crate `//!` docs describing the engine and the privacy guarantee, `#![forbid(unsafe_code)]`, private `mod letter; mod telex; mod engine;`, `pub use engine::{Engine, KeyOutcome, transform_text};`). Empty module files `letter.rs`, `telex.rs`, `engine.rs`
- [X] T003 [P] Create `deny.toml` allowing licenses MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, BSD-2-Clause, BSD-3-Clause, ISC, Unicode-3.0, Unicode-DFS-2016, Zlib; deny yanked crates and vulnerability advisories; deny unknown registries and git sources

**Checkpoint**: `cargo build --workspace` succeeds.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The letter model and an engine that passes keys through, with no Telex rules yet. Every story builds on these.

- [X] T004 Implement `Mark` and `Letter` in `crates/minuxkey-core/src/letter.rs` per [data-model.md](data-model.md). Write a `#[cfg(test)] mod tests` block **first**: each of the 7 (base, mark) pairs renders lower and upper (`â Â ă Ă ê Ê ô Ô ơ Ơ ư Ư đ Đ`), `Mark::None` renders the plain letter in both cases, and an invalid pair (e.g. `b` + `Horn`) renders the plain base. Then implement `Letter::to_char` with an exhaustive `match` on `(base, mark)` plus `char::to_uppercase().next()` when `upper` (handle the `Option` without `unwrap`). Add `///` docs explaining why letters are stored structurally (research R1)
- [X] T005 Implement the pass-through `Engine` in `crates/minuxkey-core/src/engine.rs` per [contracts/core-api.md](contracts/core-api.md): `KeyOutcome`, `Engine { letters: Vec<Letter> }` (derive `Debug, Default, Clone`), `new`, `process_key` (ASCII alphabetic → push `Letter { base: lowercase, upper, mark: None }` and return `Composing`; any other `char` → return `WordEnded { word: preedit, key }` and clear), `preedit`, `reset`, `transform_text`. Write unit tests **first**: `"abc"` → `"abc"`, `"Hello, world!"` unchanged, the empty string, a non-ASCII input such as `"é1 ñ"` unchanged, `preedit()` after each key, `reset()` clears the word, and a non-letter on an empty word returns `WordEnded { word: "", .. }`

**Checkpoint**: `cargo test -p minuxkey-core` passes. The engine echoes its input.

---

## Phase 3: User Story 1 — Type Vietnamese letters with Telex key pairs (Priority: P1) 🎯 MVP

**Goal**: Lowercase `aa aw ee oo ow uw dd` and `uo`+`w` produce `â ă ê ô ơ ư đ` and `ươ`, updated after every key.

**Independent Test**: `cargo test -p minuxkey-core --test telex_table` passes for all lowercase cases, e.g. `ddaau → đâu`, `bowi → bơi`, `dduowng → đương`.

- [X] T006 [P] [US1] Write the failing lowercase table test in `crates/minuxkey-core/tests/telex_table.rs`: `const LOWERCASE: &[(&str, &str)]` with ≥ 30 cases. Include every acceptance scenario of US1 (`dd`, `bowi`, `chaan`, `teen`, `cawn`, `hooc`, `tuw`); each pair at the start, middle and end of a word; `dduowng → đương`, `nguowi → ngươi`, `uow → ươ`; and the edge cases `ae, dw, ew, iw → unchanged`, `w → w`, `aaa → âa`, `ddd → đd`, `aww → ăw`, `book → bôk`, tone keys stay letters (`hocj → hocj`), multi-word `ddi hocj → đi hocj`. Loop over the cases with `assert_eq!(transform_text(input), expected, "input: {input:?}")`. Add an engine test checking `preedit()` after each key of `"dduowng"` (`d, đ, đu, đuo, đươ, đươn, đương`)
- [X] T007 [P] [US1] *Guard test, expected to pass already against the pass-through engine from T005 and to stay green through T008.* Write the property tests in `crates/minuxkey-core/tests/properties.rs` with `proptest!`: (a) for any `String` of ≤ 32 chars from any Unicode range, `transform_text` does not panic; (a2) for NFC input without combining marks, `is_nfc(&output)` holds (refined during implementation: passed-through combining marks can legitimately break NFC, e.g. `ơ` + U+0309); (b) for strings drawn from `[bcfghijklmnpqrstvxyz0-9 .,]{0,32}` (no mark keys), output == input; (c) output contains no characters outside the input's characters ∪ `âăêôơưđÂĂÊÔƠƯĐ`
- [X] T008 [US1] Implement the Telex rules in `crates/minuxkey-core/src/telex.rs` as `pub(crate) fn apply_mark_key(letters: &mut [Letter], key: char) -> bool`, following the ordered rule table in [data-model.md](data-model.md#rule-telex-adjacent-only--clarification-q1--b). Use slice patterns (`[.., u, o]`, `[.., prev]`) and only modify letters whose `mark` is `Mark::None`. Call it from `Engine::process_key` before pushing a plain letter. Add a short comment for Rust newcomers on how `&mut [Letter]` borrows the engine's `Vec`. T006 and T007 MUST pass

**Checkpoint**: US1 complete. The engine handles lowercase Telex letter marks. This is the MVP.

---

## Phase 4: User Story 2 — Uppercase and mixed case (Priority: P2)

**Goal**: The case of the first key in a pair wins (`Dd → Đ`, `aA → â`). In `uow`, each vowel keeps its own case.

**Independent Test**: `cargo test -p minuxkey-core --test telex_table` passes the `MIXED_CASE` table.

- [ ] T009 [US2] Add a failing `const MIXED_CASE: &[(&str, &str)]` table (≥ 20 cases) and its test loop to `crates/minuxkey-core/tests/telex_table.rs`: `DD → Đ`, `Dd → Đ`, `dD → đ`, `AA → Â`, `Aa → Â`, `aA → â`, `AW → Ă`, `aW → ă`, `EE → Ê`, `OO → Ô`, `OW → Ơ`, `Ow → Ơ`, `UW → Ư`, `UOW → ƯƠ`, `Uow → Ươ`, `uOW → ưƠ`, `CHAAN → CHÂN`, `DDaau → Đâu`, `Ddi Hocj → Đi Hocj`, `BOOK → BÔK`. The combined total with T006 MUST be ≥ 50 (SC-001)
- [ ] T010 [US2] Make the rules in `crates/minuxkey-core/src/telex.rs` case-insensitive: compare with `key.to_ascii_lowercase()` against `letter.base`, and never change the `upper` field of an existing letter (the first key's case wins, FR-003). T009 MUST pass with no regressions in T006–T008

**Checkpoint**: US1 + US2 complete. All ≥ 50 table cases pass.

---

## Phase 5: User Story 3 — Try it from a command-line demo (Priority: P3)

**Goal**: `minuxkey-cli` turns stdin lines into Vietnamese on stdout, interactively or piped.

**Independent Test**: `printf 'ddaau\nCHAAN\nddi hocj\nnguowif\n' | cargo run -q -p minuxkey-cli` prints `đâu`, `CHÂN`, `đi hocj`, `ngươif`.

- [ ] T011 [US3] Create `crates/minuxkey-cli/Cargo.toml` (inherits workspace fields and lints; `[dependencies] minuxkey-core = { path = "../minuxkey-core" }`; `[[bin]] name = "minuxkey-cli"`) and write the failing end-to-end test `crates/minuxkey-cli/tests/cli.rs`. It spawns `env!("CARGO_BIN_EXE_minuxkey-cli")` with piped stdin, writes the input from [contracts/cli.md](contracts/cli.md#examples), and asserts the exact stdout, exit code 0, and empty stderr. Also cover empty input (exit 0, no output)
- [ ] T012 [US3] Implement `crates/minuxkey-cli/src/main.rs` per [contracts/cli.md](contracts/cli.md): `fn main() -> ExitCode`, a `run() -> io::Result<()>` that loops `stdin().lock().lines()` and writes `transform_text(&line)` plus `\n` to a `BufWriter` on locked stdout, then flushes. Treat `ErrorKind::BrokenPipe` as success; print other errors to stderr and return `ExitCode::FAILURE`. Never log input. Add `//!` docs with usage. T011 MUST pass

**Checkpoint**: All three user stories work. The demo runs.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [ ] T013 [P] Add the criterion benchmark `crates/minuxkey-core/benches/process_key.rs`. Start with a `//!` crate doc comment, since the workspace `missing_docs` lint applies to bench crates. Then feed each key of a set of words (`dduowng`, `nguowif`, `chaan`, `CHAAN`, `book`) plus a trailing space through `Engine::process_key`, using `std::hint::black_box`. Record the measured per-key time in the journey entry (SC-004: < 1 ms)
- [ ] T014 [P] Update the docs: add a "Try it" section to `README.md` (install Rust, `cargo run -p minuxkey-cli`, example), set 001 to ✅ in `ROADMAP.md`, and add a "Step 3/4 — tasks & implement" section to `docs/journey/001-telex-letter-marks.md` listing the Rust concepts actually used and anything surprising
- [ ] T015 Run every gate in [quickstart.md](quickstart.md) and fix all findings: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check`, `cargo test --workspace`, `PROPTEST_CASES=10000 cargo test -p minuxkey-core --test properties`, and the manual demo session. Check off each task in this file

---

## Dependencies & Execution Order

### Phase Dependencies

```text
Setup (T001 → T002, T003)
   ↓
Foundational (T004 → T005)
   ↓
US1 (T006, T007 → T008)  ──►  US2 (T009 → T010)
   │
   └──────────────────────────►  US3 (T011 → T012)
                                      ↓
                        Polish (T013, T014 → T015)
```

- **US1** depends on Foundational only.
- **US2** depends on US1 because it extends the same rule function in `telex.rs`.
- **US3** depends on Foundational only, since the CLI just calls `transform_text`. It *can* start right after T005, but it only shows Vietnamese output once T008 is done.
- **T015** runs last.

### Within each story

Test task → confirm it **fails** (`cargo test`) → implementation task → confirm it passes → commit.

## Parallel Opportunities

| Together | Why safe |
|---|---|
| T002 ∥ T003 | Different files, both only need T001 |
| T006 ∥ T007 | Different test files, both only need T005 |
| US3 (T011–T012) ∥ US1/US2 | Separate crate, depends only on the public API |
| T013 ∥ T014 | Bench file vs docs |

### Parallel Example: User Story 1

```text
Task: "T006 Write failing lowercase table tests in crates/minuxkey-core/tests/telex_table.rs"
Task: "T007 Write property tests in crates/minuxkey-core/tests/properties.rs"
# then
Task: "T008 Implement apply_mark_key in crates/minuxkey-core/src/telex.rs"
```

## Implementation Strategy

### MVP first (User Story 1)

1. T001–T005: workspace, letter model, pass-through engine.
2. T006–T008: lowercase Telex. **Stop and validate**: `cargo test` is green, and `transform_text("ddaau") == "đâu"`.
3. Commit. This is a meaningful, demo-able checkpoint for the journey log.

### Incremental delivery

1. + US2 (T009–T010) → capitals work → commit.
2. + US3 (T011–T012) → anyone can try it from the terminal → commit.
3. Polish (T013–T015) → benchmark, docs, all gates green → open the PR for `001-telex-letter-marks`.

### Suggested commits (Conventional Commits)

`chore: set up cargo workspace` (T001–T003) · `feat(core): letter model and pass-through engine` (T004–T005) ·
`feat(core): telex letter marks` (T006–T008) · `feat(core): case handling` (T009–T010) ·
`feat(cli): line-based demo` (T011–T012) · `chore: bench, docs, gates` (T013–T015)

## Notes

- Total: **15 tasks**, within the constitution's small-feature budget.
- Do not add tone, backspace, restore, or free-placement behavior here. Those are roadmap features 002, 003, 004 and 004b.
- When a Rust concept is new (borrowing, slice patterns, `Option` handling, `ExitCode`), add a one-line explanation in a comment and in the journey entry.
