---
description: "Task list for feature 003 — Backspace & cancel"
---

# Tasks: Backspace & Cancel

**Input**: Design documents from `specs/003-backspace-cancel/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: REQUIRED (constitution II). Behavior tables MUST fail before their implementation task.
The **superseded 001/002 expectations** (spec: "Expectations replaced on purpose") are updated in
the *test* task of the story that changes them, each with a `// 003:` comment, so they fail red
together with the new table. Guard tests may already pass.

**Organization**: Grouped by user story. Budget ≤ 15 tasks.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story from spec.md (US1–US4)

---

## Phase 1: Setup

None. The workspace and tools exist.

---

## Phase 2: Foundational (Blocking Prerequisites)

- [X] T001 Refactor in `crates/minuxkey-core/src/telex.rs`, with **no behavior change**: replace `pub(crate) fn apply_mark_key(letters: &mut [Letter], key: char) -> bool` with `pub(crate) fn mark_key(letters: &mut [Letter], key: char) -> MarkOutcome` and `pub(crate) enum MarkOutcome { Applied, NotMark }` (derive `Debug, Clone, Copy, PartialEq, Eq`), per [research.md R1](research.md#r1--one-function-for-apply-or-cancel-a-mark). Each rule first computes the mark the key *would* produce, then applies it if the letter is unmarked. Update the 3 call sites: `engine.rs` (`if telex::mark_key(...) == MarkOutcome::Applied`), the test helper `word()` in `placement.rs`, and the unit tests in `telex.rs` (`assert_eq!(mark_key(..), MarkOutcome::Applied)` etc.). Add a `///` comment explaining why an enum beats a `bool` here. All existing tests MUST pass unchanged (`cargo test --workspace`)

**Checkpoint**: Pure refactor, everything green.

---

## Phase 3: User Story 1 — Cancel a mark or tone by pressing its key again (Priority: P1) 🎯 MVP

**Goal**: `aaa → aa`, `ddd → dd`, `aww → aw`, `uoww → uow`, `ass → as`, `tieengss → tiêngs`.

**Independent Test**: The `CANCEL` table passes, and so do the 11 updated 001/002 expectations.

- [X] T002 [US1] In `crates/minuxkey-core/tests/telex_table.rs`: (a) add a failing `const CANCEL: &[(&str, &str)]` table (≥ 20 cases) and its test loop. Include every row of the spec's US1 table (`aaa aa`, `eee ee`, `ooo oo`, `ddd dd`, `aww aw`, `oww ow`, `uww uw`, `uoww uow`, `uwoww uow` (spec edge case: both horns cancelled), `ass as`, `aff af`, `arr ar`, `axx ax`, `ajj aj`), the US1 acceptance scenarios (`tieengss tiêngs`), uppercase (`AAA AA`, `DDD DD`, `ASS AS`, `Ass As`), and edge cases (`aba aba`: not adjacent, nothing to cancel; `z` is not a cancel key: `baz baz`, `bazz bazz`; `aaw âw`: a different mark is `NotMark`). (b) Update the 11 superseded expectations in the existing tables, each with a `// 003: was "…" (interim behavior until cancel existed)` comment: `LOWERCASE` `aaa aa`, `eee ee`, `ooo oo`, `ddd dd`, `aww aw`; `MIXED_CASE` `AAA AA`, `DDD DD`; `CHANGE_REMOVE` `ass as`, `baff baf`, `vieetjj viêtj`; `TONE_CASE` `ASS AS`. Confirm with `cargo test` that both the new table and the updated rows fail
- [X] T003 [US1] Implement cancel. In `crates/minuxkey-core/src/telex.rs`, add `MarkOutcome::Cancelled`. Write unit tests first: `a`+`a`→Applied, then `a`→Cancelled with the letter back to `Mark::None`; `uo`+`w` twice → both letters back to `None`; `â`+`w` → NotMark. Replace the old test `already_marked_letter_is_not_marked_again` with a `// 003:` comment. Then implement "already this mark → clear it → `Cancelled`" for every rule in the [data-model mark-rules table](data-model.md#mark-rules-both-directions). In `crates/minuxkey-core/src/engine.rs`, on `Cancelled` push the key as a plain `Letter`. In the tone `match`, the arm for `Set(t)` with `t == self.tone` becomes: `self.tone = Tone::None` and push the key (replacing 002 Q1). Literal mode is **not** part of this task (US2, T005). T002 MUST pass with no other regressions

**Checkpoint**: Cancel works. English words still flip back on a third key (`asss` → `ás`) until US2.

---

## Phase 4: User Story 2 — A cancelled mark or tone stays cancelled (Priority: P1)

**Goal**: After any cancel, the word is literal (clarification Q1): `asss → ass`, `assf → asf`, `adddress → address`.

**Independent Test**: The `LITERAL` and `ENGLISH` tables pass.

- [X] T004 [US2] Add two failing tables to `crates/minuxkey-core/tests/telex_table.rs`. `LITERAL` (≥ 10 cases): `asss ass`, `aaaa aaa`, `dddd ddd`, `assf asf`, `aasa áa` (tone from before the cancel is kept), `tieengsss tiêngss`, `uowwa uowa`, `ASSS ASS`, `ddddd dddd`, `assaa asaa` (keys `a s s` give `as`; then literal, so no `â` from `aa`). `ENGLISH` (SC-002): `classs class`, `bosss boss`, `passs pass`, `offf off`, `boook book`, `asssess assess`, `successs success`, `adddress address`, `cofffee coffee`. Walk every entry through [data-model.md](data-model.md) by hand first
- [X] T005 [US2] Add `literal: bool` to `Engine` in `crates/minuxkey-core/src/engine.rs`. Set it on every cancel (mark `Cancelled` and the tone-cancel arm). At the top of the letter-key path, `if self.literal { push plain letter; return Composing }`. Clear it in `reset()`, which already runs on word end. Add a comment linking clarification Q1. T004 MUST pass

**Checkpoint**: English words can be typed with cancels.

---

## Phase 5: User Story 3 — Backspace edits the word in progress (Priority: P1)

**Goal**: `việt⌫ → việ`, `hoà⌫ → hò`, `bá⌫ → b`; on an empty word, Backspace passes through.

**Independent Test**: The `BACKSPACE` table passes; `process_key(BACKSPACE)` on a new engine returns `WordEnded { word: "", key: BACKSPACE }`.

- [X] T006 [US3] Add a failing `const BACKSPACE_CASES: &[(&str, &str)]` table (≥ 12 cases) to `crates/minuxkey-core/tests/telex_table.rs`, writing Backspace as `\u{8}` in the Rust string literals: `vieetj\u{8} việ`, `hoaf\u{8} hò`, `bas\u{8} b`, `bas\u{8}a ba`, `dd\u{8}` → `""`, `dduowc\u{8}\u{8} đư`, `tuaafn\u{8} tuầ`, `ass\u{8} a`, `ass\u{8}s as` (still literal), `ass\u{8}\u{8}as á` (emptied → fresh), `VIEETJ\u{8} VIỆ`, `ab\u{8}\u{8}\u{8}` → `"\u{8}"` (third Backspace on an empty word passes through), `ba \u{8}` → `"ba \u{8}"` (Backspace after a committed word passes through). Also add an engine test (same file, using `minuxkey_core::{Engine, KeyOutcome, BACKSPACE}`) that a new engine returns `WordEnded { word: String::new(), key: BACKSPACE }`. It fails to compile until `BACKSPACE` exists; that counts as red
- [X] T007 [US3] In `crates/minuxkey-core/src/engine.rs`, add `pub const BACKSPACE: char = '\u{8}';` with `///` docs (what frontends map to it), and re-export it from `crates/minuxkey-core/src/lib.rs`. At the very start of `process_key`, handle `key == BACKSPACE` per [research.md R4](research.md#r4--backspace-is-a-char-and-last-character-shown-is-last-letter): empty word → `WordEnded { word: String::new(), key }`; otherwise `self.letters.pop()`, then if the word is empty call `self.reset()`, else if `placement::tone_position(&self.letters).is_none()` set `self.tone = Tone::None`; return `Composing`. Add a comment explaining why `pop()` returns `Option` and why this is "last character shown". T006 MUST pass

**Checkpoint**: The engine side of 003 is done.

---

## Phase 6: User Story 4 — Try Backspace in the demo (Priority: P3)

**Goal**: `vieetj\b` → `việ` in the CLI; U+0008 and U+007F also work.

**Independent Test**: `printf 'vieetj\\b\n' | cargo run -q -p minuxkey-cli` prints `việ`.

- [X] T008 [US4] Add failing tests to `crates/minuxkey-cli/tests/cli.rs`: `vieetj\b` (backslash-b, as bytes `b"vieetj\\b\n"`) → `việ`; a line with U+0008 → `việ`; a line with U+007F (`b"vieetj\x7f\n"`) → `việ`; `\bba` → output `"\u{8}ba\n"` (Backspace at line start passes through); the contract example from [contracts/cli.md](contracts/cli.md#examples)
- [X] T009 [US4] In `crates/minuxkey-cli/src/main.rs`, map Backspace before transforming each line: replace `"\\b"`, `'\u{7f}'` and `'\u{8}'` with `minuxkey_core::BACKSPACE` (research R6). *Done: U+0008 needs no mapping, because it already is `BACKSPACE`; only `\b` and U+007F are replaced.* Update the `//!` usage docs (how to type `\b`, why the terminal eats the real key). T008 MUST pass

**Checkpoint**: All four stories work.

---

## Phase 7: Polish & Cross-Cutting Concerns

- [X] T010 [P] Update `crates/minuxkey-core/tests/properties.rs` (SC-004): add `\x08` to the alphabet of `output_chars_come_from_input_or_marked_letters` and `at_most_one_tone_per_word` (proptest regex `"[a-zA-Z .\\x08]{0,32}"`); keep `text_without_telex_keys_is_unchanged` without it, since Backspace changes text by design. Add the guard property `backspace_per_character_empties_the_word`: for letter-only input `"[a-zA-Z]{1,16}"`, feed it to an `Engine`, then press `BACKSPACE` once per `char` in `preedit()`; `preedit()` must be empty, and one more `BACKSPACE` must return `WordEnded { word: "", .. }`
- [X] T011 [P] Extend `crates/minuxkey-core/benches/process_key.rs` with cancel and Backspace sequences (`classs adddress vieetj\u{8}\u{8} `) and record the per-key time in the journey (SC-005)
- [X] T012 [P] Update docs: `README.md` "Try it" (cancel examples `ass → as`, `classs → class`; Backspace via `\b` in the demo), `specs/001-telex-letter-marks/quickstart.md` (`aaa → âa` becomes `aaa → aa`, with a `003:` note), `ROADMAP.md` (003 ✅, 004 ⏳), and `docs/journey/003-backspace-cancel.md` (implementation steps, Rust concepts, surprises)
- [X] T013 Run every gate in [quickstart.md](quickstart.md) and fix all findings: fmt, clippy `-D warnings`, deny, `cargo test --workspace`, `PROPTEST_CASES=10000`, the quickstart demo (byte-for-byte), and the benchmark. Check off every task and set the spec status to Implemented

---

## Dependencies & Execution Order

```text
T001 (refactor)
  │
US1: T002 → T003
  │
US2: T004 → T005           (needs Cancelled from T003)
  │
US3: T006 → T007           (independent of US1/US2 in code; tests "ass\b…" need US2)
  │
US4: T008 → T009           (needs BACKSPACE from T007)
  │
Polish: T010, T011, T012 → T013
```

- T002, T004 and T006 all edit `telex_table.rs`, so they are sequential.
- US3's implementation (T007) only touches the Backspace branch, but three of its table rows involve
  literal mode, so it runs after US2.

## Parallel Opportunities

| Together | Why safe |
|---|---|
| T010 ∥ T011 ∥ T012 | Different files |
| Authoring T008 (CLI tests) while T007 is implemented | Different crates; T008 runs only after T007 |

## Implementation Strategy

1. T001 (refactor, green) → commit.
2. **MVP = US1 + US2** (T002–T005): cancel + literal. English words become typeable → commit.
3. US3 (T006–T007): Backspace → commit. The engine is ready for the macOS frontend (005).
4. US4 + Polish (T008–T013) → PR.

Suggested commits: `refactor(core): mark_key returns MarkOutcome` · `feat(core): cancel marks and tones (US1)` ·
`feat(core): literal mode after cancel (US2)` · `feat(core): backspace (US3)` · `feat(cli): backspace in demo (US4)` ·
`chore: properties, bench, docs, gates`

## Notes

- Total: **13 tasks**.
- Do not add English-word *auto* restore (004), free placement (007) or OS integration (005).
