---
description: "Task list for feature 008 — VNI input method"
---

# Tasks: VNI Input Method

**Input**: Design documents from `specs/008-vni-input-method/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/core-api.md](contracts/core-api.md), [contracts/cli.md](contracts/cli.md), [quickstart.md](quickstart.md)

**Tests**: REQUIRED (constitution II). Each story's table rows are written red first. No 001–007
expectation changes (plan.md): if an old test fails, the code is wrong.

**Organization**: Grouped by user story. Budget ≤ 14 tasks.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story from spec.md (US1–US3)

---

## Phase 1: Setup

None.

---

## Phase 2: Foundational (Blocking Prerequisites)

- [X] T001 Refactor with **no behavior change** ([research R2](research.md#r2--one-mark-engine-two-key-tables)): create `crates/minuxkey-core/src/marks.rs` and move `MarkOutcome`, `Target`, `adjacent_target`, `free_targets`, `mark_key_with_tone` (and the `#[cfg(test)] mark_key` helper and their unit tests) out of `crates/minuxkey-core/src/telex.rs`. Introduce `pub(crate) enum MarkAction { Circumflex(Option<char>), HornOrBreve, Horn, Breve, Stroke }` per [data-model.md → Mark actions](data-model.md#mark-actions-marksrs-r2); the candidate functions take a `MarkAction` and a `free_circumflex: bool` instead of a key. `telex.rs` keeps `pub(crate) fn mark_action(key) -> Option<MarkAction>` (`a`/`e`/`o` → `Circumflex(Some(key))`, `w` → `HornOrBreve`, `d` → `Stroke`), `ToneKey`, `tone_key`, `key_for_tone`. Update `crates/minuxkey-core/src/engine.rs` and `lib.rs` (`mod marks;`). `///` comments explain why actions, not keys. `cargo test --workspace` MUST pass unchanged
- [X] T002 Add `pub enum InputMethod { #[default] Telex, Vni }` and `Config::method` ([contracts/core-api.md](contracts/core-api.md)) in a new `crates/minuxkey-core/src/method.rs`, re-exported from `lib.rs`; `method.rs` is the only `match` on `InputMethod`: `is_word_key(key)`, `mark_action(key)`, `tone_key(key)`, `free_circumflex(tone)`, `letter_keys(letter)` and `key_for_tone(tone)`, with only the Telex arms filled and `Vni` arms returning "plain key" for now. Route `crates/minuxkey-core/src/engine.rs` through it (`process_key`'s letter check, `apply_telex` → `apply_key`, `canonical_keys`). Update every `Config { restore }` literal (`crates/minuxkey-core/tests/properties.rs`, `tests/telex_table.rs` `TELEX_ONLY`, `benches/process_key.rs`, the doc example in `engine.rs`) to add `method: InputMethod::Telex` or `..Config::default()`. Document `Config::method` with a doc example. All tests MUST pass unchanged
- [X] T003 [P] Move `VIETNAMESE_WORDS` and `ENGLISH_NATURAL` from `crates/minuxkey-core/tests/telex_table.rs` into `crates/minuxkey-core/tests/common/mod.rs` (`pub const`, `#![allow(dead_code)]` with a comment on why: each test crate uses part of it) and `mod common;` in `telex_table.rs` ([research R7](research.md#r7--test-data-the-270-vietnamese-words-in-vni)). Tests MUST pass unchanged

**Checkpoint**: Pure refactor, everything green; Telex still the only working method.

---

## Phase 3: User Story 1 — Type Vietnamese with VNI digits (Priority: P1) 🎯 MVP

**Goal**: `--method vni`: `tieng61` → `tiếng`, `vie65t` → `việt`, `d9uong7` → `đương`, `a12` → `à`, `toi10` → `toi`; Telex default unchanged.

**Independent Test**: The spec's US1 table, followed by a space, via `transform_text_with(…, Config { method: InputMethod::Vni, ..Config::default() })` and the CLI.

- [X] T004 [US1] Create `crates/minuxkey-core/tests/vni_table.rs` with a `vni(keys)` helper and `const VNI_BASICS: &[(&str, &str)]`: every US1 row, the constitution's `tie6ng1` → `tiếng`, each tone digit on one word (`ma1 ma2 ma3 ma4 ma5`), each mark digit adjacent (`a6 e6 o6 o7 u7 a8 d9`), uppercase (`Mo65t`, `MOT65`, `D9`), tone change and removal (`a12` → `à`, `toi10` → `toi`), Telex keys plain in VNI (`aa ow dd as`), and a test that `transform_text("tieesng")` is still `tiếng` and `transform_text("tieng61")` is `tieng61` in Telex (digits end the word: check the actual 007 output and assert it). Add unit tests in a new `crates/minuxkey-core/src/vni.rs` for its key tables. Add CLI tests in `crates/minuxkey-cli/tests/cli.rs` per [contracts/cli.md](contracts/cli.md): `--method vni`, `--method=vni`, `--method telex`, `--method foo` and `--method` alone → exit 2 + usage on stderr, `--help` lists `--method`. Confirm they fail
- [X] T005 [US1] Implement `crates/minuxkey-core/src/vni.rs` (`mark_action`: `6` → `Circumflex(None)`, `7` → `Horn`, `8` → `Breve`, `9` → `Stroke`; `tone_key`: `1`–`5`, `0` → `Remove`; `digit_for_tone`, `digit_for_mark`) and the `Vni` arms in `crates/minuxkey-core/src/method.rs` (word keys = ASCII letters and digits; `free_circumflex` always `true`, research R4). Implement the new `MarkAction` arms in `crates/minuxkey-core/src/marks.rs` (`Circumflex(None)` any `a`/`e`/`o`; `Horn` without breve; `Breve` only `a`). Make sure tone and mark keys are matched case-insensitively for letters only. T004's core rows MUST pass; all Telex tables still pass
- [X] T006 [US1] Add `--method telex|vni` and `--method=…` to `crates/minuxkey-cli/src/main.rs` ([research R6](research.md#r6----method-in-the-cli-without-a-dependency)): turn the argument loop into `while let Some(arg) = args.next()`, update `USAGE` and the module docs, explain `while let` / `Iterator::next` in a comment. T004's CLI tests MUST pass

**Checkpoint**: MVP: `printf 'tieng61\n' | minuxkey-cli --method vni` prints `tiếng`.

---

## Phase 4: User Story 2 — Marks typed after the rest of the word (Priority: P1)

**Goal**: `viet65` → `việt`, `xua7` → `xưa`, `cua73` → `cửa`, `duong79` → `đương`, `thuo73` → `thuở`, `huo7u` → `hươu`, `quan8` → `quăn`.

**Independent Test**: The spec's US2 table, plus the 270 words of 004 typed in VNI.

- [X] T007 [US2] In `crates/minuxkey-core/tests/vni_table.rs` add `const VNI_FREE: &[(&str, &str)]` (every US2 row, `huo7u⌫` → `huơ`, `xua77` → `xua7` cancel, `toan6` → `toan6` no valid target, `vie5t6` → `việt` (`6` after a tone, R4)) and the SC-002 test: a `vni_keys(word, at_end: bool)` helper that decomposes each expected word of `common::VIETNAMESE_WORDS` into base letters + mark digits + tone digit ([research R7](research.md#r7--test-data-the-270-vietnamese-words-in-vni); one `7` for `ươ` in the at-end pass; tone digit last), run in both passes with restore on, reporting all failures at once as the 004 test does. Confirm what fails
- [X] T008 [US2] Make T007 pass by fixing placement in `crates/minuxkey-core/src/marks.rs` (or `placement.rs`), never the expectation; any rule change MUST keep every Telex table green. Record each fix in the journey

**Checkpoint**: Both P1 stories that type Vietnamese are done.

---

## Phase 5: User Story 3 — Numbers and non-Vietnamese words stay intact (Priority: P1)

**Goal**: `2024`, `mp3`, `h2o2`, `ba0`, `a11` → `a1`, `a66` → `a6`, `d99` → `d9`, `abc1`, `covid19` come out as typed.

**Independent Test**: The spec's US3 table with restore on; `--no-restore` behavior.

- [X] T009 [US3] In `crates/minuxkey-core/tests/vni_table.rs` add `const VNI_LITERAL: &[&str]` (≥ 30, SC-003: years, prices `150000`, versions `v2`, `mp3`, `h2o2`, `covid19`, `abc1`, `ba0`, `x9`, `iphone15`, `win10`, …) asserted unchanged with restore on, a `VNI_CANCEL` table (`a11` → `a1`, `a66` → `a6`, `d99` → `d9`, `a111` → `a11`, `ma22` → `ma2`), a restore-off table (`abc1` → `ábc`), and Backspace rows (`tieng61⌫` → `tiến`, then a word restored after Backspace shows VNI keys: pick a case and walk it through [data-model.md](data-model.md#rebuilt-keys-after-backspace-r5) first). Add an `Engine` preedit test for `h2o2` (`h`, `h2`, `h2o`, `h2o2`). Confirm they fail
- [X] T010 [US3] In `crates/minuxkey-core/src/engine.rs`: a digit added as a plain character makes the word literal (`Mode::Cancelled`; update the `Mode` doc comment, R3); `canonical_keys` uses `method.letter_keys` and `method.key_for_tone` so VNI rebuilds `o7`, `d9`, `1`–`5` (R5; move `Letter::keys`' Telex table into `telex.rs` if that reads better). T009 MUST pass; all tables still pass

**Checkpoint**: All three stories work.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [X] T011 [P] `crates/minuxkey-core/tests/properties.rs`: give `never_panics`, `output_is_nfc` and the one-tone-per-word property a random method; add "ASCII text without digits is unchanged in VNI" (`[a-zA-Z .,]{0,32}`, restore on or off). `crates/minuxkey-core/benches/process_key.rs`: a VNI line (`tieng61 vie65t nguoi72 d9uong7 thuo73 `). Run `PROPTEST_CASES=10000 cargo test -p minuxkey-core --test properties` and the bench; record the per-key time (SC-004, SC-005)
- [ ] T012 [P] Docs: `README.md` "Try it" (`--method vni` with an example), `ROADMAP.md` (008 ✅, 009 ⏳), `crates/minuxkey-core/src/lib.rs` crate docs (a VNI doctest), `docs/journey/008-vni-input-method.md` (tasks, implementation, surprises, Rust concepts: enum dispatch vs trait objects, `#[default]` on an enum variant, `while let` with `Iterator::next`, shared integration-test modules `tests/common/mod.rs`), `docs/journey/README.md` row
- [ ] T013 Run every gate in [quickstart.md](quickstart.md) (fmt, clippy, deny, tests, properties, the demo byte-for-byte, `--method foo` exit 2), install on the Mac with `scripts/macos/install.sh` and confirm Telex still works (the maintainer confirms), check off every task, set the spec status to Implemented; rebase on main once PR #9 is merged; commit, and (with the maintainer's go-ahead) push and open a PR — `ci` must be green

---

## Dependencies & Execution Order

```text
T001 (marks.rs) → T002 (InputMethod)      T003 [P] (tests/common)
  │
US1: T004 → T005 → T006   (VNI keys, CLI)
  │
US2: T007 → T008          (free placement in VNI; needs T003 for the word list)
  │
US3: T009 → T010          (literal digits, Backspace keys)
  │
Polish: T011 ∥ T012 → T013
```

- T004, T007 and T009 all edit `vni_table.rs`: sequential.
- T001, T005 and T008 edit `marks.rs`: sequential.
- T003 only touches test files and can run alongside T001/T002.

## Parallel Opportunities

| Together | Why safe |
|---|---|
| T003 ∥ T001–T002 | test-only file moves vs `src/` |
| T011 ∥ T012 | properties/bench vs docs |
| CLI tests in T004 ∥ core rows in T004 | different crates |

## Implementation Strategy

1. T001–T003 → commit (refactor: marks.rs, InputMethod, shared test data).
2. **MVP = US1** (T004–T006): VNI in the CLI → commit.
3. US2 (T007–T008) → commit. US3 (T009–T010) → commit.
4. Polish (T011–T013) → PR.

Suggested commits: `refactor(core): mark actions and InputMethod` · `feat: VNI input method in core and CLI (US1)` ·
`feat(core): VNI free placement and word table (US2)` · `feat(core): VNI digits stay digits (US3)` ·
`chore: properties, bench, docs for 008`

## Notes

- Total: **13 tasks**.
- Don't add method choice to the macOS input method or a settings file (roadmap 012).
