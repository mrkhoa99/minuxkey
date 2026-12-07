# Implementation Plan: Engine Options on macOS

**Branch**: `016-engine-options` | **Date**: 2026-12-07 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/016-engine-options/spec.md`

## Summary

Three engine options, defaults unchanged: restore on/off (exists in the core since 004), mark
placement free/strict, and the split-vowel tone target first/last/plain. The core gains two
enums and two `Config` fields (plus `Config::DEFAULT`); strict placement tries only the
adjacent candidate in `marks::apply`; "last group" changes only the group `tone_position` uses;
"plain letter" replays the word with tone keys as letters once its vowels split. The CLI gets
`--placement` and `--split-tone`; the frontend's `Settings` carries the five choices; the macOS
Settings window adds a checkbox and two radio groups, saved in `NSUserDefaults`. Windows and
Linux keep the defaults (020 adds their settings).

## Technical Context

**Language/Version**: Rust (edition 2024, MSRV 1.85).

**Primary Dependencies**: no new crates. macOS: existing `objc2`, `objc2-app-kit`,
`objc2-foundation` (`NSButton` checkbox and radio buttons, `NSUserDefaults`).

**Storage**: three more `NSUserDefaults` strings on macOS (data-model.md).

**Testing**: `cargo test --workspace`: new `tests/options_table.rs` (≥ 30 cases, both
methods), unit tests in `marks.rs`/`placement.rs`, properties over all options, frontend name
round trips; `criterion` benchmark case for the replay; macOS manual rows S1–S8.

**Target Platform**: engine and CLI everywhere; Settings window on macOS 13+.

**Project Type**: library (engine) + CLI + desktop input method frontends.

**Performance Goals**: `process_key` < 1 ms p99 with any options (constitution VI).

**Constraints**: defaults byte-identical to today (SC-001); `minuxkey-core` stays OS-free and
`#![forbid(unsafe_code)]`; only the choices are stored.

**Scale/Scope**: 15 tasks (core 9 with tests, settings 1, macOS window 3, docs/device test 2).

## Constitution Check

| Principle | How this plan complies | |
|---|---|---|
| I. Platform-agnostic core | Options are plain data in `Config`; all rules in `minuxkey-core`; the macOS window only stores names | ✅ |
| II. Test-first | `options_table.rs` and unit tests written first and failing; properties extended to every option; manual checklist rows for the window | ✅ |
| III. Correct Vietnamese | Defaults unchanged; strict keeps 007's `uơ` fix; new outputs only for words that can't be Vietnamese (split vowels) or by explicit choice | ✅ |
| IV. Privacy & safety | Three more names stored, nothing typed; no new `unsafe` outside the macOS crate's existing AppKit patterns, each with `// SAFETY:` | ✅ |
| V. Idiomatic, learnable | Enums over `bool`s; `Config::DEFAULT` const with struct update syntax; replay explained in comments; journey covers the concepts | ✅ |
| VI. Responsive | Replay at most once per word over ≤ ~20 keys; benchmark case added | ✅ |
| VII. Spec-driven | Spec (split recorded), plan, research R1–R10, contracts, quickstart; journey 016 | ✅ |
| Small features first | 15 tasks; demo: CLI flags and the Settings window in TextEdit | ✅ |
| CI on three OSes | Unchanged; core and frontend tests run everywhere | ✅ |

Post-design re-check (after Phase 1): unchanged, no violations.

## Project Structure

### Documentation (this feature)

```text
specs/016-engine-options/
├── spec.md
├── plan.md              # this file
├── research.md          # R1–R10
├── data-model.md        # Config fields, enums, engine flag, saved names
├── quickstart.md        # tests, CLI demo, macOS rows S1–S8
├── contracts/
│   ├── engine-config.md # public API of the core
│   ├── cli.md           # flags
│   └── settings-ui.md   # the window and saved keys
└── checklists/requirements.md
```

### Source Code (repository root)

```text
crates/minuxkey-core/
├── src/engine.rs        # CHANGED: Config fields + DEFAULT; tone_keys_literal + replay; config to placement/marks
├── src/marks.rs         # CHANGED: strict = adjacent only
├── src/placement.rs     # CHANGED: SplitToneTarget, vowel_group(first/last), has_split_vowels, tone_position(target)
├── src/lib.rs           # CHANGED: re-export MarkPlacement, SplitToneTarget; docs
├── tests/options_table.rs   # NEW: spec tables
├── tests/{telex,vni}_table.rs, tests/properties.rs  # CHANGED: ..Config::DEFAULT; options in properties
└── benches/process_key.rs   # CHANGED: ..Config::DEFAULT; options case
crates/minuxkey-cli/src/main.rs              # CHANGED: --placement, --split-tone
crates/minuxkey-frontend/src/settings.rs     # CHANGED: three fields, names, with_engine_options
crates/minuxkey-macos/src/imk/preferences.rs # CHANGED: three keys, setters
crates/minuxkey-macos/src/imk/settings_window.rs # CHANGED: checkbox + two radio groups
docs/macos/manual-test.md, ROADMAP.md, docs/journey/016-engine-options.md, docs/journey/README.md
```

Where the enums live: `MarkPlacement` in `marks.rs` (placement of letter marks),
`SplitToneTarget` in `placement.rs` (placement of the tone), both re-exported from `lib.rs`.

**Structure Decision**: no new crate or module; each option lives next to the rule it changes.

## Phase 0 / Phase 1 outputs

- [research.md](research.md): `Config` (R1), `Config::DEFAULT` (R2), strict (R3), last group
  (R4), plain letter replay (R5), restore-on has no effect (R6), frontend settings (R7), CLI
  (R8), tests (R9), privacy (R10).
- [data-model.md](data-model.md), [contracts/engine-config.md](contracts/engine-config.md),
  [contracts/cli.md](contracts/cli.md), [contracts/settings-ui.md](contracts/settings-ui.md),
  [quickstart.md](quickstart.md).

## Complexity Tracking

None.
