---
description: "Task list for feature 012 — Windows input method"
---

# Tasks: Windows Input Method

**Input**: Design documents from `specs/012-windows-input-method/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md) (User Stories 1–3; 4–5 moved to 013), [research.md](research.md), [data-model.md](data-model.md), [contracts/frontend.md](contracts/frontend.md), [contracts/tip.md](contracts/tip.md), [quickstart.md](quickstart.md)

**Tests**:
- **Pure modules**: written **first** (constitution II) and run on every OS:
  - `minuxkey-frontend`, with the moved macOS tests;
  - Windows `keymap`;
  - `settings_store`.
- **COM/TSF glue**: checked by the CI registration smoke test (T007) and the manual checklist
  `docs/windows/manual-test.md` (quickstart W3–W8).
- All 001–011 tests keep passing.

**Organization**: grouped by user story. Budget ≤ 15 tasks (this list: 14).

**Checking Windows code without Windows**:
- `rustup target add x86_64-pc-windows-msvc i686-pc-windows-msvc aarch64-pc-windows-msvc`;
- then `cargo check`/`cargo clippy -p minuxkey-windows --target <t>`. Checking needs no MSVC
  linker, so it works from macOS. Only linking and running need Windows (CI, or the maintainer's
  laptop).

**Maintainer steps (not agent tasks)**: on the Windows laptop, run quickstart W3–W8 and report
the results (T014).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: user story from spec.md (US1–US3)

---

## Phase 1: Setup

- [X] T001 Create the shared crate `crates/minuxkey-frontend` and move the macOS adapter's pure
  logic into it, unchanged in behavior (research R3, [contracts/frontend.md](contracts/frontend.md)).
  - **Manifest**: `Cargo.toml` with workspace package fields and `[lints] workspace = true`
    (`unsafe` forbidden), depending on `minuxkey-core`.
  - **Modules**: `src/lib.rs` with `//!` docs and `pub mod session; pub mod toggle; pub mod settings;`.
  - **Move** with `git mv` where possible, so history follows, and keep every test:
    - `crates/minuxkey-macos/src/session.rs` → `session.rs`;
    - the `ToggleDetector` and `TOGGLE_MAX_HOLD` part of `crates/minuxkey-macos/src/keymap.rs`
      → `toggle.rs`, with a new OS-neutral `pub struct Modifiers { control, shift, other }`
      and `flags_changed` renamed to `modifiers_changed`;
    - `Settings`, `from_saved`, `config`, `method_name` and `tone_style_name` from
      `crates/minuxkey-macos/src/settings.rs` → `settings.rs`. `METHOD_KEY` and
      `TONE_STYLE_KEY` stay in macOS.
  - **Visibility**: make the moved items `pub`, with `///` docs.
  - **Update `minuxkey-macos`**:
    - add the dependency;
    - `keymap.rs` keeps `classify` and its macOS `Modifiers`, and maps them to the shared
      `Modifiers` (`other` = ⌘ or ⌥);
    - `imk/*` imports from `minuxkey_frontend`.
  - **Check**: `cargo test --workspace` passes with the same number of tests, and
    `cargo clippy --workspace -- -D warnings` is clean.

- [X] T002 Create `crates/minuxkey-windows` as an empty, building crate (plan "Source Code",
  research R2, R13).
  - **`Cargo.toml`**:
    - `crate-type = ["cdylib", "rlib"]` (rlib so tests can use the pure modules);
    - depends on `minuxkey-core` and `minuxkey-frontend`;
    - `[target.'cfg(windows)'.dependencies]`: `windows = "0.101"` with only the features
      listed in research R2, and `windows-core = "0.101"`;
    - `[target.'cfg(windows)'.build-dependencies]`: `embed-resource = "3"`;
    - `[lints.rust] unsafe_code = "deny"`, `missing_docs = "warn"`, and the clippy lints, as
      in macOS.
  - **`src/lib.rs`**: `//!` docs. On non-Windows it compiles to nothing but the pure modules;
    the `tsf` module is `#[cfg(windows)]`.
  - **`build.rs`**: does nothing unless `CARGO_CFG_TARGET_OS == "windows"`.
  - **`deny.toml`**: update only if `cargo deny check` asks for it.
  - **Check**:
    - `cargo build --workspace` works on macOS;
    - `cargo check -p minuxkey-windows --target x86_64-pc-windows-msvc` works with the target
      added.

---

## Phase 2: Foundational (blocks all stories)

- [X] T003 [P] Windows key classification in `crates/minuxkey-windows/src/keymap.rs` (pure,
  every OS; data-model.md "KeyInput").
  - **Tests first**, then `pub fn classify(vk: u16, typed: Option<char>, mods: Modifiers) -> KeyInput`:
    - `typed` `a`/`A` gives `Char` with its case (Shift or Caps Lock is already applied in
      `typed`);
    - digits give `Char`;
    - `VK_BACK` (0x08) with no modifiers gives `Backspace`, and with Ctrl gives `Other`;
    - Space, Enter, Tab, Esc, arrows, F5 and punctuation give `Other`;
    - any key with Ctrl, Alt (`VK_MENU`) or Win gives `Other`;
    - AltGr (Ctrl+Alt) with a typed character gives `Other`;
    - `typed = None` gives `Other`.
  - **Also**: `pub fn modifiers(ctrl, shift, alt, win) -> minuxkey_frontend::toggle::Modifiers`,
    with `other` = Alt or Win.
  - **Constants**: plain `u16` with doc comments, no `windows` import.

- [X] T004 [P] Settings encoding in `crates/minuxkey-windows/src/settings_store.rs` (pure, every
  OS; data-model.md "Settings", research R8).
  - **Tests first**:
    - registry value names `Enabled`, `InputMethod`, `ToneStyle`;
    - a missing `Enabled` means on;
    - unknown strings give the defaults, through `Settings::from_saved`;
    - compartment encoding round-trips: on = 1, off = 2, 0 = unset; method Telex = 1 / VNI = 2;
      tone new = 1 / old = 2.
  - **Then** the functions. No registry calls here: `tsf/compartments.rs` (T011) does the I/O.

- [X] T005 Icons and Windows resources (research R9).
  - **`scripts/windows/make-icons.py`** (Python stdlib only): draws 16×16 and 32×32 "VI" and
    "EN" glyphs, white on a dark rounded square, and writes `crates/minuxkey-windows/res/vi.ico`
    and `res/en.ico`. Run it and commit the `.ico` files.
  - **`res/minuxkey.rc`**:
    - the icon IDs 101 (VI) and 102 (EN);
    - a `VERSIONINFO` with `CARGO_PKG_VERSION` passed in from `build.rs`;
    - `FileDescription "MinuxKey Vietnamese input method"`.
  - **`build.rs`** compiles the `.rc` file with `embed_resource::compile` when targeting
    Windows.

- [X] T006 COM entry points and registration in `crates/minuxkey-windows/src/tsf/` (research R4,
  [contracts/tip.md](contracts/tip.md) "Identity" and "DLL exports").
  - **`mod.rs`**:
    - `#![allow(unsafe_code)]`;
    - generate the fixed GUIDs (CLSID, profile, display attribute, three compartments) and
      record them in contracts/tip.md;
    - a typed `Error` enum wrapping `windows::core::Error`;
    - `DllMain`, which stores the module handle.
  - **`class_factory.rs`**: an `#[implement(IClassFactory)]` factory that creates the TIP
    object, a stub until T008, plus an object and lock counter for `DllCanUnloadNow`.
  - **`lib.rs`** exports `DllGetClassObject`, `DllCanUnloadNow`, `DllRegisterServer` and
    `DllUnregisterServer` (`extern "system"`, `#[unsafe(no_mangle)]`, `#[cfg(windows)]`).
  - **`register.rs`**:
    - COM class: `HKLM\Software\Classes\CLSID\{…}\InprocServer32` = the DLL path from the
      module handle, with `ThreadingModel=Apartment`;
    - `ITfInputProcessorProfileMgr::RegisterProfile`: `0x042A`, description "MinuxKey", icon
      = the DLL path and the VI icon index, enabled;
    - `ITfCategoryMgr::RegisterCategory` for the five categories in data-model.md;
    - unregister reverses all of it and tolerates missing pieces;
    - a failure part-way rolls back what was written.
  - **`examples/check-profile.rs`** (Windows only) enumerates
    `ITfInputProcessorProfiles` for `0x042A` and prints "MinuxKey profile: registered" or
    "not registered", exiting 0 or 1 accordingly.
  - **Rules**: every `unsafe` block has `// SAFETY:`, and nothing is logged.

- [X] T007 CI for Windows in `.github/workflows/ci.yml` (FR-017, research R12).
  - **Targets**: the Windows lint job adds `i686-pc-windows-msvc` and
    `aarch64-pc-windows-msvc` and runs
    `cargo clippy -p minuxkey-windows --target <t> -- -D warnings` for all three.
  - **New `windows-registration` job** (`windows-latest`):
    - build `-p minuxkey-windows --release --locked` (x64);
    - `regsvr32 /s` the DLL;
    - `cargo run -p minuxkey-windows --example check-profile` must say registered;
    - `regsvr32 /u /s`, then check it says not registered.
  - **Gate**: add the new job to the `ci` gate's `needs`.
  - **Pinning**: actions pinned by SHA, as now. Validate with `actionlint`.

**Checkpoint**: the DLL builds for three targets, registers and unregisters cleanly, and the pure
logic is tested.

---

## Phase 3: User Story 1 — Type Vietnamese in any Windows app (P1) 🎯 MVP

**Goal**: typing Telex in Notepad, Word and browsers gives the engine's text, with the word
underlined while composing.

**Independent test**: quickstart W3–W4.

- [X] T008 [US1] The text input processor and the key path (research R6, contracts/tip.md
  "Behavior").
  - **`tsf/tip.rs`**: an `#[implement(ITfTextInputProcessorEx, ITfThreadMgrEventSink, ITfTextEditSink, ITfCompositionSink, ITfKeyEventSink)]`
    object.
    - Its state lives in `RefCell`/`Cell`, with a comment explaining why (COM gives `&self`;
      TSF calls on one apartment thread): thread manager, client id, `Session`, current
      composition, current context, and the `ToggleDetector` for US2.
    - `ActivateEx` advises the key, thread-manager and text-edit sinks; `Deactivate` commits
      and unadvises.
  - **`tsf/keys.rs`**:
    - `OnTestKeyDown`/`OnKeyDown`: get the typed character with `ToUnicodeEx` on the
      foreground layout, without changing the keyboard state, then `keymap::classify`.
    - `OnTestKeyDown` only predicts `consumed`.
    - `OnKeyDown` runs `Session::handle` with `enabled` from the current mode (on by default
      until US2) and applies the response.
  - **`tsf/composition.rs`**: an `#[implement(ITfEditSession)]` that applies a
    `Vec<ClientAction>` as in data-model.md, through `RequestEditSession(TF_ES_SYNC | TF_ES_READWRITE)`.
  - **Committing without a key**:
    - `OnSetFocus` and a text edit whose selection is outside the composition run
      `Session::commit`;
    - `OnCompositionTerminated` runs `Session::cancel`.
  - **Rules**: no registry or file access, no logging, nothing blocking (constitution IV, VI).

- [X] T009 [US1] The underline (FR-007, research R7) in `tsf/display_attr.rs`.
  - `#[implement(ITfDisplayAttributeProvider, IEnumTfDisplayAttributeInfo, ITfDisplayAttributeInfo)]`
    with one attribute: `TF_ATTR_INPUT`, solid underline, default colors.
  - `composition.rs` sets `GUID_PROP_ATTRIBUTE` on the composition range for `SetMarked`, and
    clears it on `Insert`.
  - The class factory hands out the provider when TSF asks for it, using the TIP's CLSID as
    Microsoft's sample does.

- [X] T010 [US1] Developer install and the manual checklist (FR-018, quickstart W3).
  - **`scripts/windows/dev-install.ps1`** (requires admin, says so if not):
    - builds `x86_64` and `i686` (plus `aarch64` on an ARM64 host) with `--release --locked`;
    - copies to `C:\Program Files\MinuxKey\{x64,x86,arm64}\minuxkey.dll`, renaming an in-use
      old file to `.old`;
    - runs `regsvr32 /s` for the 64-bit DLL (from `System32`) and for the x86 one (from
      `SysWOW64`);
    - adds the MinuxKey keyboard to the user's Vietnamese language with
      `Get-WinUserLanguageList`/`Set-WinUserLanguageList`, input tip `042A:{CLSID}{PROFILE}`;
    - prints next steps.
  - **`scripts/windows/dev-uninstall.ps1`** reverses it.
  - **`docs/windows/manual-test.md`**:
    - rows for Notepad, WordPad or Word, Edge or Chrome, Windows Terminal, a 32-bit app, and a
      password field (W4);
    - US2 and US3 rows (W5, W6), filled by T011 and T012;
    - a "Known Windows behavior" section.

**Checkpoint**: on the maintainer's laptop, `tieesng vieetj` → `tiếng việt` in Notepad (MVP).

---

## Phase 4: User Story 2 — On/off and the mode indicator (P1)

**Goal**: Ctrl+Shift toggles Vietnamese. The taskbar indicator shows VI or EN, and the mode is
the same in every app and remembered.

**Independent test**: quickstart W5.

- [X] T011 [US2] Mode, toggle and indicator (FR-008, FR-009; research R8, R9).
  - **`tsf/compartments.rs`**:
    - the on/off global compartment (`ITfThreadMgr::GetGlobalCompartment`), with an
      `ITfCompartmentEventSink` that updates the TIP;
    - on first activation, if unset, read `HKCU\Software\MinuxKey\Enabled` through
      `settings_store`;
    - on change, write it (errors ignored, R8).
  - **`tsf/keys.rs`**: `OnKeyDown`/`OnKeyUp` feed Ctrl/Shift/Alt/Win state and the event time
    (`GetMessageTime`, ms → s) to `ToggleDetector::modifiers_changed`, and any other key calls
    `cancel`. On fire, commit the word and flip the compartment. Modifier events are never
    eaten.
  - **`tsf/indicator.rs`**:
    - `#[implement(ITfLangBarItemButton, ITfSource)]` with `GUID_LBI_INPUTMODE`, added on
      activation and removed on deactivation;
    - `GetIcon` returns the VI or EN icon from the DLL's resources, `GetTooltipString` as in
      contracts/tip.md;
    - `OnClick` (left) toggles; a compartment change calls `OnUpdate(TF_LBI_ICON | TF_LBI_TOOLTIP)`.
  - **If device testing shows TSF doesn't deliver Ctrl/Shift events**, use
    `ITfKeystrokeMgr::PreserveKey` for the fallback and note it in research R6.
  - **Docs**: `docs/windows/manual-test.md` gets the W5 rows and the "turn off Windows'
    Ctrl+Shift layout switch" note (Settings → Time & language → Typing → Advanced keyboard
    settings → Input language hot keys).

---

## Phase 5: User Story 3 — Input method and tone style (P2)

**Goal**: choose Telex or VNI and the new or old tone style from the indicator's menu, applied
from the next word in every app, and remembered.

**Independent test**: quickstart W6.

- [X] T012 [US3] Settings menu and propagation (FR-010; research R8, R9).
  - **`tsf/compartments.rs`** adds the method and tone global compartments, read and written
    the same way as on/off (registry `InputMethod` and `ToneStyle` through
    `settings_store`/`Settings::from_saved`).
  - **On a change**, the TIP stores the new `Config`, which `Session::handle` uses from the
    next word: the word in progress is untouched, as on macOS.
  - **`tsf/indicator.rs`** gets `InitMenu`/`OnMenuSelect` with the menu in contracts/tip.md:
    on/off, Telex/VNI radio, tone radio, and "MinuxKey X.Y.Z" disabled, via
    `ITfMenu::AddMenuItem` with `TF_LBMENUF_RADIOCHECKED`/`TF_LBMENUF_GRAYED`.
  - **Docs**: `docs/windows/manual-test.md` gets the W6 rows.

---

## Phase 6: Polish

- [X] T013 Docs and records.
  - **`docs/journey/012-windows-input-method.md`**:
    - the commands run and the split decision;
    - the Rust concepts, explained for a newcomer:
      - COM objects with `#[implement]`;
      - interior mutability (`RefCell`/`Cell`) because COM gives `&self`;
      - `cdylib` vs `rlib`;
      - `extern "system"` and `#[unsafe(no_mangle)]` exports;
      - `unsafe` with `// SAFETY:`;
      - `cfg(windows)` stubs;
      - cross-checking other targets with `rustup target add`.
  - **`docs/journey/README.md`**: update the 012 row.
  - **`README.md`**: a "Windows (developer preview)" section with the dev install, the
    Ctrl+Shift note, and that the installer comes in 013.
  - **`CONTRIBUTING.md`**: Windows prerequisites (MSVC Build Tools, targets) and how to run the
    scripts.
  - **Status**: `ROADMAP.md` 012 → "built" and spec status → Implemented.
  - **Tasks**: mark the tasks `[X]`.

- [ ] T014 Validation. *(Automated part done 2026-12-03: fmt, clippy, 190 tests, cargo deny, clippy for the three Windows targets from macOS, CI all green including `windows (32-bit, ARM64, registration)`. Remaining: the maintainer's device test, quickstart W3–W6.)*
  - **Automated, every OS**: `cargo fmt --all --check`, `cargo clippy --workspace -- -D warnings`,
    `cargo test --workspace --locked` and `cargo deny check`.
  - **From macOS**: `cargo clippy -p minuxkey-windows --target {x86_64,i686,aarch64}-pc-windows-msvc -- -D warnings`.
  - **CI**: green on the PR, including `windows-registration`.
  - **Maintainer, on the Windows laptop**: quickstart W3–W6 (and W8 if an ARM64 PC is
    available). Results are recorded in `docs/windows/manual-test.md`. Anything that fails
    becomes a fix before merge, or is documented in "Known Windows behavior".

---

## Dependencies & Execution Order

- **T001 → T002**, because the Windows crate depends on `minuxkey-frontend`.
- **T003, T004, T005** [P] after T002 (different files).
- **T006** after T005 (icon index in the profile).
- **T007** after T006 (the smoke test needs registration).
- **US1**: T008 → T009 → T010. T008 needs T003 and T006.
- **US2**: T011 after T008 (key path) and T004.
- **US3**: T012 after T011 (compartments and indicator exist).
- **Polish**: T013 and T014 last. T014's device rows need the maintainer.

## Parallel Example

```text
After T002:  T003 keymap.rs  |  T004 settings_store.rs  |  T005 icons + .rc
```

## Implementation Strategy

- **MVP**: Phases 1–3. MinuxKey types Vietnamese in Notepad on the maintainer's laptop, always
  on, with Telex and new style.
- **Then** US2 (on/off), then US3 (settings).
- **Push** the branch after the MVP, so CI exercises the Windows build early. Device feedback
  from the maintainer on T008–T010 decides the R6 fallbacks before US2.
- **013** (installer and release) starts after 012 merges, reusing research R5, R10 and R11 and
  contracts/installer.md.
