# Implementation Plan: Engine Options on Windows and Linux

**Branch**: `020-windows-linux-settings` | **Date**: 2026-12-07 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/020-engine-options-windows-linux/spec.md`

## Summary

Bring 016's three engine options (restore, mark placement, split-vowel tone target) to the
Windows VI/EN indicator menu and the Linux IBus menu. No engine change: both platforms reuse
016's `Settings::with_engine_options` and name functions. Windows adds three global compartments
and three registry values, following 012's pattern for method and tone style, and the menu gains
a check item and two radio groups. Linux adds three lines to the settings file, a toggle property
and two radio groups. Built on the 016 branch (PR #26), merged after it.

## Technical Context

**Language/Version**: Rust (edition 2024, MSRV 1.85).

**Primary Dependencies**: no new crates; `windows` crate (TSF, registry) and the existing IBus
D-Bus code (`zbus`).

**Storage**: Windows registry `HKCU\Software\MinuxKey` (+3 values) and TSF global compartments
(+3); Linux settings file (+3 lines). Data-model.md.

**Testing**: unit tests on the pure parts (Windows `settings_store.rs`, Linux
`settings_store.rs` and `props.rs`), compiled and run on every OS; clippy for the Windows and
Linux targets locally (research R6); CI on three OSes; manual rows W1–W6, L1–L6.

**Target Platform**: Windows 10/11 (x64, ARM64, 32-bit apps); Linux with IBus (Ubuntu 22.04+,
Debian 12+).

**Project Type**: desktop input method frontends.

**Performance Goals**: none new; the key path never reads the registry or the file (as today).

**Constraints**: no Vietnamese rule in the frontends (constitution I); defaults when values are
missing (updates change nothing); only the choices stored.

**Scale/Scope**: ~10 tasks.

## Constitution Check

| Principle | How this plan complies | |
|---|---|---|
| I. Platform-agnostic core | No engine change; frontends only store choices and pass `Config` | ✅ |
| II. Test-first | Pure storage and menu code tested first on every OS; manual checklists per OS | ✅ |
| III. Correct Vietnamese | Same engine as 016 | ✅ |
| IV. Privacy & safety | Three names per platform; new `unsafe` only in existing COM patterns with `// SAFETY:` | ✅ |
| V. Idiomatic, learnable | Follows 012/014 patterns; journey explains compartments and IBus property types | ✅ |
| VI. Responsive | No I/O on the key path (compartments are read on change, as today) | ✅ |
| VII. Spec-driven | Spec (split recorded), plan, research R1–R8, contract, quickstart; journey 020 | ✅ |
| Small features first | ~10 tasks; demo: `text` → `tẽt` from each OS's menu | ✅ |
| CI on three OSes | Unchanged jobs; plus local cross-target clippy (R6) | ✅ |

Post-design re-check (after Phase 1): unchanged, no violations.

## Project Structure

### Documentation (this feature)

```text
specs/020-engine-options-windows-linux/
├── spec.md
├── plan.md              # this file
├── research.md          # R1–R8
├── data-model.md        # registry values, compartments, settings file
├── quickstart.md        # automated checks, W1–W6, L1–L6
├── contracts/menus.md   # both menus
└── checklists/requirements.md
```

### Source Code (repository root)

```text
crates/minuxkey-windows/src/
├── settings_store.rs        # CHANGED: registry names, number encodings for the 3 options
└── tsf/
    ├── mod.rs               # CHANGED: 3 compartment GUIDs
    ├── compartments.rs      # CHANGED: open/watch/load/save the 3 new compartments + registry values
    └── indicator.rs         # CHANGED: menu entries (check item, 2 radio groups, grayed hint)
crates/minuxkey-linux/src/
├── settings_store.rs        # CHANGED: 3 more lines
├── props.rs                 # CHANGED: PropType::Toggle, the new items, activate()
└── ibus/wire.rs             # CHANGED: toggle type number
docs/windows/manual-test.md, docs/linux/manual-test.md, docs/linux/README.md (menu), CONTRIBUTING.md (R6),
ROADMAP.md, docs/journey/020-engine-options-windows-linux.md, docs/journey/README.md
```

**Structure Decision**: no new module; each change sits where 012/014 put the existing
settings.

## Phase 0 / Phase 1 outputs

- [research.md](research.md), [data-model.md](data-model.md),
  [contracts/menus.md](contracts/menus.md), [quickstart.md](quickstart.md).

## Complexity Tracking

None.
