# Implementation Plan: Windows Installer and Release

**Branch**: `013-windows-installer` | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/013-windows-installer/spec.md`

## Summary

One Inno Setup installer, `MinuxKey-<version>-setup.exe`, for x64 and Arm64 Windows 10/11. It
installs the three DLL builds (plus an Arm64X pure forwarder on Arm64) to
`C:\Program Files\MinuxKey`, registers them, and runs a shared per-user script as the signed-in
user: add MinuxKey to the language list, and (last-page checkbox, ticked) apply 012's
device-tested default-keyboard settings, recording what it changed so uninstall undoes only
that. Upgrades rename loaded DLLs instead of asking to close apps. CI builds and silently
installs it on x64 and Arm64 runners on every PR; the release workflow builds it in a new
Windows job that the macOS job waits for, so one tag publishes both platforms or neither.
v0.2.0 is the first such release.

## Technical Context

**Language/Version**: Rust stable (edition 2024, MSRV 1.85) for the DLL change and a CI example;
PowerShell 5.1 (scripts); Inno Setup 6 Pascal Script (`[Code]`); MSVC `cl`/`link` for the
forwarder; GitHub Actions YAML.

**Primary Dependencies**: no new Rust crates. Inno Setup 6.7 (preinstalled on `windows-2025`),
MSVC Arm64/Arm64EC tools (preinstalled). New actions: none (`actions/upload-artifact` and
`download-artifact`, pinned by SHA like the existing ones).

**Storage**: per-user registry values in `HKCU\Software\MinuxKey` (install record, data-model.md).

**Testing**: `cargo test` (the forwarder-path function in `register.rs`); CI silent
install/check/uninstall on `windows-2025` and `windows-11-arm`; the device checklist
(quickstart Q3).

**Target Platform**: Windows 10 and 11, x64 and Arm64; release built on GitHub runners.

**Project Type**: desktop input method: installer, packaging scripts, CI/release workflows.

**Performance Goals**: no typing-path change. Installer: install or upgrade in under a minute.

**Constraints**: no network access or telemetry (constitution IV); no secrets in the Windows
jobs; the per-user steps must run as the signed-in user, not an elevating administrator; no
"close your apps" prompt on upgrade.

**Scale/Scope**: one installer file per release; about 13 tasks.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status |
|---|---|
| I. Platform-agnostic core | ✅ `minuxkey-core` untouched. |
| II. Test-first engine | ✅ No engine change. The one Rust logic change (forwarder path) gets unit tests first; the installer has CI checks and a manual checklist (quickstart Q3). |
| III. Correct Vietnamese | ✅ No change. |
| IV. Privacy & safety | ✅ The installer downloads nothing and never sees typed text; per-user changes are limited to the documented values and undone on uninstall. `unsafe` stays in `src/tsf/`; `load-tip` uses the crate's safe helpers or carries `// SAFETY:` comments. No new crates (`cargo deny` unchanged). Windows jobs get no secrets. |
| V. Idiomatic, learnable Rust | ✅ Small pure function; `fmt`/`clippy -D warnings`. The journey explains Arm64X, Inno, and `runasoriginaluser`. |
| VI. Responsive | ✅ No change to key handling. |
| VII. Spec-driven | ✅ This flow; `docs/journey/013-windows-installer.md`. |
| Small features first (≤ 15 tasks) | ✅ ~13 tasks; if more, the release-workflow part splits off (spec Assumptions). |
| CI on three OSes | ✅ Kept; two Windows installer jobs added. |

Post-design re-check: ✅ no violations (no Complexity Tracking needed).

## Project Structure

### Documentation (this feature)

```text
specs/013-windows-installer/
├── plan.md
├── research.md          # R1 Inno, R2 Arm64X forwarder, R3 per-user script, R4 upgrades,
│                        # R5 dev install, R6 CI, R7 release workflow, R8 checkbox text
├── data-model.md        # files, registration, per-user state, install record, release assets
├── quickstart.md        # CI, local build, device test, release check
├── contracts/
│   ├── installer.md     # the setup.exe's behavior (supersedes 012 contracts/installer.md)
│   ├── user-setup.md    # the shared per-user PowerShell script
│   └── release.md       # package.ps1, CI jobs, release workflow
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
crates/minuxkey-windows/
├── src/tsf/register.rs          # InprocServer32 = forwarder path when run as minuxkey_{arm64,x64}.dll
└── examples/load-tip.rs         # new: CoCreateInstance(CLSID_MINUXKEY), for CI
packaging/windows/
├── minuxkey.iss                 # new: Inno Setup script ([Setup], [Files], [Run], [UninstallRun], [Code])
└── forwarder/                   # new: minuxkey_arm64.def, minuxkey_x64.def, empty.cpp
scripts/windows/
├── user-setup.ps1               # new: per-user install/uninstall (from dev-install/dev-uninstall)
├── build-forwarder.ps1          # new: links the Arm64X forwarder
├── package.ps1                  # new: DLLs + forwarder + ISCC → target\MinuxKey-<v>-setup.exe
├── dev-install.ps1              # calls user-setup.ps1
└── dev-uninstall.ps1            # calls user-setup.ps1
.github/workflows/
├── ci.yml                       # windows job: package + install test; new windows-arm64 job
└── release.yml                  # new windows job; macos needs it, attests and publishes the .exe
docs/
├── windows/release-notes.md     # new: Windows section of the release notes
├── windows/manual-test.md       # installer rows
└── journey/013-windows-installer.md
README.md, CONTRIBUTING.md, ROADMAP.md, Cargo.toml (0.2.0)
```

**Structure Decision**: packaging inputs live under `packaging/windows/` beside the existing
`packaging/homebrew/`; scripts under `scripts/windows/` beside `scripts/macos/`. The per-user
logic moves into one script used by both the installer and the developer scripts (research R3).

## Complexity Tracking

No violations.
