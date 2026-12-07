---
description: "Task list for feature 016 — engine options on macOS"
---

# Tasks: Engine Options on macOS

**Input**: Design documents from `specs/016-engine-options/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/engine-config.md](contracts/engine-config.md),
[contracts/cli.md](contracts/cli.md), [contracts/settings-ui.md](contracts/settings-ui.md),
[quickstart.md](quickstart.md)

**Tests**: required (constitution II, spec FR-010): each story's engine tests are written first
and must fail before its implementation task. New table file
`crates/minuxkey-core/tests/options_table.rs` (≥ 30 cases over the three stories, SC-002); all
existing tests keep passing with the defaults (SC-001). `cargo fmt --check` and
`cargo clippy --workspace --all-targets -- -D warnings` stay clean after every task.

**Organization**: grouped by user story. Budget ≤ 15 tasks (this list: 15).

**Rust concepts to explain as they appear** (CLAUDE.md; collected in the journey, T014): `const`
items and struct update syntax (`..Config::DEFAULT`), `#[derive(Default)]` with `#[default]` on
an enum variant, replaying a word through a fresh value (`*self = fresh`), `Option::map_or`.

**Maintainer steps (not agent tasks)**: quickstart S1–S8 on the Mac (T015).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: US1 restore switch, US2 strict placement, US3 split-vowel tone target

---

## Phase 1: Setup

- [X] T001 `Config::DEFAULT` (research R2), no behavior change, in
  `crates/minuxkey-core/src/engine.rs`: `impl Config { pub const DEFAULT: Config = … }` with a
  `///` doc (and a comment explaining `const` items and why `Default::default()` can't be used
  in a `const`); `impl Default for Config` returns `Config::DEFAULT`. Change every `Config { … }`
  literal that lists all fields to struct update syntax `..Config::DEFAULT`:
  `crates/minuxkey-core/tests/telex_table.rs` (`TELEX_ONLY`, `OLD`, `vni_old`),
  `tests/vni_table.rs` (`VNI`, line ~266), `tests/properties.rs` (the
  `Config { restore, method, tone_style }` literals), `benches/process_key.rs`. `cargo test
  --workspace` passes unchanged.

---

## Phase 2: Foundational

- [X] T002 Core types, defaults only (contracts/engine-config.md, data-model.md):
  - `crates/minuxkey-core/src/marks.rs`: `pub enum MarkPlacement { #[default] Free, Strict }`
    (`Debug, Default, Clone, Copy, PartialEq, Eq`), docs with the `dduongw` example;
  - `crates/minuxkey-core/src/placement.rs`: `pub enum SplitToneTarget { #[default] FirstGroup,
    LastGroup, PlainLetter }`, docs with the `minus` examples;
  - `crates/minuxkey-core/src/engine.rs`: `Config` fields `placement: MarkPlacement` and
    `split_tone: SplitToneTarget` with docs; `Config::DEFAULT` sets `Free` and `FirstGroup`;
  - `crates/minuxkey-core/src/lib.rs`: re-export both enums next to `ToneStyle`; crate docs
    list the options. Not used by the rules yet; all tests pass;
  - `crates/minuxkey-frontend/src/session.rs` (~line 106): the comment on comparing `Config`
    ("two small enums and a `bool`") → four small enums and a `bool`.
- [X] T003 Settings plumbing (research R7, data-model.md):
  - `crates/minuxkey-frontend/src/settings.rs`: `Settings` gains `restore: bool` (default
    `true`, so `Default` is written by hand or uses `Config::DEFAULT`'s values), `placement`,
    `split_tone`; `from_saved(method, tone_style)` unchanged (Windows, Linux); new
    `with_engine_options(self, restore: Option<&str>, placement: Option<&str>, split_tone:
    Option<&str>) -> Self` (`on`/`off`, `free`/`strict`, `first`/`last`/`plain`; anything else
    → that option's default); `restore_name`, `placement_name`, `split_tone_name`; `config()`
    carries all five (remove the "restore stays on" comment); tests first: nothing saved →
    defaults, names read, a bad value falls back for that field only, names round-trip,
    `config()` carries every field;
  - `crates/minuxkey-macos/src/imk/preferences.rs`: keys `restore`, `markPlacement`,
    `splitTone`; `load()` reads all five; setters `set_restore`, `set_placement`,
    `set_split_tone` like `set_method`; module docs list the five stored choices.
  - Windows and Linux: no change; `cargo build` on macOS, `cargo check --workspace` for the
    other targets as CI does.

**Checkpoint**: every option reaches `Config` on macOS; nothing behaves differently yet.

---

## Phase 3: User Story 1 — Turn off restoring English words (P1) 🎯 MVP

**Goal**: macOS users can switch restore off in Settings; kept across restarts.

**Independent Test**: quickstart S2 and S6 (restore part); `cargo test --test options_table`.

- [X] T004 [P] [US1] Create `crates/minuxkey-core/tests/options_table.rs` (header comment as in
  `telex_table.rs`: the spec's tables as executable tests) with the US1 table: Telex `text`,
  `fix`, `case`, `tieengs`, `dduowcj` and VNI `te4xt`, `fi4x`, `mo1de` with restore on and off
  (spec US1 table and scenario 5). The engine already supports restore, so these pass: they pin
  the behavior the new checkbox exposes.
- [X] T005 [US1] Settings window, part 1 (contracts/settings-ui.md),
  `crates/minuxkey-macos/src/imk/settings_window.rs`: window ≈ 460 × 360 points, existing rows
  moved up; an "English words:" label and a checkbox "Restore (text stays text)"
  (`NSButton::checkboxWithTitle_target_action`), checked from `preferences::current().restore`;
  action `chooseRestore:` reads the button state and calls `preferences::set_restore`; module
  doc updated. Build and check by hand: quickstart S1, S2, S6 (restore).

**Checkpoint**: MVP: restore switch works in TextEdit and survives a restart.

---

## Phase 4: User Story 2 — Choose strict mark placement (P2)

**Goal**: strict placement in the engine, the CLI and the Settings window.

**Independent Test**: `cargo test --test options_table` (US2 cases);
`echo 'dduongw did xuaw dduowngf' | minuxkey-cli --placement strict` → `dduongw did xuaw đường`;
quickstart S3.

- [X] T006 [US2] Tests first (must fail): in `tests/options_table.rs` the spec's US2 table, both
  columns, Telex and VNI (`dduongw`, `did`, `xuaw`, `cuawr`, `dduowngf`, `tieengs`, `thuowr`,
  VNI `dung9`, `d9ung`, `mua7`), plus strict with restore off (`dduongw` → `đuongw`),
  cancel (`aaa` → `aa`, `ww` → `w`), uppercase (`DDUONGW` → `DDUONGW`), tones unaffected
  (`tieengs`, `hoaf`); unit tests in `crates/minuxkey-core/src/marks.rs` for `apply` with
  `Strict` (adjacent applies; a farther letter → `NotMark`; `uo` pair and `qu` exception kept).
- [X] T007 [US2] Implement (research R3): `marks::apply` takes a `MarkPlacement`; with `Strict`
  only the adjacent target is tried (`adjacent.map_or(MarkOutcome::NotMark, |target|
  target.try_apply(letters))`, with a comment on `map_or`); `Engine::apply_key` passes
  `self.config.placement`; update the module doc. CLI `crates/minuxkey-cli/src/main.rs`:
  `--placement free|strict` (and `--placement=…`), parse function, usage and help text, module
  doc (contracts/cli.md). T006 passes; all earlier tests pass.
- [X] T008 [US2] Settings window, part 2, `settings_window.rs`: "Mark placement:" label and
  radios "Free (dduongw → đương)" (tag 0) / "Strict (marks only right after a letter)" (tag 1),
  action `choosePlacement:` → `preferences::set_placement`. Check by hand: quickstart S3.

**Checkpoint**: strict works in the CLI and on macOS; free stays the default.

---

## Phase 5: User Story 3 — Tone target when vowels are split (P3)

**Goal**: first / last group / plain letter, with restore off.

**Independent Test**: `cargo test --test options_table` (US3 cases);
`echo 'minus hotels bansi' | minuxkey-cli --no-restore --split-tone last` → `minú hotél baní`;
`--split-tone plain` → `minus hotels bansi`; quickstart S4, S5.

- [X] T009 [US3] Tests first (must fail): in `tests/options_table.rs` the spec's US3 table (all
  three columns, Telex `minus`, `hotels`, `bansi`; VNI `minu1`), plus: one-group words unchanged
  under every target (`tieengs`, `hoaf`, `dduowcj`); restore on gives identical output for all
  three targets (`minus`, `bansi`, `hotels` → typed keys; research R6); plain letter with two
  tone keys and with `z`; plain letter then Backspace (`bansi` ⌫ → `bans`); last group with old
  style; uppercase; VNI plain letter then a mark digit (`minu16` → `minu16`, research R5).
  Unit tests in `crates/minuxkey-core/src/placement.rs` for `vowel_group(letters, target)`
  (first/last; `qu`/`gi` only for the first group; one-group words give the same range for both)
  and `has_split_vowels` (`minu`, `hotel` yes; `tieng`, `nguoi`, `qua`, `gi` no).
- [X] T010 [US3] Last group (research R4), `crates/minuxkey-core/src/placement.rs`:
  `vowel_group(letters, SplitToneTarget)` (first as today, last = the last run of vowels) and
  `has_split_vowels(letters)` (used by T011);
  `tone_position` takes the target (only it; `has_vowel`, `free_targets`, `normalize_uo_horn`
  keep the first group); update the "single choke point" comment; callers in `engine.rs`
  (`preedit`, `canonical_keys`) pass `self.config.split_tone`. `PlainLetter` uses the first
  group here (the replay in T011 removes the tone). The US3 "last group" and "first group"
  cases pass.
- [X] T011 [US3] Plain letter (research R5), `crates/minuxkey-core/src/engine.rs`: field
  `tone_keys_literal: bool` (cleared by `reset`); in `apply_key`, when it's set, a tone key goes
  to the plain-character arm; after a key in a `Normal` word (after `restore_if_hopeless`), if
  `split_tone == PlainLetter`, the flag is off and the word has two or more vowel groups
  (`placement::has_split_vowels`), set the flag and replay `self.keys` through a fresh engine
  with the flag on, then take its state (`*self = fresh`); comments for newcomers on why a replay
  and what `*self = …` does. CLI `--split-tone first|last|plain` (contracts/cli.md). All T009
  cases pass.
- [X] T012 [US3] Settings window, part 3, `settings_window.rs`: "Split vowels:" label, radios
  "Tone on first group (minus → mínu)" (0), "Tone on last group (minus → minú)" (1), "Tone key
  as a letter (minus → minus)" (2), action `chooseSplitTone:` → `preferences::set_split_tone`;
  the secondary-colored note "Only when Restore is off." Check by hand: quickstart S4–S8; the
  window fits on a 13-inch screen.

**Checkpoint**: all three options in the engine, CLI and Settings window.

---

## Phase 6: Polish & Cross-Cutting

- [X] T013 [P] Guards: `crates/minuxkey-core/tests/properties.rs`: strategies `any_placement()`
  and `any_split_tone()`; the existing properties (never panics, NFC, characters from the input,
  at most one tone per word, Backspace empties the word) take them too; a new property: with
  restore on, the three split targets give identical output. `benches/process_key.rs`: a case
  with `Strict`, `PlainLetter`, restore off over the same words (SC-005; note the p99 in the
  journey).
- [X] T014 [P] Docs and records:
  - `docs/macos/manual-test.md`: a "Settings (016)" table with quickstart S1–S8 and a results
    line format;
  - CLI docs where the flags are listed (`README.md`/`README.en.md` if they show the CLI usage;
    `crates/minuxkey-cli/src/main.rs` doc already done in T007/T011);
  - `docs/journey/016-engine-options.md`: specify (the split of the roadmap's 016, the
    underline option dropped), plan findings (split-vowel option only matters with restore off;
    Backspace wording), decisions R1–R8, the Rust concepts listed above; index row and the
    2026-12-07 decision row (016 split, 020 added) in `docs/journey/README.md`;
  - `ROADMAP.md` 016 status; spec status → Implemented.
- [ ] T015 Device test (maintainer runs; agent records results): quickstart S1–S8 on the Mac
  with a build from this branch (`scripts/macos/install.sh`); fill in `docs/macos/manual-test.md`;
  fix anything found; ROADMAP 016 → ✅ with the result.

---

## Dependencies & Execution Order

- **T001** → **T002** → **T003** (Config shape before the settings that build it).
- US1: T004 any time after T002 ([P]); **T005** after T003.
- US2: **T006** → **T007** → **T008** (T008 also after T005: same file).
- US3: **T009** → **T010** → **T011** → **T012** (T012 after T008: same file).
- `tests/options_table.rs` is touched by T004, T006, T009 in that order.
- T013 after T011; T014 any time after T011; **T015** last.

```text
T001 ─ T002 ─ T003 ─ T005 ─ T008 ─ T012
         │            (window, one file, in order)
         ├─ T004 ─ T006 ─ T007 ─┘
         │                 └─ T009 ─ T010 ─ T011 ─┬─ T012
         │                                         ├─ T013
         │                                         └─ T014 ─ T015
```

## Parallel Example

```text
After T002: T003 (frontend + macOS preferences) and T004 (restore table) touch different files.
After T011: T012 (window), T013 (properties, bench) and T014 (docs) touch different files.
```

## Implementation Strategy

1. **MVP (US1)**: T001–T005: the restore checkbox on macOS, kept across restarts.
2. **US2**: T006–T008: strict placement in the engine, CLI and window.
3. **US3**: T009–T012: last group and plain letter.
4. **Finish**: T013–T015.
