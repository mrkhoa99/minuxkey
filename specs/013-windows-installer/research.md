# Research: Windows Installer and Release (013)

Starting point: 012's research R4 (registration from Program Files), R5 (three architectures),
R10 (installer, default keyboard, device findings) and R11 (release workflow). This file records
what 013 decided on top of them. Sources were read on 2026-12-03.

## R1 — Installer tool: Inno Setup 6 on `windows-2025`

- **Decision**: Inno Setup 6 (012 R10). The `windows-2025` runner image lists **InnoSetup 6.7.1**
  (actions/runner-images, Windows2025-Readme). Jobs that run `ISCC` say `runs-on: windows-2025`
  instead of `windows-latest`, so a label change can't silently remove it.
- **`[Setup]`**:
  - `ArchitecturesAllowed=x64compatible or arm64`. `x64compatible` matches x64 Windows and
    Windows 11 on Arm (x64 emulation); `arm64` adds Windows 10 on Arm. 32-bit Windows matches
    neither, so Setup shows Inno's "not supported" message and exits (spec US1 scenario 6).
  - `ArchitecturesInstallIn64BitMode=x64compatible or arm64`: on an Arm64 PC, 64-bit mode is
    native Arm64, so `{sys}` and the 64-bit `regsvr32` are the Arm64 ones.
  - `PrivilegesRequired=admin` (012 R4: machine-wide registration), `MinVersion=10.0`.
  - A fixed `AppId` GUID, generated once (upgrades and the uninstall entry depend on it).
  - `AppVersion` passed by the build (`ISCC /DAppVersion=…`), from Cargo.toml.
  - `DefaultDirName={autopf}\MinuxKey`, `DisableDirPage=yes` (the folder is part of the
    contract: 012's developer scripts use it too).
  - `OutputBaseFilename=MinuxKey-{#AppVersion}-setup`.
- **Rejected** (012 R10): WiX/MSI, MSIX (can't register a TSF input method), NSIS.

## R2 — ARM64: an Arm64X pure forwarder

- **Problem** (012 R5): on an Arm64 PC, Arm64 and emulated x64 processes read the same
  `InprocServer32` path, but each must load a DLL of its own architecture.
- **Decision**: Microsoft's *Arm64X pure forwarder* (learn.microsoft.com/windows/arm/arm64x-build):
  a code-free `minuxkey.dll` whose exports forward to `minuxkey_arm64.dll` in Arm64 processes and
  to `minuxkey_x64.dll` in x64 ones. Built in `scripts/windows/build-forwarder.ps1` from the
  Arm64 developer environment, with the documented commands:
  ```
  cl /c /Foempty_arm64.obj empty.cpp
  cl /c /arm64EC /Foempty_x64.obj empty.cpp
  link /lib /machine:x64 /def:minuxkey_x64.def /out:minuxkey_x64.lib
  link /lib /machine:arm64 /def:minuxkey_arm64.def /out:minuxkey_arm64.lib
  link /dll /noentry /machine:arm64x /defArm64Native:minuxkey_arm64.def /def:minuxkey_x64.def
       empty_arm64.obj empty_x64.obj /out:minuxkey.dll minuxkey_arm64.lib minuxkey_x64.lib
  ```
  Each `.def` lists the four COM entry points (`DllGetClassObject`, `DllCanUnloadNow`,
  `DllRegisterServer`, `DllUnregisterServer`) as `Name = minuxkey_arm64.Name` (or `_x64`).
  `windows-2025` has the `VC.Tools.ARM64` and `VC.Tools.ARM64EC` components.
- **Registration through the forwarder** (Microsoft's page doesn't cover COM): `regsvr32` loads
  `minuxkey.dll`, which runs `minuxkey_arm64.dll`'s `DllRegisterServer`. That code writes its
  *own* path, `…\minuxkey_arm64.dll`, which x64 apps couldn't load. So `register.rs` writes the
  forwarder's path when it runs as `minuxkey_arm64.dll` or `minuxkey_x64.dll` and a
  `minuxkey.dll` sits beside it (a small pure function with unit tests). The profile's icon
  file stays the real DLL: the forwarder has no resources, and Windows reads icons as data,
  whatever the architecture.
- **Risk, verified in CI (R6)**: the loader must find `minuxkey_arm64.dll`/`minuxkey_x64.dll`
  next to the forwarder. COM loads `InprocServer32` DLLs with their own folder first in the
  search, and the three files share one folder.
- **Rejected**: one real Arm64X DLL (Rust's `arm64ec-pc-windows-msvc` plus an Arm64X link):
  newer tooling, harder to explain, and no gain for a COM server whose code is small;
  registering only the Arm64 DLL (x64 apps on Arm64 would have no MinuxKey).

## R3 — Per-user steps: one shared PowerShell script, run as the signed-in user

- **What is per user**: the language list entry, and the checkbox's three settings (default
  input method, per-window input, layout hot key), plus the install record (data-model.md).
  Everything else (files, COM class, TSF profile) is machine-wide.
- **Decision**: move the per-user logic out of `dev-install.ps1`/`dev-uninstall.ps1` into
  **`scripts/windows/user-setup.ps1`** (`-Install [-MakeDefault]` / `-Uninstall`), shipped in the
  installer as `{app}\user-setup.ps1`. The developer scripts call the same file, so the device-
  tested logic (012 `d3a76c9`) has one copy.
- **Running it as the right user**: the installer is elevated, and if a standard user typed an
  administrator's password, the elevated process's `HKCU` is the *administrator's*. Inno's
  `[Run]` flag **`runasoriginaluser`** runs a step as the signed-in user (it's the default for
  `postinstall` entries). So:
  - `[Run]` `powershell.exe … user-setup.ps1 -Install`, `runasoriginaluser`, no checkbox;
  - `[Run]` `… -Install -MakeDefault`, **`postinstall`** (a checkbox on the last page, ticked
    unless the `unchecked` flag is given), `runasoriginaluser`. Silent installs (`/SILENT`,
    `/VERYSILENT`) run postinstall entries without showing the page, so they get the default
    (ticked). The entry's `Check:` function skips it when the command line has
    **`/NODEFAULTKEYBOARD`**, the documented way to install silently without it (edge case
    "silent install").
  - Command line: `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File
    "{app}\user-setup.ps1" …` (Windows PowerShell 5.1 is part of Windows 10 and 11, with the
    `International` module; `Bypass` applies to this one process only).
- **Uninstall**: `[UninstallRun]` can't use `runasoriginaluser` (Inno: "Valid only in a [Run]
  section"), so `user-setup.ps1 -Uninstall` runs as the account that runs the uninstall. That
  is the signed-in user when they're an administrator, the common case. Over-the-shoulder
  elevation and other user accounts are documented: Windows ignores a language-list entry
  whose keyboard is gone, and the settings file explains how to undo the rest by hand.
- **Rejected**: doing the per-user steps in Inno Pascal (`[Code]`): the language list has no
  simple registry form (`Set-WinUserLanguageList` is the supported API), and two copies of the
  logic would drift.

## R4 — Upgrades while MinuxKey is loaded

- **Decision** (012 R10): in `[Code]` at `ssInstall`, rename each existing `minuxkey*.dll` in
  the install folders to `minuxkey*.dll.<n>.old` (allowed while loaded) and schedule each
  `.old` for deletion at the next restart (`RestartReplace(old, '')`, Inno's
  `MoveFileEx(MOVEFILE_DELAY_UNTIL_REBOOT)`). Then the new files copy without a locked-file
  prompt, and are registered again (`regserver`).
- `[Files]` flags: `ignoreversion` (always replace), `regserver` on the DLL apps load,
  `uninsrestartdelete` (in-use files go at the next restart on uninstall). Not
  `restartreplace`: it would delay the new version to a restart and prompt for one.
- Settings (`HKCU\Software\MinuxKey`) are never touched by the installer: kept on upgrade.
- Downgrade: Inno compares `AppVersion` in `InitializeSetup` against the installed version
  (from the uninstall key) and refuses an older one with a message (spec edge case).

## R5 — Replacing a developer install

- `dev-install.ps1` uses the same folder (`C:\Program Files\MinuxKey\{x64|arm64,x86}`), the same
  CLSID/profile and the same per-user values, so the installer's files and registration simply
  replace them. The installer also deletes a leftover developer `.old` file pattern via R4.
  The README says to use one route: developer scripts for development, the installer otherwise.

## R6 — CI: build the installer on every PR, install it on x64 and Arm64

- **x64 job** (`windows-2025`, the existing "windows" job grows):
  `scripts/windows/package.ps1` (build x64, x86, Arm64 DLLs; the forwarder; `ISCC`) →
  `MinuxKey-<v>-setup.exe` uploaded as a workflow artifact → `/VERYSILENT /SUPPRESSMSGBOXES
  /NORESTART` install → checks → silent uninstall → checks. Checks: the TSF profile exists
  (`check-profile`), the CLSID's `InprocServer32` is the installed path, MinuxKey is in the
  runner user's language list, an in-process COM create of MinuxKey's class succeeds from x64
  and x86 processes (a new `load-tip` example); after uninstall all are gone.
- **Arm64 job** (`windows-11-arm`, a GitHub-hosted Arm64 runner; generally available, with
  PowerShell 7 and Inno Setup on the image): downloads the installer artifact and the `load-tip`
  examples built for Arm64, x64 and x86, installs silently, and creates MinuxKey's class from
  each: this is the forwarder test (R2). If the Arm64 runner isn't available to the repository,
  the job is dropped and the Arm64 path becomes a documented manual check.
- The registration-only steps from 012 stay (they test the DLL without the installer).

## R7 — Release workflow: Windows job first, one publish (012 R11)

- **Decision**: a **`windows` job** in `release.yml` (`windows-2025`, no environment, no secrets,
  `contents: read`): `check-version.sh`, `cargo test --workspace --locked`,
  `scripts/windows/package.ps1`, upload `MinuxKey-<v>-setup.exe` as an artifact.
  The **macOS job** gets `needs: windows`, downloads it into `target/`, and the existing steps
  attest (one `subject-path` list, now with the `.exe`), checksum (`shasum -a 256`, same format)
  and publish all files in its one `gh release create`. The tap update follows as today.
- All-or-nothing (FR-002): the macOS job, which alone publishes, doesn't start unless the
  Windows job succeeded; and it publishes only after its own build. A Windows failure costs no
  `release` approval.
- **Release notes**: `docs/windows/release-notes.md` (Windows section) is appended to the macOS
  notes by the publish step (`sed` on both, then `cat`), so each platform's text lives with its
  docs.
- **Version**: the first release with both is **v0.2.0** (workspace version bump in this
  feature, after the device test).

## R8 — The checkbox wording

- Last page, checked by default: **"Use MinuxKey as my default keyboard (each window keeps its
  own keyboard; Windows' Ctrl+Shift keyboard switch is turned off)"**. It names the two side
  effects the device test found (012 R10 trade-off). The release notes explain them in full.
