---
description: "Task list for feature 020 — engine options on Windows and Linux"
---

# Tasks: Engine Options on Windows and Linux

**Input**: Design documents from `specs/020-engine-options-windows-linux/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/menus.md](contracts/menus.md),
[quickstart.md](quickstart.md)

**Tests**: no engine change (016's engine tests cover the typing). The pure storage and menu
code is tested first (Windows `settings_store.rs`, Linux `settings_store.rs` and `props.rs`),
compiled and run on every OS. **After every task touching Windows or Linux code**, run clippy for
the four targets (research R6):
`for t in x86_64-pc-windows-msvc aarch64-pc-windows-msvc i686-pc-windows-msvc x86_64-unknown-linux-gnu; do cargo clippy --workspace --all-targets --target $t -- -D warnings; done`,
plus `cargo test --workspace` and `cargo fmt --check`.

**Organization**: storage first (all three options at once, per platform), then the menu
entries story by story. Budget ≤ 15 tasks (this list: 12).

**Maintainer steps (not agent tasks)**: quickstart W1–W6 on the ThinkPad, L1–L6 on the Ubuntu
26.04 VM (T012).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: US1 restore, US2 mark placement, US3 split-vowel tone target

---

## Phase 1: Setup

- [X] T001 [P] Windows storage names and numbers (data-model.md "Windows"),
  `crates/minuxkey-windows/src/settings_store.rs`, tests first: registry value names
  `RESTORE_VALUE = "Restore"`, `PLACEMENT_VALUE = "MarkPlacement"`, `SPLIT_TONE_VALUE =
  "SplitTone"`; `settings_from_registry` takes the three extra strings (through
  `Settings::from_saved(..).with_engine_options(..)`), `settings_to_registry` returns all five
  names (a small struct `RegistryValues` with named fields instead of a 5-tuple, explained in a
  comment); compartment encodings `restore_to/from_compartment` (1 on, 2 off),
  `placement_to/from_compartment` (1 free, 2 strict), `split_tone_to/from_compartment` (1 first,
  2 last, 3 plain), unknown/0 → `None`; round-trip tests for every value; module docs list the
  six values. Callers in `tsf/compartments.rs` updated to compile (defaults for the new values
  until T003).
- [X] T002 [P] Linux settings file (research R4, data-model.md "Linux"),
  `crates/minuxkey-linux/src/settings_store.rs`, tests first: `parse` reads `restore`,
  `placement`, `split_tone` and applies them with `with_engine_options`; `format` writes the six
  lines; tests: the six-line round trip for every value, an old three-line file gives the
  defaults, an unknown value falls back for that option only; module docs and
  `specs/014-linux-input-method/contracts/settings-file.md` gain the three lines (marked 020).

---

## Phase 2: Foundational

- [X] T003 Windows compartments (research R2), `crates/minuxkey-windows/src/tsf/mod.rs` and
  `tsf/compartments.rs`: `GUID_COMPARTMENT_RESTORE`, `GUID_COMPARTMENT_PLACEMENT`,
  `GUID_COMPARTMENT_SPLIT_TONE` (GUIDs from data-model.md, with doc comments); `Compartments`
  opens and watches the five settings compartments (a small array or named fields, sinks for
  all); `load` reads all five and fills any unset ones from the registry, keeping values other
  apps set (as today for method and tone); `settings()` and `current_settings()` return all five;
  `save_settings` / `publish_settings` write all five compartments and registry values; `OnChange`
  follows the three new GUIDs too. Module doc: "five settings". Cross-target clippy clean.
- [X] T004 [P] Linux toggle property type (research R5), `crates/minuxkey-linux/src/props.rs`
  and `crates/minuxkey-linux/src/ibus/wire.rs`: `PropType::Toggle = 1` (IBus
  `PROP_TYPE_TOGGLE`), its doc; `wire.rs` encodes it, and its `state` is `checked`; a `Prop::toggle`
  constructor; a wire test for the number and state.

**Checkpoint**: both platforms load, save and share all five settings; menus unchanged.

---

## Phase 3: User Story 1 — Restore switch on Windows and Linux (P1) 🎯 MVP

**Goal**: "Restore English words" in both menus, saved and shared.

**Independent Test**: quickstart W1–W3, W6 (restore) and L1, L2, L5 (restore).

- [X] T005 [P] [US1] Windows menu, `crates/minuxkey-windows/src/tsf/indicator.rs`: `Entry` gains a
  check kind (plain check mark, not radio): `TF_LBMENUF_CHECKED` in `InitMenu`, `MF_CHECKED` in the
  pop-up; command `CMD_RESTORE` after the tone style (separator before), label "Restore English
  words (text stays text)", checked when `settings.restore`; `run()` flips it. Update
  `specs/012-windows-input-method/contracts/tip.md`'s menu if it lists the items.
- [X] T006 [P] [US1] Linux menu, `crates/minuxkey-linux/src/props.rs`, tests first: a `restore`
  toggle after the tone items (separator before), label as on Windows, checked when on;
  `activate("restore", state, …)` sets `restore` from `state` (checked → on); tests for the menu
  order and both states.

**Checkpoint**: MVP: `text` → `tẽt` after turning restore off from either OS's menu.

---

## Phase 4: User Story 2 — Mark placement on Windows and Linux (P2)

**Goal**: "Marks: free / strict" radio group in both menus.

**Independent Test**: quickstart W4, L3.

- [X] T007 [US2] Windows menu, `tsf/indicator.rs` (after T005): separator, `CMD_MARKS_FREE`
  "Marks: free (dduongw → đương)", `CMD_MARKS_STRICT` "Marks: strict (only right after a
  letter)", radio-checked by `settings.placement`; `run()` sets it.
- [X] T008 [P] [US2] Linux menu, `props.rs` (after T006), tests first: radios `placement.free`,
  `placement.strict` with the same labels; `activate` sets `placement` (only the checked one
  counts, as for the method); tests.

---

## Phase 5: User Story 3 — Split-vowel tone target on Windows and Linux (P3)

**Goal**: "Split vowels" radio group in both menus, with the restore-off hint.

**Independent Test**: quickstart W5, L4.

- [X] T009 [US3] Windows menu, `tsf/indicator.rs` (after T007): separator, `CMD_SPLIT_FIRST`,
  `CMD_SPLIT_LAST`, `CMD_SPLIT_PLAIN` with the contract's labels, radio-checked by
  `settings.split_tone`, and a grayed, not selectable `CMD_SPLIT_HINT` "Split vowels apply only
  when restore is off"; `run()` sets the target and ignores the hint.
- [X] T010 [P] [US3] Linux menu, `props.rs` (after T008), tests first: radios `split.first`,
  `split.last`, `split.plain` with the contract's labels and the tooltip "Only when Restore
  English words is off."; `activate` sets `split_tone`; tests for the whole menu's order (the
  contract) and each activation.

**Checkpoint**: all three options in both menus.

---

## Phase 6: Polish & Cross-Cutting

- [X] T011 [P] Docs and records:
  - `docs/windows/manual-test.md`: rows W1–W6; `docs/linux/manual-test.md`: rows L1–L6 (a
    "Engine options (020)" section each, with a results line format);
  - `docs/linux/README.md` "Settings": the new menu items; fix the stale "a configurable shortcut
    is roadmap 016" → 021; Windows docs where the menu is described;
  - `CONTRIBUTING.md` "The checks": the cross-target clippy loop (research R6) and why (016's
    Windows-only break);
  - `docs/journey/020-engine-options-windows-linux.md` (specify with the split, the 016 Windows
    fix found while planning, decisions R2–R5, concepts: TSF global compartments and why each
    app needs them, IBus property types; Rust: a named-field struct instead of a long tuple);
    index row in `docs/journey/README.md` and the 020/021 split in its decisions table;
  - `ROADMAP.md` 020 status; spec status → Implemented.
- [X] T012 Device tests (maintainer runs; agent records results): quickstart W1–W6 on the
  ThinkPad with the installer from CI, L1–L6 on the Ubuntu 26.04 VM with the `.deb` from CI;
  fill in both manual tests; if GNOME doesn't show the toggle as a switch, switch to the R5
  fallback (two radios) and re-test; ROADMAP 020 → ✅.

---

## Dependencies & Execution Order

- Windows chain: **T001** → **T003** → **T005** → **T007** → **T009** (indicator.rs in order).
- Linux chain: **T002**, **T004** → **T006** → **T008** → **T010** (props.rs in order).
- The two chains are independent ([P] across platforms).
- **T011** after T009 and T010; **T012** last (needs CI artifacts from the PR).

```text
Windows: T001 ─ T003 ─ T005 ─ T007 ─ T009 ─┐
Linux:   T002 ─┬─ T006 ─ T008 ─ T010 ───────┼─ T011 ─ T012
         T004 ─┘                             │
```

## Parallel Example

```text
Start: T001 (Windows store) ∥ T002 (Linux file) ∥ T004 (Linux toggle type).
Then:  T005 (Windows restore item) ∥ T006 (Linux restore toggle), and so on per story.
```

## Implementation Strategy

1. **MVP (US1)**: T001–T006: restore switch from both menus, saved and shared.
2. **US2**: T007–T008. **US3**: T009–T010.
3. **Finish**: T011–T012.
