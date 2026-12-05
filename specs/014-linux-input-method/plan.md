# Implementation Plan: Linux Input Method (IBus)

**Branch**: `014-linux-input-method` | **Date**: 2026-12-05 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/014-linux-input-method/spec.md`

## Summary

MinuxKey becomes an **IBus engine**: a small Rust program, `ibus-engine-minuxkey`, that
ibus-daemon starts and talks to over D-Bus.

- **Engine and logic**: the same engine and the same shared adapter logic as macOS and Windows
  (`minuxkey-core`, `minuxkey-frontend`: `Session`, `ToggleDetector`, settings names, About text).
  The Linux crate only translates IBus key events into `KeyInput`s and `ClientAction`s into IBus
  signals.
- **D-Bus without C**: the IBus protocol is spoken directly with `zbus` (pure Rust), so the Linux
  frontend has **no `unsafe` at all** and needs no system `-dev` packages (research R1, R2).
- **Display**: the word in progress is an underlined preedit; MinuxKey commits it itself on word
  end, focus loss and reset, so the end-of-word restore check always runs (R6).
- **Mode and menu**: an `InputMode` property gives GNOME's top-bar indicator **VI/EN**; radio
  items choose Telex/VNI and new/old tone style (R8).
- **Settings**: `~/.config/minuxkey/settings`, three `key=value` lines, written by a background
  thread (R10).
- **Install**: `scripts/linux/dev-install.sh` installs the program and IBus component file with
  `sudo` and restarts IBus (R11). The distributable package is 015.
- **CI**: the existing Linux jobs cover the new crate on x86_64; a new aarch64 job builds and
  tests it on ARM (R12).

## Technical Context

**Language/Version**: Rust stable, edition 2024, MSRV 1.85 (workspace). Targets
`x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu`.

**Primary Dependencies**:
- `zbus` 5.x (MIT), Linux-only: D-Bus connection, `#[interface]` objects, signals (R2). Its
  `zvariant` builds the IBus structures.
- Existing: `minuxkey-core`, `minuxkey-frontend`.
- No other new crates (settings parser and bus-address lookup are hand-written, R4, R10).

**Storage**: `~/.config/minuxkey/settings` (contracts/settings-file.md).

**Testing**: `cargo test` for the pure modules on every OS (`keymap`, `props`,
`settings_store`, `bus_address`) and the `wire` module on Linux; a manual checklist
`docs/linux/manual-test.md` on Ubuntu 24.04 (Wayland and X11) (constitution II).

**Target Platform**: Linux desktops running IBus 1.5 (Ubuntu 24.04 ships 1.5.29), X11 and
Wayland; GNOME is the tested desktop.

**Project Type**: platform frontend crate (a binary) in the Cargo workspace.

**Performance Goals**: key handling well under 1 ms in-process; the D-Bus round trip is local
(constitution VI).

**Constraints**: no I/O or long locks in `ProcessKeyEvent` (settings saved by a writer thread);
no typed text in logs or files; no network (D-Bus here is a local Unix socket to ibus-daemon).

**Scale/Scope**: one engine process per user session; one engine object per text field.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Status |
|---|---|---|
| I. Platform-agnostic core | All Vietnamese rules stay in `minuxkey-core`; key routing, toggle and settings names come from `minuxkey-frontend`; the Linux crate only maps keys and signals | ✅ |
| II. Test-first | Pure modules (`keymap`, `props`, `settings_store`, `bus_address`, `wire`) get table-driven tests written first; no engine change; manual checklist for the device | ✅ |
| III. Correct Vietnamese | Output is the engine's NFC text unchanged; restore runs on every commit path (R6) | ✅ |
| IV. Privacy & safety | No network (local D-Bus only); only three settings stored; no typed text in stderr; **no `unsafe`** (workspace `forbid` kept); `zbus` justified (R1, R2) and checked by `cargo deny` | ✅ |
| V. Idiomatic Rust | fmt, clippy `-D warnings`; no `unwrap`/`expect` on input paths; doc comments; new concepts (async/await, `Arc<Mutex<_>>`, channels, `cfg(target_os)`, attribute macros) explained and added to the journey | ✅ |
| VI. Responsive | No I/O in the key handler; `Mutex` held only to copy two small values | ✅ |
| VII. Spec-driven | Spec Kit flow; journey entry `docs/journey/014-linux-input-method.md` | ✅ |
| Small features first | ~14 tasks (below); split rule in R13 | ✅ |
| CI on 3 OSes | Existing jobs + `linux-arm64` | ✅ |

**Post-design re-check (after Phase 1)**: unchanged, all ✅. No Complexity Tracking entries.

## Project Structure

### Documentation (this feature)

```text
specs/014-linux-input-method/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── ibus-dbus.md
│   ├── settings-file.md
│   └── dev-install.md
├── checklists/requirements.md
└── tasks.md              # /speckit-tasks
```

### Source Code (repository root)

```text
crates/minuxkey-linux/                 # new crate, binary `ibus-engine-minuxkey`
├── Cargo.toml                         # zbus only under cfg(target_os = "linux"); [lints] workspace
├── data/minuxkey.xml.in               # IBus component template (contracts/dev-install.md)
└── src/
    ├── main.rs                        # args, settings load, connect, serve, wait (Linux);
    │                                  #   a "Linux only" message elsewhere
    ├── lib.rs                         # module docs, layers as in minuxkey-windows
    ├── keymap.rs                      # pure: keysym + state → KeyInput / Modifiers (R5)
    ├── props.rs                       # pure: the menu model, activate → Change (R8)
    ├── settings_store.rs              # pure: path + parse/format the settings file (R10)
    ├── bus_address.rs                 # pure: IBus address file path + parsing (R4)
    └── ibus/                          # #[cfg(target_os = "linux")]
        ├── mod.rs                     # run(): connection, factory, bus name
        ├── wire.rs                    # IBusText / IBusProperty / lists as zvariant values (R9)
        ├── factory.rs                 # org.freedesktop.IBus.Factory
        ├── engine.rs                  # org.freedesktop.IBus.Engine + .Service
        └── writer.rs                  # settings writer thread
scripts/linux/dev-install.sh           # R11
docs/linux/manual-test.md              # FR-015
docs/linux/README.md                   # build prerequisites, install, known limitations
.github/workflows/ci.yml               # + linux-arm64 job (R12)
```

**Structure Decision**: one new frontend crate, `crates/minuxkey-linux`, mirroring
`minuxkey-windows`: pure modules compiled and tested on every OS, the OS-specific part behind
`#[cfg(target_os = "linux")]`. Unlike Windows it is a program, not a library loaded into apps,
and it needs no `unsafe`. `minuxkey-core` and `minuxkey-frontend` are not changed (only the
crate description of `minuxkey-frontend` mentions Linux).

## Task outline (for `/speckit-tasks`)

1. Crate skeleton, `zbus` dependency, `cargo deny` passes, CI `linux-arm64` job.
2. `keymap` tests → implementation.
3. `settings_store` tests → implementation.
4. `props` tests → implementation.
5. `bus_address` tests → implementation.
6. `wire` tests → implementation.
7. Engine: key handling and preedit/commit (US1) + writer thread.
8. Factory, `Destroy`, `main`, bus name (US1 runnable).
9. Component template + `dev-install.sh` install/uninstall (US4).
10. Toggle + `InputMode` indicator (US2).
11. Menu: Telex/VNI, tone style, About (US3).
12. Password/PIN handling via `ContentType` (FR-011).
13. Docs: `docs/linux/README.md`, `docs/linux/manual-test.md`, README, ROADMAP status.
14. Device test on Ubuntu 24.04 (Wayland + X11), verify the R3/R6 **verify** items; journey entry.

## Complexity Tracking

None.
