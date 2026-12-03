# Implementation Plan: Windows Input Method and Installer

**Branch**: `012-windows-input-method` | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/012-windows-input-method/spec.md`

## Summary

MinuxKey becomes a Windows **Text Services Framework input method** (a COM DLL that Windows loads
into each app), listed under Vietnamese on Windows 10 and 11.

- **Engine and logic**: it types through the same engine as macOS. The macOS adapter's pure
  logic moves into a new shared crate, `minuxkey-frontend`, so both OSes follow one
  implementation:
  - key routing (`Session`);
  - Ctrl+Shift detection (`ToggleDetector`);
  - the settings strings.
- **Display**: words in progress are underlined through TSF composition and a display attribute.
- **Mode and menu**: an input-mode item in the taskbar indicator shows VI/EN and holds the
  on/off, Telex/VNI and tone-style menu.
- **Settings**: shared across apps through TSF global compartments, and persisted in
  `HKCU\Software\MinuxKey`.
- **Builds**: x64, ARM64 and 32-bit x86, all cross-compiled on one Windows CI runner.
- **Installer and release**: an Inno Setup installer registers the DLLs per machine (with an
  Arm64X forwarder on ARM64), and the release workflow attaches it to the same GitHub release as
  the macOS files.

The work is expected to exceed the constitution's task limit, so **the installer and release
(US4–US5) split into feature 013** at `/speckit-tasks` (research R14). 012 delivers typing,
on/off and settings with a developer install.

## Technical Context

**Language/Version**: Rust stable, edition 2024, MSRV 1.85 (workspace). Targets:
`x86_64-pc-windows-msvc`, `i686-pc-windows-msvc`, `aarch64-pc-windows-msvc`.

**Primary Dependencies**:
- `windows` 0.101 and `windows-core` 0.101 (Microsoft's bindings, with `#[implement]` for COM;
  R2), Windows-only.
- `embed-resource` 3.0 (build-time: icons and the version resource; R9), Windows-only.
- Existing: `minuxkey-core`.
- New workspace crate: `minuxkey-frontend` (R3).
- Installer: Inno Setup 6.7 (preinstalled on the CI runner, R10).
- Arm64X forwarder: the MSVC linker (R5).

**Storage**: `HKCU\Software\MinuxKey`: `Enabled`, `InputMethod`, `ToneStyle`. No typed text, ever
(R8).

**Testing**:
- `cargo test --workspace` on all three OSes (frontend logic, Windows key classification and
  settings encoding).
- Windows CI: clippy for three targets, plus a `regsvr32` registration smoke test (R12).
- A manual checklist in `docs/windows/manual-test.md`.

**Target Platform**: Windows 10 and 11, on x64 and ARM64 PCs, in 64-bit and 32-bit apps (and x64
apps emulated on ARM64 Windows 11).

**Project Type**: A desktop input method (an in-process COM DLL) plus an installer.

**Performance Goals**: no visible delay per key (SC-003). The engine is < 1 ms p99 (benchmarked
since 001); the adapter adds no I/O or blocking in the key path (R6, R8).

**Constraints**:
- No network, no logging of keys (constitution IV).
- `unsafe` only in `minuxkey-windows/src/tsf/`, with `// SAFETY:` comments.
- Works in app containers: the files live in Program Files (R4).
- An unsigned installer (FR-016).

**Scale/Scope**:
- One DLL of about 1,500 lines of Rust (comparable to macOS's 1,700, of which about 800 move to
  the shared crate).
- One Inno script, one PowerShell developer script, CI and release workflow changes.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | How this plan complies | Status |
|---|---|---|
| I. Platform-agnostic core | The Windows code classifies keys and applies `ClientAction`s; all Vietnamese rules stay in `minuxkey-core`. The shared routing moves to `minuxkey-frontend`, which is OS-free too. | ✅ |
| II. Test-first | `minuxkey-frontend` keeps the existing session and toggle tests (moved, still run first in CI). New `keymap` tests for virtual keys are written before the code. A registration smoke test. A manual checklist for the TSF glue (the frontend minimum). | ✅ |
| III. Correct Vietnamese | Same engine, NFC output; the SC-001 cross-check uses the macOS test words. | ✅ |
| IV. Privacy and safety | No network. Only on/off, method and tone are stored. No logging in the key path. `unsafe` confined to `tsf/` with SAFETY comments. New dependencies are justified (R2) and `cargo deny` is checked. | ✅ |
| V. Idiomatic, learnable Rust | `#[implement]` instead of hand-written vtables. `RefCell` for COM `&self` state, explained in the journey. No `unwrap` in input paths. COM failures are mapped to a typed error. | ✅ |
| VI. Responsive | The key path has no registry, file or lock (R8). Global compartments push settings changes. | ✅ |
| VII. Spec-driven | Full flow. Journey entry `docs/journey/012-windows-input-method.md`. | ✅ |
| Technology constraints | `crates/minuxkey-windows` matches the constitution's layout. `minuxkey-frontend` is a shared crate this spec requires (R3). | ✅ |
| Small features first | About 19 tasks for the whole spec → split: 012 = US1–US3, 013 = US4–US5 (R14). Each half ends with something runnable: typing in Notepad (012), an installer on a release (013). | ✅ after the split |

Re-check after Phase 1: the design adds no new principles concerns. The contracts keep all
Vietnamese logic out of `minuxkey-windows`. ✅

## Project Structure

### Documentation (this feature)

```text
specs/012-windows-input-method/
├── plan.md              # This file
├── research.md          # R1–R14
├── data-model.md        # Settings, KeyInput (Windows), registration, installer
├── quickstart.md        # Validation W1–W8
├── contracts/
│   ├── frontend.md      # minuxkey-frontend API (moved from macOS)
│   ├── tip.md           # What Windows sees: CLSID, profile, categories, indicator, menu, keys
│   └── installer.md     # Installer and release files (013 builds it)
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
crates/
├── minuxkey-core/                # unchanged
├── minuxkey-frontend/            # NEW (R3): pure, every OS
│   └── src/{lib.rs, session.rs, toggle.rs, settings.rs}
├── minuxkey-macos/               # uses minuxkey-frontend; keeps keymap.rs (macOS key codes) and imk/
└── minuxkey-windows/             # NEW
    ├── Cargo.toml                # cdylib; windows deps only on cfg(windows)
    ├── build.rs                  # embed-resource on Windows
    ├── res/{minuxkey.rc, vi.ico, en.ico}
    └── src/
        ├── lib.rs                # stub on non-Windows; on Windows: the four Dll* exports
        ├── keymap.rs             # pure: virtual key + typed char → KeyInput (tested everywhere)
        ├── settings_store.rs     # pure: registry value ↔ Settings encoding
        └── tsf/                  # unsafe allowed here only
            ├── mod.rs            # GUIDs, error type, DLL module handle
            ├── register.rs       # DllRegisterServer / DllUnregisterServer (R4)
            ├── class_factory.rs
            ├── tip.rs            # ITfTextInputProcessorEx + thread-manager / text-edit sinks
            ├── keys.rs           # ITfKeyEventSink → Session
            ├── composition.rs    # edit sessions applying ClientAction (R6)
            ├── display_attr.rs   # underline (R7)
            ├── indicator.rs      # GUID_LBI_INPUTMODE button + menu (R9)
            └── compartments.rs   # global compartments + registry persistence (R8)
scripts/windows/
├── dev-install.ps1               # build three targets, copy to Program Files, regsvr32 (admin)
├── dev-uninstall.ps1
└── make-icons.py                 # draws VI/EN .ico (stdlib only)
docs/windows/manual-test.md       # checklist (Notepad, WordPad/Word, browser, terminal, password)
.github/workflows/ci.yml          # Windows: three-target clippy + registration smoke test
# 013 (after the split): packaging/windows/minuxkey.iss, scripts/windows/forwarder/*.def,
# scripts/windows/package.ps1, release.yml windows job.
```

**Structure Decision**: a new shared crate `minuxkey-frontend`, plus a new frontend crate
`minuxkey-windows` mirroring `minuxkey-macos` (pure modules at the top, OS glue in one
`unsafe`-allowed module). The installer files arrive with 013.

## Complexity Tracking

| Exception | Why needed | Simpler alternative rejected because |
|---|---|---|
| A third shared crate (`minuxkey-frontend`) | Both frontends need identical key routing and toggle behavior (spec "as on macOS") | Copying `session.rs` into the Windows crate would let the two OSes drift. A module inside `minuxkey-core` would break principle I's "core = engine only" boundary. |
| An Arm64X forwarder built with the MSVC linker (013) | x64 and ARM64 apps share one registry path on ARM64 Windows (R5) | No pure-Cargo way to produce an Arm64X image. ARM64EC Rust builds are less mature. |
