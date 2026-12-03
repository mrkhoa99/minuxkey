# Research: Windows input method and installer (012)

Sources checked on 2026-12-03:
- Microsoft's IME requirements:
  https://learn.microsoft.com/en-us/windows/apps/develop/input/input-method-editor-requirements
- The Arm64X build guide: https://learn.microsoft.com/en-us/windows/arm/arm64x-build
- Inno Setup's help pages: ArchitecturesAllowed, ArchitecturesInstallIn64BitMode, AppId,
  [Files] flags, architecture identifiers.
- The GitHub `windows-2025` runner image readme (image 20261124).
- crates.io, for current versions.

Items marked **verify on device** can only be confirmed on the maintainer's Windows laptop.

## R1 — What kind of Windows input method

- **Decision**: a **Text Services Framework (TSF) text input processor (TIP)**: an in-process
  COM server DLL that Windows loads into each app that has keyboard focus.
- **Rationale**:
  - Microsoft: "Use the Text Services Framework (TSF) to implement IMEs… the system blocks IMEs
    that are implemented by using Input Method Manager (IMM32)."
  - TSF is the only route that works in classic desktop apps, modern (immersive) apps and the
    Start/search box.
  - It gives composition (the underlined word) and the taskbar input indicator.
- **Alternatives rejected**:
  - A global keyboard hook plus `SendInput`, the way Unikey and EVKey work. It types by
    simulating keys:
    - it can't show an underlined word in progress (spec FR-007);
    - it races with fast typing (SC-001);
    - it isn't a "keyboard" Windows lists under Vietnamese (FR-001).
  - IMM32: blocked by Windows in modern apps.

## R2 — Rust bindings

- **Decision**: Microsoft's **`windows`** crate (0.101) for the Win32 and TSF APIs, with
  **`windows-core`** and its `#[implement]` macro to define COM objects in Rust.
- **Rationale**:
  - It's Microsoft-maintained and generated from Windows' own metadata, so every TSF interface
    is there (`ITfTextInputProcessorEx`, `ITfKeyEventSink`, `ITfCompositionSink`, …).
  - `#[implement]` writes the COM plumbing: reference counting, `QueryInterface`, vtables.
  - It plays the same role `objc2` plays for macOS (005 R2).
- **Features**: only the namespaces we need:
  - `Win32_UI_TextServices`
  - `Win32_System_Com`
  - `Win32_System_Registry`
  - `Win32_UI_WindowsAndMessaging`
  - `Win32_Foundation`
  - `Win32_System_LibraryLoader`
  - `Win32_Graphics_Gdi` (icons)
- **Other crates**:
  - `embed-resource` (3.0, build-time only) compiles the `.rc` file holding the icons and the
    version resource (R9).
  - No registry crate is needed: `windows` covers the registry API.
  - All of these are MIT/Apache-2.0, and `cargo deny` stays green (verified in the PR).
- **Alternative rejected**:
  - `winapi`: unmaintained, and has no COM-implementation support.
  - Hand-written vtables: hundreds of lines of `unsafe` with no benefit.

## R3 — Sharing the macOS adapter logic (`minuxkey-frontend` crate)

- **Finding**: `crates/minuxkey-macos` already has pure, OS-free modules, tested on every OS:
  - `session.rs`: `Session`, `KeyInput`, `ClientAction`, `Response`. This is the key routing
    between the app and the engine.
  - `keymap.rs::ToggleDetector`: Ctrl+Shift pressed and released alone.
  - `settings.rs`: `Settings::from_saved`, with the strings `telex`/`vni` and `new`/`old`.

  Windows needs exactly this behavior (spec FR-002–FR-010: "as on macOS").
- **Decision**: move them into a new library crate, **`crates/minuxkey-frontend`**. Both
  frontends depend on it, and the move keeps the existing tests. Only the per-OS key
  classification stays in each frontend:
  - macOS key codes;
  - Windows virtual keys (R6).
- **Rationale**: one implementation of "when does a word end, what does Backspace do, when is
  it a toggle" means the two OSes can't drift apart. The constitution allows shared crates
  "added only when a spec requires them", and this spec requires identical behavior.
- **Note**: macOS's `ToggleDetector` takes a timestamp in seconds (`f64`). The shared one keeps
  that; Windows passes its key-event time converted to seconds.

## R4 — Registration, install location, administrator rights

- **Findings**:
  - Microsoft: register with `ITfInputProcessorProfileMgr::RegisterProfile` and
    `ITfCategoryMgr::RegisterCategory`, and "don't write registry entries directly" for TSF.
  - The COM class itself (CLSID → DLL path) is ordinary COM registration in
    `HKLM\Software\Classes`.
  - Files read from an app container (modern apps, the search box) must be "under the Program
    Files or Windows directories".
  - TSF's profile store is machine-wide.
- **Decision**: **install per machine**: the installer asks for administrator approval once, and
  the DLLs go in `C:\Program Files\MinuxKey\`. The spec allows this: "asking for
  administrator approval only if Windows requires it". The DLL registers itself:
  - **`DllRegisterServer`**:
    - writes the CLSID's `InprocServer32` (path, `ThreadingModel=Apartment`);
    - calls `RegisterProfile` for Vietnamese (LANGID `0x042A`), with the icon from the DLL
      (R9);
    - calls `RegisterCategory` for:
      - `GUID_TFCAT_TIP_KEYBOARD`
      - `GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER`
      - `GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT`
      - `GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT`
      - `GUID_TFCAT_TIPCAP_UIELEMENTENABLED`
  - **`DllUnregisterServer`** undoes all of it.

  The installer (R10) and the developer script call these through `regsvr32`.
- **Rejected**: a per-user install (`HKCU\Software\Classes`, files in `%LOCALAPPDATA%`). App
  containers can't read there, and TSF's profiles are machine-wide, so MinuxKey would be
  missing in the search box and modern apps. **Verify on device**: modern apps and the search
  box work from Program Files.

## R5 — Three CPU architectures (spec Q2, FR-001)

Each app process loads the DLL built for its own architecture.

| PC | App processes | DLLs installed |
|---|---|---|
| x64 | x64 apps, 32-bit x86 apps | `x64\minuxkey.dll`, `x86\minuxkey.dll` |
| ARM64 Windows 11 | ARM64 apps, x64 apps (emulated), x86 apps (emulated) | ARM64X forwarder + `arm64\` + `x64\` DLLs, `x86\minuxkey.dll` |
| ARM64 Windows 10 | ARM64 apps, x86 apps (emulated); no x64 emulation | as Windows 11 (the forwarder's x64 half is just never used) |

- **32-bit**:
  - The x86 DLL registers its CLSID in the 32-bit registry view (`regsvr32` from `SysWOW64`).
  - 32-bit apps look there; 64-bit apps look in the 64-bit view.
  - `RegisterProfile` is shared and harmless to repeat.
- **ARM64**:
  - x64 and ARM64 processes share one registry view, so one `InprocServer32` path must work
    in both.
  - Microsoft's answer is an **Arm64X pure forwarder** DLL: a small DLL with no code, whose
    exports point to `minuxkey_arm64.dll` in ARM64 processes and to `minuxkey_x64.dll` in x64
    ones.
  - It's built with the MSVC linker:
    `link /dll /noentry /machine:arm64x /defArm64Native:arm64.def /def:x64.def …`.
  - The exports are the four COM entry points:
    - `DllGetClassObject`
    - `DllCanUnloadNow`
    - `DllRegisterServer`
    - `DllUnregisterServer`
  - The `windows-2025` runner has the ARM64 and ARM64EC MSVC toolsets.
- **Rust targets**:
  - `x86_64-pc-windows-msvc`
  - `i686-pc-windows-msvc`
  - `aarch64-pc-windows-msvc`

  All are Tier 1 or 2, and all are cross-compiled on one x64 Windows runner.
- **Rejected**:
  - Separate ARM64 and x64 registrations: impossible, because the registry view is shared.
  - An ARM64EC build: it would load in both process types, but it's less mature in Rust and
    harder to explain. The forwarder lets us keep three ordinary builds.
- **Verify on device**:
  - The forwarder in both process types: needs an ARM64 PC. If none is available, this stays
    **unverified on ARM64** and is documented that way in the release notes.
  - x64 and x86 on the maintainer's laptop.

## R6 — Keys, composition and committing

- **Key sink**: `ITfKeystrokeMgr::AdviseKeyEventSink`.
  - `OnTestKeyDown`/`OnKeyDown` classify the key, then feed `minuxkey-frontend::Session`.
  - Keys go to the session only when MinuxKey is on and the key has no Ctrl, Alt or Win
    modifier (FR-006).
  - `pfEaten` answers the session's `consumed`.
  - `OnTestKeyDown` must give the same answer as `OnKeyDown` without changing anything, so it
    runs the classification but not the session.
- **Classification** (`keymap.rs`, pure, tested on every OS) works from the virtual key plus
  the result of `ToUnicodeEx` on the current layout:
  - letters A–Z keep their case from Shift and Caps Lock;
  - digits stay digits;
  - `VK_BACK` with no modifiers is Backspace;
  - everything else is `Other`.

  As on macOS, non-QWERTY layouts are out of scope.
- **Toggle**: `OnKeyDown`/`OnKeyUp` also see `VK_CONTROL`/`VK_SHIFT`. The modifier state goes to
  the shared `ToggleDetector`, which fires when Ctrl+Shift are released with no other key in
  between.
  - **Verified on device (2026-12-03, Windows 11)**: TSF delivers the modifier events to the key
    sink, and Ctrl+Shift toggles VI ↔ EN. The `PreserveKey` fallback isn't needed. With another
    Vietnamese keyboard installed, Windows' own Ctrl+Shift layout switch acts first (as expected).
  - Where Windows' own Ctrl+Shift layout switch is enabled and the user has a second keyboard
    *in Vietnamese*, Windows may act first. The docs show how to turn that hotkey off (spec
    Q1). With *a different input method for each app window* on (R10), it acts first even with
    MinuxKey as the only Vietnamese keyboard, so `-MakeDefault` turns it off too.
  - **Chromium apps skip the test callbacks (device, 2026-12-03)**: Ctrl+Shift toggled in
    Notepad but not in Chrome or the Claude app (Electron), with or without per-window input.
    Most apps let TSF ask first (`OnTestKeyDown`/`OnTestKeyUp`), and MinuxKey only fed the
    detector there; Chromium apps deliver keys straight to `OnKeyDown`/`OnKeyUp`. The detector
    is now fed from all four callbacks (it only looks at which modifiers are held, so a change
    seen twice fires once), and a non-modifier key in `OnKeyDown` cancels it, as in
    `OnTestKeyDown`. Verified in Chrome after the change.
- **Composition**: changes to the text happen inside an edit session
  (`ITfContext::RequestEditSession`, `TF_ES_SYNC | TF_ES_READWRITE`, from the key handler):
  - `ClientAction::SetMarked(s)` starts or updates an `ITfComposition` and sets its range's
    text and the display attribute (R7).
  - `Insert(s)` sets the text and ends the composition.

  This is the same action list macOS applies with `setMarkedText`/`insertText`.
- **Ending a word without a key** (FR-005):
  - `ITfThreadMgrEventSink::OnSetFocus` (field or app change) commits through the session.
  - `ITfTextEditSink` (selection moved outside the composition, e.g. a click) commits too.
  - `ITfCompositionSink::OnCompositionTerminated` (the app ended it) only resets the session,
    because the app already kept the text.
- **Rule**: nothing in the key path blocks (constitution VI): no registry read, no file, no
  lock held across calls (R8).

## R7 — The underline (FR-007)

- **Decision**: a display attribute provider (`ITfDisplayAttributeProvider`, one
  `ITfDisplayAttributeInfo`: `TF_ATTR_INPUT`, solid underline, app's text colors), applied to
  the composition range through `GUID_PROP_ATTRIBUTE`.
- **Rationale**: without it, whether a composition is underlined depends on the app. This is
  how Microsoft's own IME sample shows input.
- **Verify on device**: Notepad, WordPad or Word, Edge/Chrome, Windows Terminal.

## R8 — Settings and the on/off mode across processes

- **Problem**:
  - The DLL runs inside every app, so a choice made in one app (through the indicator menu)
    must reach the others.
  - Each process can only write its own memory, and some (app containers) can't write to the
    registry.
- **Decision**: three values, in two places.
  - **TSF global compartments**: one DWORD each for the on/off mode, the method and the tone
    style.
    - They're identified by MinuxKey's own GUIDs.
    - They're stored with `ITfThreadMgr::GetGlobalCompartment`, which TSF shares across all
      processes of the desktop session.
    - An `ITfCompartmentEventSink` in each process hears the change and updates its session
      config (from the next word, as on macOS).
  - **Persistence**: `HKCU\Software\MinuxKey` (`Enabled` DWORD, `InputMethod` "telex"/"vni",
    `ToneStyle` "new"/"old"; the same strings as macOS). It's written when the user changes a
    choice; a failed write, as from an app container, is ignored and the compartment still
    carries the change.
  - **Reading**: once, when MinuxKey activates in a process and the compartment is still
    unset, the value is read from the registry through `Settings::from_saved` (R3). An unknown
    value means the default.
- **Rationale**: the key path never touches the registry. The settings follow the user across
  sign-outs (FR-009), and nothing typed is ever stored (FR-011).
- **Rejected**:
  - Reading the registry on every key: that's I/O in the key handler (constitution VI).
  - Only the registry, with change notifications: those don't reach app containers.

## R9 — The input indicator: mode icon and menu (FR-008–FR-010)

- **Decision**: one `ITfLangBarItemButton` with the GUID **`GUID_LBI_INPUTMODE`**. Windows 8+
  shows this item as the input mode icon next to the keyboard indicator.
  - **Icon**: **VI** or **EN** (16×16 and 32×32 `.ico` resources in the DLL, for 100% and 200%
    scaling).
  - **Click**: toggles on/off.
  - **Menu** (`InitMenu`/`OnMenuSelect`), mirroring macOS's menu:
    - Turn Vietnamese Off (or On);
    - Telex / VNI (radio);
    - Tone style: new `hoà` / old `hòa` (radio);
    - About MinuxKey… (version, "Made by Khoa Dinh Truong", license, project link; added at the
      maintainer's request, the same on macOS).
- **Icons**:
  - Drawn by a small script (`scripts/windows/make-icons.py`, standard library only, writes
    `.ico` bytes). They're committed as `crates/minuxkey-windows/res/*.ico`, so a build needs
    no image tools.
  - The profile's icon (Settings' keyboard list, the Win+Space list) is the **bamboo leaf**, the
    same as macOS's input-source icon and the README logo: no letters, so it never looks like a
    mode. (First drafted as the VI icon; changed after the first device test showed "VI" in the
    keyboard list even with MinuxKey off.)
  - Microsoft: mode icons are 16×16 at 100%, and "you shouldn't declare a DPI awareness level
    for your IME".
- **Resources**: `res/minuxkey.rc` (icons, plus a `VERSIONINFO` with the Cargo version),
  compiled by `embed-resource` in `build.rs`, only when building for Windows.
- **Verify on device**:
  - The menu appears with a right click (Windows 11) or a click (Windows 10) on the indicator.
  - The icon follows dark and light taskbars. If it doesn't, a second icon set is a follow-up.

## R10 — The installer (FR-013, FR-014, US4)

- **Decision**: **Inno Setup 6** (`ISCC.exe`, 6.7.1 preinstalled on `windows-2025`). One
  installer, **`MinuxKey-<version>-setup.exe`**, works on x64 and ARM64 PCs.
  - **`[Setup]`**:
    - `ArchitecturesAllowed=x64os or arm64`
    - `ArchitecturesInstallIn64BitMode=x64os or arm64`
    - `PrivilegesRequired=admin`
    - a fixed `AppId` GUID (upgrades and the uninstall entry depend on it)
    - `AppVersion` from Cargo
    - `MinVersion=10.0`
  - **`[Files]`**:
    - x64 PCs: `x64\minuxkey.dll` with `regserver 64bit`;
    - ARM64 PCs: the forwarder plus its two DLLs, with `regserver 64bit` on the forwarder
      (`Check: IsArm64`);
    - every PC: `x86\minuxkey.dll` with `regserver 32bit`.
  - **Uninstall**: Inno calls `DllUnregisterServer` before deleting each file. The entry
    appears in Settings → Apps.
  - **Settings**: `HKCU\Software\MinuxKey` is left on uninstall, as macOS leaves its plist; the
    docs show how to remove it (FR-014).
- **Upgrading while apps have the DLL loaded**:
  - Windows can't overwrite a loaded DLL, but it can *rename* one.
  - The installer's `[Code]` renames the old `minuxkey.dll` to `minuxkey.dll.<n>.old` before
    copying the new one, and schedules the `.old` file for deletion at the next restart
    (`MoveFileEx(…, MOVEFILE_DELAY_UNTIL_REBOOT)`).
  - Apps that start after the update load the new version. Running apps keep the old one until
    they restart or the user switches keyboards (spec US4 scenario 3).
  - **Verify on device**.
- **Rejected**:
  - **WiX/MSI**: more ceremony (component rules, custom actions for registration), and the
    `.wxs` is harder to read for a learning project.
  - **MSIX**: can't register a TSF input method.
  - **NSIS**: works, but its scripting is lower-level than Inno's.
- **Default keyboard (planned for 013, after the 012 device test)**: after sign-in Windows
  selects its *default input method* (the first language's keyboard), not the last one used. The
  installer's last page offers **"Use MinuxKey as my default keyboard"**, ticked by default: a
  user installing a Vietnamese keyboard usually wants it, and can untick it. It calls
  `SetDefaultLayoutOrTip` with MinuxKey's input tip (`042A:{CLSID}{profile}`), the documented API
  behind Settings' *Override for default input method*; uninstall clears it if it still points at
  MinuxKey. MinuxKey itself never changes this setting while running: it's the user's choice
  (Microsoft's IME guidance), and the DLL runs in every app. The developer script has the same
  option: `dev-install.ps1 -MakeDefault`.
  - **Device finding (2026-12-03)**: the default alone isn't enough. Windows switches the whole
    session to English at the sign-in screen, the lock screen and the UAC prompt (no input
    method can run there) and keeps it. A sign-in watcher logged English from the first second,
    and Win+L / unlock and a UAC prompt each went from VI to English.
  - **So the checkbox also turns on** *Let me use a different input method for each app
    window* (`Set-WinLanguageBarOption -UseLegacySwitchMode`). With it, each window keeps its
    own keyboard and new windows start with the default: on the device, sign-in, unlock and a
    UAC prompt all stayed on MinuxKey. The installer notes whether it turned the setting on
    (`HKCU\Software\MinuxKey\TurnedOnPerWindowInput`), and uninstall turns it off only then.
  - **And unassigns Windows' "Switch Keyboard Layout" hot key**: with per-window input on,
    Windows' Ctrl+Shift took the key before MinuxKey's VI/EN toggle in every app (device). The
    checkbox sets `HKCU\Keyboard Layout\Toggle\Layout Hotkey` to `3` (not assigned), notes the
    old value in `HKCU\Software\MinuxKey\PreviousLayoutHotkey` (empty = Windows' default), and
    calls `SystemParametersInfo(SPI_SETLANGTOGGLE)` so Windows rereads it; uninstall puts the
    old value back.
    Trade-off: choosing a keyboard in one window no longer changes the others (MinuxKey's VI/EN
    mode still applies everywhere), so the checkbox text says so.
  - **Rejected**:
    - Moving Vietnamese to the top of the language list: not enough on the device, and it
      changes which language apps and websites prefer.
    - Switching the session back with `ActivateProfile(TF_IPPMF_FORSESSION)` from a `rundll32`
      export, run by a sign-in entry and then a Task Scheduler task at sign-in and unlock: it
      worked for those two, but nothing triggers after a UAC prompt, and a sign-in entry runs
      ~35 s late.
    - Having the DLL switch back by itself: it can't tell Windows' switch from the user's own.
- **Unsigned (FR-016)**: SmartScreen shows "Windows protected your PC" until a download builds
  reputation. The release notes explain "More info → Run anyway" and point to the checksum and
  attestation.

## R11 — Release workflow (FR-015, US5)

- **Decision**: a new **`windows` job** (`windows-2025`, no secrets, no environment):
  - tests;
  - builds the three targets with `--release --locked`;
  - links the Arm64X forwarder;
  - runs `ISCC`;
  - uploads `MinuxKey-<v>-setup.exe` as a workflow artifact.

  The existing **macOS job** gets `needs: windows`. It downloads that artifact, then attests and
  publishes **all** files in its one `gh release create`, then updates the tap.
- **Rationale**:
  - There's one place that publishes, so a failed Windows build means nothing is published
    (FR-015).
  - There's one `release` environment approval, as today.
  - The Windows job never sees the signing secrets.
- **Files added to the release**: `MinuxKey-<v>-setup.exe` and its `.sha256`. They join the
  attestation `subject-path`.

## R12 — Tests

- **Every OS** (`cargo test --workspace`):
  - `minuxkey-frontend`: the moved session, toggle and settings tests;
  - `minuxkey-windows`'s pure modules: `keymap` (virtual key → `KeyInput`), settings
    encoding.
- **CI, Windows only**:
  - `cargo clippy` for the three Windows targets;
  - a **registration smoke test**: build x64, `regsvr32 /s` the DLL (runners are
    administrators), check with `ITfInputProcessorProfiles`, via a tiny test binary, that a
    MinuxKey profile exists for 0x042A, then `regsvr32 /u /s` and check it's gone.

  That's the one automated check of the COM/TSF glue. Typing into real apps stays a manual
  checklist (constitution II), in `docs/windows/manual-test.md`.
- **Not automated**: driving Notepad through TSF from CI. It's possible with UI Automation, but
  slow and flaky on hosted runners.

## R13 — `unsafe` and Rust structure

- **`unsafe`**: allowed only in `minuxkey-windows`, in its `tsf` module (constitution IV, same
  pattern as macOS's `imk`):
  - `[lints.rust] unsafe_code = "deny"`;
  - `#![allow(unsafe_code)]` only in `src/tsf/`;
  - every block carries `// SAFETY:`.
- **`cdylib`**: the crate builds a DLL (`crate-type = ["cdylib"]`). On non-Windows it compiles
  as an empty stub, so `cargo test --workspace` works on macOS and Linux, as 005's macOS crate
  does on Windows.
- **COM objects take `&self`**: state that changes, like the session or the composition, lives
  in `RefCell`/`Cell` inside the object. That's safe because TSF calls a TIP only on its
  apartment thread (`ThreadingModel=Apartment`). The journey explains interior mutability.

## R14 — Scope against the constitution's size limit

- **Estimate**:
  - typing, on/off and settings (US1–US3) with the shared crate, CI and docs: about 13 tasks;
  - the installer, forwarder and release (US4–US5): about 6 more.

  That's about 19, above the about-15 limit.
- **Decision**: as the spec's Assumptions say, `/speckit-tasks` will split it:
  - **012** keeps US1–US3: a developer install with `scripts/windows/dev-install.ps1`, which
    builds and `regsvr32`s the DLLs. It covers x64, x86 and ARM64 builds, but not yet the
    forwarder.
  - US4–US5 become **013 Windows installer and release**. Linux and settings renumber to 014
    and 015.

  This plan covers both, so 013 can reuse R5, R10 and R11 unchanged.
