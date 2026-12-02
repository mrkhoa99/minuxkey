---
description: "Task list for feature 004 — Restore English words"
---

# Tasks: Restore English Words

**Input**: Design documents from `specs/004-restore-english-words/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: REQUIRED (constitution II). Behavior tables MUST fail before their implementation task.
The 001–003 tables are **not** rewritten: they move to a restore-off helper in the foundational
phase and keep every expectation (SC-004). Guard tables (US2) may already pass.

**Organization**: Grouped by user story. Budget ≤ 15 tasks.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story from spec.md (US1–US3)

---

## Phase 1: Setup

None. The workspace and tools exist.

---

## Phase 2: Foundational (Blocking Prerequisites)

- [X] T001 Refactor in `crates/minuxkey-core/src/engine.rs`, with **no behavior change**: replace `literal: bool` with a private `enum Mode { #[default] Normal, Cancelled }` (derive `Debug, Default, Clone, Copy, PartialEq, Eq`) and field `mode: Mode`, per [research.md R2](research.md#r2--mode-enum-replaces-literal-bool). Both cancel paths set `Mode::Cancelled`; the literal check becomes `if self.mode != Mode::Normal`; `reset()` sets `Mode::Normal`. `Restored` is added in T005 (adding it now would be an unused variant under `clippy -D warnings`). Add a comment on "making illegal states unrepresentable". All tests MUST pass unchanged
- [X] T002 Add the configuration per [contracts/core-api.md](contracts/core-api.md) and [research.md R6](research.md#r6--configuration): in `crates/minuxkey-core/src/engine.rs`, `pub struct Config { pub restore: bool }` (derive `Debug, Clone, Copy, PartialEq, Eq`; hand-written `impl Default` with `restore: true`; `///` docs with a struct-update example `Config { restore: false, ..Config::default() }`), field `config: Config` on `Engine` (kept by `reset()`), `pub fn with_config(config: Config) -> Self`, `Engine::new()` delegating to it, and `pub fn transform_text_with(keys: &str, config: Config) -> String` with `transform_text` delegating to it. Re-export `Config` and `transform_text_with` from `crates/minuxkey-core/src/lib.rs`. The flag is not read yet. In `crates/minuxkey-core/tests/telex_table.rs`, add `const TELEX_ONLY: Config = Config { restore: false }` and a helper `fn telex_only(keys: &str) -> String`, and switch **every** existing 001–003 table loop and engine test (`preedit_is_correct_after_every_key`, `backspace_on_empty_word_passes_through`) to restore off (`Engine::with_config(TELEX_ONLY)`), with a module comment: "001–003 tables check the Telex rules alone; restore is tested in the 004 tables". All tests MUST pass

**Checkpoint**: Pure refactor + inert config, everything green.

---

## Phase 3: User Story 1 — English words come out as typed (Priority: P1) 🎯 MVP

**Goal**: `text`, `class`, `fix`, `case`, `keep`, `address`… come out as typed; a word with a cancel is kept as shown (Q1 = B).

**Independent Test**: The `RESTORE` and `ENGLISH_NATURAL` tables pass.

- [X] T003 [US1] Add two failing tables to `crates/minuxkey-core/tests/telex_table.rs`, both through the default `transform_text` (restore on), under a `// Feature 004` banner. `ENGLISH_NATURAL` (SC-001): each of `text next fix file case class good book keep address success about before string express` maps to itself. `RESTORE` (≥ 40 cases, SC-002): every row of [data-model.md → Walkthrough examples](data-model.md#walkthrough-examples) (`class␣`-style rows as `"class"`; include `tieex\u{8}t → tixt`, `hass → has`, `boss → bos`, `bosss → boss`, `classs → classs`, `mix → mĩ`, `tieseng → tiếng`, `ddc → đc`, `aa → â`, `FiX → FiX`); the spec's acceptance scenarios (`Text`, `TEXT`, `text ` with the trailing space, `iss → is`, `dduowcj → được`); edge cases (`fix\u{8} → fi` (still literal after Backspace), `text\u{8} → tẽ` (never restored: `tẽ` is valid), `cofffee → coffee`, `offf → off`, `bansa → bansa`, `bananas → bananas`, `tree → trê`, `see → sê`, `has → há`, `str → str`, `nh → nh`, `aw → ă`, `heet → heet`, `book → book`, `adddress → adddress`, `successs → successs`, `window → window`, `the → the`, `text class` → `text class` (two words)). Add `assert!(RESTORE.len() >= 40)`. Walk every row through [data-model.md → State transitions](data-model.md#state-transitions-letter-keys-configrestore--true) by hand first; fix the table, not the code, if a row is wrong. Confirm with `cargo test` that the tables fail
- [X] T004 [US1] Create `crates/minuxkey-core/src/spelling.rs` (private `mod spelling;` in `lib.rs`), **unit tests first** in its `#[cfg(test)] mod tests`: every nucleus/initial/final table entry is present; `is_valid_syllable` true for `tiếng được người khuỷu quốc giữa gìn già ý`, false for `kêp` (stop final, no tone), `tẽt` (tilde + stop), `bôk`, `cae`, `ađ`; `could_become_valid` true for `t ti tie nguo q ngh kêp tẽt đươ`, false for `cla fi ađ cae epr gôd succ`. Then implement per [data-model.md → Spelling tables and Check algorithm](data-model.md#spelling-tables-spellingrs): `&'static [&'static str]` tables for initials, finals, stop finals, and nuclei with open/closed flags (a small `struct Nucleus { text: &'static str, open: bool, closed: bool }`); `pub(crate) fn is_valid_syllable(letters: &[Letter], tone: Tone) -> bool` and `pub(crate) fn could_become_valid(letters: &[Letter]) -> bool`, both working on the word rendered **lowercase without tone** (add a `Letter` helper if needed), parsing with `str::strip_prefix` over **every** matching initial (not only the longest), and generating the tail mark variants for `could_become_valid` (research R4). No indexing that can panic. **Cross-check the nucleus table** against Wikipedia "Vietnamese phonology" (rhymes) and UniKey's `ukengine` vowel-sequence list; note any difference and the choice made in `docs/journey/004-restore-english-words.md`. `///` docs on each function; a comment explaining `'static`
- [X] T005 [US1] Wire restore into `crates/minuxkey-core/src/engine.rs` per [research.md R5](research.md#r5--where-restore-happens-in-process_key): add `Mode::Restored`; add `keys: Vec<char>` (cleared in `reset()`; comment: never logged, FR-011); add `Letter::keys(self)` in `crates/minuxkey-core/src/letter.rs` per the [data-model table](data-model.md#letter-addition) with unit tests (`ơ → ow`, `Đ → DD`, `â → aa`, `b → b`); a private `canonical_keys()` on `Engine` (letters' keys + tone key `s f r x j`); every letter key pushes to `keys`; after the 003 rules in `Mode::Normal`, if `config.restore` and the word has a vowel and `!spelling::could_become_valid(&self.letters)`, replace `letters` with `keys` as plain `Letter`s, `tone = Tone::None`, `mode = Restored`; on word end, commit `keys` as the word if `config.restore`, `mode == Normal`, the word has a vowel, `letters.len() > 1`, and `!spelling::is_valid_syllable(..)` (FR-003, FR-005, FR-010); on Backspace (non-empty), rebuild `keys = canonical_keys()` (FR-007). Update the crate doc example in `crates/minuxkey-core/src/lib.rs` (`classs → class` becomes `transform_text("text class") == "text class"` plus one cancel example `hass → has`). T003 MUST pass, and all 001–003 tables still pass with restore off

**Checkpoint**: MVP: English words are restored.

---

## Phase 4: User Story 2 — Vietnamese words are never restored (Priority: P1)

**Goal**: Zero false restores (FR-006, SC-003).

**Independent Test**: `VIETNAMESE_WORDS` and the valid-syllable rows of 001–003 pass with restore on.

- [X] T006 [US2] Add to `crates/minuxkey-core/tests/telex_table.rs`: `const VIETNAMESE_WORDS: &[(&str, &str)]` with ≥ 200 common Vietnamese words as `(telex, expected)` pairs, typed in the usual end-of-word tone order, covering every initial, every nucleus in the data-model table, every final, all 5 tones and uppercase/title case (e.g. `nguowif người`, `khuyur khuỷu`, `quyeets quyết`, `gieengs giếng`, `xooong xoong` (cancel), `oanh oanh`, `ddeemf đềm`, `Vieetj Việt`); plus a few in tone-early order from 002 (`tieseng tiếng`, `musa múa`, `hosa hoá`); assert `assert!(VIETNAMESE_WORDS.len() >= 200)` and run them with **restore on**. Add a second test that runs every 001–003 table row with restore on and, for rows whose restore-off output is a valid syllable (use a hand-kept list of those row inputs, e.g. `tieengs`, `dduowcj`, `vieetj`, `quoocs`, `giuwax`, `ruwowuj`, `hoawcj`, `tuaafn`), asserts the same output. Any failure is a false restore: fix the tables in `spelling.rs` (record each fix in the journey), never the expectation

**Checkpoint**: Engine side of 004 is done.

---

## Phase 5: User Story 3 — Restore can be switched off (Priority: P2)

**Goal**: `minuxkey-cli --no-restore` gives 003 output; the default restores.

**Independent Test**: `printf 'text class fix\n' | cargo run -q -p minuxkey-cli -- --no-restore` prints `tẽt clas fĩ`.

- [X] T007 [US3] Add failing tests to `crates/minuxkey-cli/tests/cli.rs` (extend the `run` helper to take arguments, e.g. `run_with(args: &[&str], input)`): default `text class fix\nhass bosss boss\n` → `text class fix\nhas boss bos\n`; `--no-restore` on `text class fix\n` → `tẽt clas fĩ\n`; `--help` → exit 0, usage on stdout containing `--no-restore`; `--bogus` → exit 2, usage on stderr, empty stdout. Update the 003 test at `cli.rs:113`: `classs bosss` now prints `classs boss` and `adddress` prints `adddress`, each with a `// 004: restore on by default` comment
- [X] T008 [US3] In `crates/minuxkey-cli/src/main.rs`, parse arguments with `std::env::args().skip(1)` per [research.md R7](research.md#r7--cli-flag) and [contracts/cli.md](contracts/cli.md): `--no-restore` → `Config { restore: false, ..Config::default() }`; `--help`/`-h` → usage on stdout, exit 0; anything else → usage on stderr, `ExitCode::from(2)`; then call `transform_text_with(&map_backspace(&line), config)`. Update the `//!` docs (the flag, and why restore exists). T007 MUST pass

**Checkpoint**: All three stories work.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [X] T009 [P] Update `crates/minuxkey-core/tests/properties.rs` (SC-005): run the existing properties with restore on (default) **and** off (`transform_text_with(.., Config { restore: false })`), keeping each property's alphabet. Add `restore_gives_telex_output_or_the_typed_keys`: for a letters-only word `"[a-zA-Z]{1,16}"`, `transform_text(w)` equals `transform_text_with(w, no restore)` or `w` itself
- [X] T010 [P] Extend `crates/minuxkey-core/benches/process_key.rs`: add English words (`text class fix address express keep before `) to `INPUT`, and a second bench function with restore off; record both per-key times in the journey (SC-006)
- [X] T011 [P] Update docs: `README.md` "Try it" (restore examples `text`, `class`; the `classs`/`adddress` cancel row becomes `bosss`/`cofffee`, with a note that `--no-restore` gives the old behavior), `specs/003-backspace-cancel/contracts/cli.md` (a `004:` note: its example now prints `classs boss` / `adddress coffee` by default), `ROADMAP.md` (004 ✅, 005 ⏳), and `docs/journey/004-restore-english-words.md` (tasks + implementation steps, table cross-check results, surprises, Rust concepts as used)
- [X] T012 Run every gate in [quickstart.md](quickstart.md) and fix all findings: fmt, clippy `-D warnings`, deny, `cargo test --workspace`, `PROPTEST_CASES=10000`, the quickstart demo (byte-for-byte, both with and without `--no-restore`), and the benchmark. Check off every task and set the spec status to Implemented

---

## Dependencies & Execution Order

```text
T001 (Mode refactor) → T002 (Config + restore-off helper)
  │
US1: T003 → T004 → T005
  │
US2: T006                  (needs the full restore path from T005)
  │
US3: T007 → T008           (needs Config from T002 and restore from T005)
  │
Polish: T009, T010, T011 → T012
```

- T002, T003 and T006 all edit `telex_table.rs`, so they are sequential.
- T004 (`spelling.rs`) can be written while T003's table is reviewed, but it MUST be red-tested
  through its own unit tests first.

## Parallel Opportunities

| Together | Why safe |
|---|---|
| T009 ∥ T010 ∥ T011 | Different files |
| Authoring T007 (CLI tests) while T006 runs | Different crates; T007's expectations only depend on T005 |

## Implementation Strategy

1. T001–T002 (refactor + inert config, green) → commit.
2. **MVP = US1** (T003–T005): English words restored → commit.
3. US2 (T006): the false-restore guard; may adjust `spelling.rs` tables → commit.
4. US3 + Polish (T007–T012) → PR.

Suggested commits: `refactor(core): Mode enum and Config` · `feat(core): spelling rules` ·
`feat(core): restore English words (US1)` · `test(core): Vietnamese words never restored (US2)` ·
`feat(cli): --no-restore (US3)` · `chore: properties, bench, docs, gates`

## Notes

- Total: **12 tasks**.
- Do not add free placement (007), VNI (008), a settings UI (010) or OS integration (005).
- Never log the key record (constitution IV, FR-011).
