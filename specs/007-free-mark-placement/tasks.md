---
description: "Task list for feature 007 — Free mark placement (Telex)"
---

# Tasks: Free Mark Placement (Telex)

**Input**: Design documents from `specs/007-free-mark-placement/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/core-behavior.md](contracts/core-behavior.md), [quickstart.md](quickstart.md)

**Tests**: REQUIRED (constitution II). Each story's table rows are written red first. Earlier
expectations this feature changes on purpose (plan.md, "Expectations changed on purpose") are
updated in the *test* task of the story that changes them, each with a `// 007:` comment.

**Organization**: Grouped by user story. Budget ≤ 15 tasks.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story from spec.md (US1–US3)

---

## Phase 1: Setup

None.

---

## Phase 2: Foundational (Blocking Prerequisites)

- [X] T001 Refactor `crates/minuxkey-core/src/telex.rs` with **no behavior change**: restructure `mark_key` around a list of candidate targets per [research.md R1](research.md#r1--candidates-then-the-first-one-that-keeps-the-word-vietnamese) and [data-model.md](data-model.md#choosing), but produce only candidate 1 (the letter before the key, or the `uo` pair ending there) for now, with today's apply/cancel/NotMark logic. A candidate is a small private enum or struct (`Single(index, Mark)` / `UoPair(index_u, index_o)`); add a `///` comment on why the list exists (later candidates arrive in T003/T007). All tests MUST pass unchanged (`cargo test --workspace`)

**Checkpoint**: Pure refactor, everything green.

---

## Phase 3: User Story 1 — Horn or breve added after the rest of the word (Priority: P1) 🎯 MVP

**Goal**: `xuaw` → `xưa`, `muaw` → `mưa`, `cuawr` → `cửa`, `dduongw` → `đương`, `boiw` → `bơi`, `nguoiwf` → `người`; `quaw` stays `quă`.

**Independent Test**: The spec's US1 table, followed by a space, with restore on.

- [X] T002 [US1] Add a failing `const FREE_PLACEMENT: &[(&str, &str)]` table and its test loop to `crates/minuxkey-core/tests/telex_table.rs` (restore on, `transform_text`), starting with every US1 row, the US1 acceptance scenarios, and the `w` edge cases: cancel `xuaww` → `xuaw`, uppercase `XUAW` → `XƯA`, no target `bw` → `bw`, `hoaw` → `hoă`, `uiwr` → `ửi`, `quaw` → `quă`. Add unit tests in `crates/minuxkey-core/src/telex.rs` for the `w` candidate order (adjacent first; then the vowel group last to first) and the fallback (`baow`: nothing valid → adjacent). Walk each row through [data-model.md → Walkthrough](data-model.md#walkthrough) first
- [X] T003 [US1] Implement the `w` candidates in `crates/minuxkey-core/src/telex.rs`: after candidate 1, add the `uo` pair and `a`/`o`/`u` of `placement::first_vowel_group(letters)` (last to first), skipping letters already marked differently; pick the first candidate after which `spelling::could_become_valid` holds (applied on a copy of the letters); fall back to candidate 1; cancel when the target already has the mark (uo pair: both). Keep the `qu` rule (the group already skips that `u`). T002 MUST pass with no other regressions

**Checkpoint**: MVP: `xuaw` types `xưa` in the CLI and on the Mac.

---

## Phase 4: User Story 2 — `ơ` alone after `u` when the word ends there (Priority: P1)

**Goal**: `thuowr` → `thuở`, `huow` → `huơ`; `đương`, `được`, `người`, `rượu` unchanged.

**Independent Test**: The spec's US2 table; `hươu` ⌫ → `huơ`.

- [X] T004 [US2] In `crates/minuxkey-core/tests/telex_table.rs`: add the US2 rows, the acceptance scenarios (`huowu` → `hươu`; `dduowng` step by step shows `đươn` after `n`, via an `Engine` preedit test) and `huowu\u{8}` → `huơ` to `FREE_PLACEMENT`; update the expectations changed on purpose (plan.md table: `uow` → `uơ`, `UOW`/`Uow`/`uOW`, and the 004-era stopgap rows `thuowr` → `thuở`, `huow` → `huơ`), each with a `// 007: was "…"` comment. Add unit tests for `normalize_uo_horn` in `crates/minuxkey-core/src/placement.rs` (both directions, and `quơ` untouched). Confirm they fail
- [X] T005 [US2] Implement `pub(crate) fn normalize_uo_horn(letters: &mut [Letter])` in `crates/minuxkey-core/src/placement.rs` per [data-model.md](data-model.md#uơ--ươ-fr-003) (in the vowel group, not after `q`: a horned `o` preceded by `u` gets the `u` horned iff any letter follows the `o`); call it in `crates/minuxkey-core/src/engine.rs` after each letter key and after Backspace, in `Mode::Normal` only. In `crates/minuxkey-core/src/spelling.rs` make `ươ` closed-only again and remove the stopgap comment (FR-008). T004 MUST pass

**Checkpoint**: Both P1 stories done.

---

## Phase 5: User Story 3 — `đ` and the circumflex placed later too (Priority: P2)

**Goal**: `did` → `đi`, `dongd` → `đong`, `tiene` → `tiên`, `tienes` → `tiến`.

**Independent Test**: The spec's US3 table.

- [ ] T006 [US3] Add to `FREE_PLACEMENT` in `crates/minuxkey-core/tests/telex_table.rs`: every US3 row, the acceptance scenarios, `didd` → `did` (cancel), `Did` → `Đi`, `add` → `add` and `odd` → `odd` (still restored: `d` only marks the first letter), and the 004 `ENGLISH_NATURAL` words must still pass (they run in their own test). Add unit tests in `crates/minuxkey-core/src/telex.rs` for the `d` and circumflex candidates. Confirm they fail; then check `FREE_PLACEMENT.len() >= 40` (SC-002)
- [ ] T007 [US3] Implement the `d` candidate (the word's first letter if `d`) and the circumflex candidates (the same vowel in the vowel group, last to first) in `crates/minuxkey-core/src/telex.rs`, with the same validity choice, fallback and cancel as T003. T006 MUST pass; all earlier tables still pass

**Checkpoint**: All three stories work.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [ ] T008 Add `const MARKS_AT_END: &[(&str, &str)]` (≥ 40, SC-003) to `crates/minuxkey-core/tests/telex_table.rs`: common words from the 004 `VIETNAMESE_WORDS` table typed with every mark key after the letters (e.g. `nguoiwf` người, `dduocwj` được, `tienges` tiếng, `vietej` việt, `dongd` đong, `truongwf` trường, `nuocws` nước), restore on. Any failure is a placement bug: fix it in `telex.rs`/`placement.rs`, never the expectation
- [ ] T009 [P] Extend `crates/minuxkey-core/benches/process_key.rs` with end-marked words (`xuaw dduongw nguoiwf thuowr tienes `) and record the per-key time in the journey (SC-006); run `PROPTEST_CASES=10000 cargo test -p minuxkey-core --test properties` (SC-005)
- [ ] T010 [P] Docs: `README.md` "Try it" (free placement: type the `w` anywhere, `xuaw` → `xưa`), `ROADMAP.md` (007 ✅, 008 ⏳), `docs/journey/007-free-mark-placement.md` (tasks, implementation, surprises, Rust concepts used), `docs/journey/README.md` row
- [ ] T011 Run every gate in [quickstart.md](quickstart.md) (fmt, clippy, deny, tests, properties, the demo byte-for-byte), install on the Mac with `scripts/macos/install.sh` and type the demo lines in TextEdit (the maintainer confirms), check off every task, set the spec status to Implemented; then commit, and (with the maintainer's go-ahead) push and open a PR — `ci` must be green

---

## Dependencies & Execution Order

```text
T001 (refactor)
  │
US1: T002 → T003          (w candidates)
  │
US2: T004 → T005          (uơ/ươ; independent of US1 in code, but its tables use w placement)
  │
US3: T006 → T007          (d and circumflex; reuse T003's choice logic)
  │
Polish: T008 → T009 ∥ T010 → T011
```

- T002, T004, T006 and T008 all edit `telex_table.rs`: sequential.
- T003 and T007 both edit `telex.rs`: sequential.

## Parallel Opportunities

| Together | Why safe |
|---|---|
| T009 ∥ T010 | bench vs docs |
| Writing T004's `placement.rs` unit tests while T003 is implemented | different files |

## Implementation Strategy

1. T001 → commit (refactor).
2. **MVP = US1** (T002–T003): `xuaw` → `xưa` → commit.
3. US2 (T004–T005) → commit. US3 (T006–T007) → commit.
4. Polish (T008–T011) → PR.

Suggested commits: `refactor(core): mark_key candidate list` · `feat(core): free placement of w (US1)` ·
`feat(core): uơ vs ươ by what follows (US2)` · `feat(core): free placement of d and circumflex (US3)` ·
`chore: end-mark table, bench, docs for 007`

## Notes

- Total: **11 tasks**.
- Don't add a strict/free setting (roadmap 012) or VNI (008).
