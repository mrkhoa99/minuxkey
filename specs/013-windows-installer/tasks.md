---
description: "Task list for feature 013 — Windows installer and release"
---

# Tasks: Windows Installer and Release

**Input**: Design documents from `specs/013-windows-installer/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/installer.md](contracts/installer.md), [contracts/user-setup.md](contracts/user-setup.md), [contracts/release.md](contracts/release.md), [quickstart.md](quickstart.md)

**Tests**:
- **Rust**: the forwarder-path function (research R2) gets unit tests **first**, run on every OS.
- **Installer and scripts**: checked by CI's silent install/check/uninstall on x64 and Arm64
  (T008, T010) and the device checklist (quickstart Q3, T013).
- All 001–012 tests keep passing.

**Organization**: grouped by user story. Budget ≤ 15 tasks (this list: 14).

**Checking from macOS**: Rust changes with `cargo clippy -p minuxkey-windows --target
{x86_64,i686,aarch64}-pc-windows-msvc`. PowerShell, Inno Setup and the forwarder only run on
Windows: CI is the first place they run (push early, read the job logs).

**Maintainer steps (not agent tasks)**: run quickstart Q3 on the Windows laptop and report (T013);
merge; then the v0.2.0 tag (T014).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: user story from spec.md (US1–US3)

---

## Phase 1: Setup

- [X] T001 [P] Write the **forwarder inputs** in `packaging/windows/forwarder/`:
  `minuxkey_arm64.def` and `minuxkey_x64.def` (`EXPORTS` with `DllGetClassObject`,
  `DllCanUnloadNow`, `DllRegisterServer`, `DllUnregisterServer` = `minuxkey_arm64.<name>` /
  `minuxkey_x64.<name>`) and an empty `empty.cpp` with a one-line comment (research R2).

---

## Phase 2: Foundational (blocks all stories)

- [X] T002 **Forwarder-aware registration, tests first** in
  `crates/minuxkey-windows/src/tsf/register.rs`: a pure function
  `inproc_server_path(module: &Path, forwarder_exists: impl Fn(&Path) -> bool) -> PathBuf`
  (or the UTF-16 equivalent the code already uses) that returns the sibling `minuxkey.dll` when
  the module's file name is `minuxkey_arm64.dll` or `minuxkey_x64.dll` (case-insensitive) and
  that sibling exists; otherwise the module path. Unit tests first (`#[cfg(test)]`, the pure part
  compiled on every OS: put it in a non-`cfg(windows)` module, e.g.
  `crates/minuxkey-windows/src/forwarder.rs`): x64 install path unchanged, arm64 → forwarder,
  x64-under-arm64 → forwarder, no sibling → unchanged, other names unchanged. Then use it for
  `InprocServer32` in `register_class`; the profile's icon file stays `module_path()` (comment
  why). Update 012's `contracts/tip.md` note and the module docs. Clippy for all three targets.
- [X] T003 [P] **`scripts/windows/user-setup.ps1`** per contracts/user-setup.md: `-Install`,
  `-MakeDefault`, `-Uninstall`; the logic moved from `dev-install.ps1`/`dev-uninstall.ps1`
  (012 `d3a76c9`) unchanged in behavior, plus: never overwrite an existing
  `PreviousLayoutHotkey`; restore the hot key only if it's still `3`; remove the leftover
  `Run\MinuxKey` value; exit 1 with a message on failure. Then make `dev-install.ps1`
  (`-MakeDefault` passes through) and `dev-uninstall.ps1` call it with
  `powershell.exe -NoProfile -ExecutionPolicy Bypass -File` (as the current user: document that
  the dev scripts run elevated as the signed-in admin).
- [X] T004 [P] **`scripts/windows/build-forwarder.ps1`** (research R2): parameters for the Arm64
  and x64 DLL folders and the output folder; enters the MSVC Arm64 developer environment if `cl`
  isn't on `PATH` (via `vswhere` → `Launch-VsDevShell.ps1 -Arch arm64 -HostArch amd64`); runs the
  documented `cl`/`link /lib`/`link /dll /noentry /machine:arm64x` commands in a temp folder;
  output `minuxkey.dll` (forwarder) next to copies named `minuxkey_arm64.dll` and
  `minuxkey_x64.dll`. Fails with a clear message if a tool is missing.

**Checkpoint**: registration writes the right path for every layout; the per-user logic and the
forwarder build exist as scripts.

---

## Phase 3: User Story 1 — Install MinuxKey and start typing (P1) 🎯 MVP

**Goal**: one installer for x64 and Arm64 that installs, registers, adds the keyboard and offers
the default-keyboard checkbox.

**Independent test**: CI installs the artifact silently and the checks pass (T008); quickstart
Q3 steps 1–5 and 8 on the laptop.

- [X] T005 [US1] **`packaging/windows/minuxkey.iss`** per contracts/installer.md and research
  R1, R3, R8: `[Setup]` (fixed new `AppId` GUID, `AppVersion={#AppVersion}`, publisher,
  `ArchitecturesAllowed`/`ArchitecturesInstallIn64BitMode=x64compatible or arm64`,
  `PrivilegesRequired=admin`, `MinVersion=10.0`, `{autopf}\MinuxKey`, `DisableDirPage=yes`,
  `OutputBaseFilename=MinuxKey-{#AppVersion}-setup`, `OutputDir` = `target`, license page from
  `LICENSE-MIT`, `UninstallDisplayIcon` = the leaf); `[Files]` with `Check: IsArm64`/
  `not IsArm64` for `x64\` vs `arm64\` (forwarder + two DLLs), `x86\` with `32bit`, `regserver`
  on each DLL apps load, `ignoreversion uninsrestartdelete`; `user-setup.ps1` and licenses;
  `[Run]` `user-setup.ps1 -Install` (`runasoriginaluser runhidden`) and the postinstall
  checkbox entry `-Install -MakeDefault` with research R8's text and `Check:
  not HasNoDefaultKeyboardSwitch` (`/NODEFAULTKEYBOARD`); `[UninstallRun]` `-Uninstall`
  (`runhidden`, `RunOnceId`). Comments explain each section for a first-time reader.
- [X] T006 [US1] **`scripts/windows/package.ps1`** per contracts/release.md: reads the version
  from Cargo.toml (same rule as `check-version.sh`), builds the three targets
  (`--release --locked`, `rustup target add` first), stages
  `target\windows-package\{x64,x86,arm64}\` (arm64 via `build-forwarder.ps1`), finds `ISCC.exe`
  (`PATH`, then `${env:ProgramFiles(x86)}\Inno Setup 6`), compiles with `/DAppVersion=…`
  `/DStageDir=…`, and prints the output path. Non-zero exit on any failure.
- [X] T007 [P] [US1] **`crates/minuxkey-windows/examples/load-tip.rs`**: `CoInitializeEx`,
  `CoCreateInstance::<IUnknown>(&CLSID_MINUXKEY, None, CLSCTX_INPROC_SERVER)`; exit 0 on
  success, 1 if it fails (prints the HRESULT and the process architecture); non-Windows `main`
  that exits 2 like `check-profile`. `unsafe` blocks with `// SAFETY:` comments.
- [X] T008 [US1] **CI x64 install test** in `.github/workflows/ci.yml`: the `windows` job moves
  to `runs-on: windows-2025`, keeps the 012 registration test, then runs `package.ps1`, builds
  `load-tip` for x86_64, i686 and aarch64, uploads `windows-installer` (the `.exe`) and
  `load-tip` builds as artifacts (`actions/upload-artifact`, pinned SHA), installs with
  `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LOG=…`, checks (contracts/release.md: profile,
  `InprocServer32` path in both registry views, tip in the runner's `vi` language, `load-tip`
  x64 and x86 exit 0), uninstalls (`unins000.exe /VERYSILENT …`), checks they're gone, and
  prints the Inno logs on failure.

**Checkpoint**: an installer that CI builds, installs and removes on x64.

---

## Phase 4: User Story 2 — Update and uninstall (P2)

**Goal**: upgrades without "close your apps", downgrades refused, uninstall undoes only what was
changed.

**Independent test**: quickstart Q3 steps 6–7 (repair keeps VNI; uninstall restores the three
settings); CI's uninstall checks (T008).

- [X] T009 [US2] **Upgrade and downgrade logic** in `packaging/windows/minuxkey.iss` `[Code]`
  (research R4): `InitializeSetup` reads the installed version from the uninstall key
  (`{AppId}_is1`, `DisplayVersion`) and refuses an older installer with a message (silent: exit
  code non-zero, no change); `CurStepChanged(ssInstall)` renames every existing
  `minuxkey*.dll` in `{app}\x64`, `{app}\arm64`, `{app}\x86` to `<name>.<timestamp>.old` and calls
  `RestartReplace(old, '')`; also deletes stale `*.old` files a developer install left when
  possible. In T008's CI job, install the same `.exe` a second time (repair) before the
  uninstall, and run the checks again.

**Checkpoint**: repair and uninstall verified in CI; upgrade-while-loaded verified on the device
(quickstart Q3 step 6 with Notepad open).

---

## Phase 5: User Story 3 — Publish Mac and Windows from one tag (P2)

**Goal**: one tag publishes both platforms or neither, with checksums and attestations; the
Arm64 path is tested in CI.

**Independent test**: CI's `windows-arm64` job passes; on the v0.2.0 tag, quickstart Q4.

- [X] T010 [US3] **CI Arm64 job** `windows-arm64` in `.github/workflows/ci.yml` (research R6):
  `runs-on: windows-11-arm`, `needs: windows`, downloads both artifacts, silent install, runs
  `load-tip` for aarch64, x86_64 (emulated) and i686 (all must exit 0), checks `InprocServer32`
  points at `arm64\minuxkey.dll` (the forwarder), silent uninstall. Add it to `ci`'s `needs`.
- [X] T011 [US3] **Release workflow** `.github/workflows/release.yml` per contracts/release.md: a
  `windows` job (`windows-2025`, `contents: read`, no environment) running `check-version.sh`
  (in Git Bash), `cargo test --workspace --locked`, `package.ps1`, and uploading
  `windows-installer`; the `macos` job gets `needs: windows`, downloads it into `target/`, adds
  `target/MinuxKey-*-setup.exe` to the attestation `subject-path`, writes its `.sha256` with
  `shasum -a 256`, appends `docs/windows/release-notes.md` to the notes (`@VERSION@` replaced),
  and passes the `.exe` and its `.sha256` to `gh release create`. Update the header comment
  (files published, Windows job, no secrets in it).
- [X] T012 [P] [US3] **Release notes and docs**: new `docs/windows/release-notes.md` (FR-009:
  install, SmartScreen "More info → Run anyway" and why, the checkbox and its two side effects,
  verifying with `Get-FileHash` and `gh attestation verify`, adding the keyboard by hand,
  Ctrl+Shift note, uninstall, removing settings with `reg delete HKCU\Software\MinuxKey /f`,
  `/VERYSILENT` and `/NODEFAULTKEYBOARD`); README "Use it on Windows" → the installer (dev
  scripts move to CONTRIBUTING); `docs/windows/manual-test.md` installer rows (quickstart Q3);
  CONTRIBUTING (building the installer locally, quickstart Q2); 012's `contracts/installer.md`
  points to 013's.

---

## Phase 6: Polish & release

- [X] T013 **Device test and journey**: the maintainer runs quickstart Q3 with the CI-built
  installer and reports; record results in `docs/windows/manual-test.md`; write
  `docs/journey/013-windows-installer.md` (commands run, decisions R1–R8, Rust concepts: `Path`
  and file-name matching, pure functions for testability; Inno `runasoriginaluser`; Arm64X) and
  its row in `docs/journey/README.md`; ROADMAP 013 ✅ (after the device test).
- [ ] T014 **v0.2.0**: bump the workspace version to 0.2.0 (`Cargo.toml`, `Cargo.lock`) as the
  last commit of the PR, after T013 passes; after merge the maintainer approves the tag push and
  the release; verify quickstart Q4 (8 files, checksums, attestations, notes).

---

## Dependencies & Execution Order

- T001 → T004 (inputs) → T006.
- T002, T003 are independent; both before T005 (the installer ships `user-setup.ps1` and
  registers through the forwarder-aware code).
- T005 → T006 → T008 → T009 (extends T008's job) → T010 → T011.
- T007 [P] any time before T008. T012 [P] any time after T005.
- T013 after T008–T011 are green; T014 last.
- Stories: US1 (T005–T008) is the MVP; US2 (T009) extends the same installer; US3 (T010–T012)
  needs the installer artifact.

## Parallel Example

```text
Together: T001 (forwarder .def files), T002 (register.rs + tests), T003 (user-setup.ps1), T007 (load-tip)
Then:     T004 (build-forwarder.ps1) → T005 (minuxkey.iss) → T006 (package.ps1) → T008 (CI)
Docs:     T012 alongside T009–T011
```

## Implementation Strategy

1. **MVP (US1)**: T001–T008: a CI-built installer that installs and uninstalls on x64. Push
   early: PowerShell, Inno and the forwarder first run in CI.
2. **US2**: T009: upgrades, repair, downgrade refusal.
3. **US3**: T010–T012: Arm64 CI, the release workflow, release notes.
4. **Ship**: T013 device test, T014 v0.2.0.
