# Feature Specification: Windows Input Method

**Feature Branch**: `012-windows-input-method`

**Created**: 2026-12-03

**Status**: Implemented (2026-12-03; device test pending, docs/windows/manual-test.md)

**Scope (split at `/speckit-tasks`, 2026-12-03)**: this feature delivers **User Stories 1–3** (typing, on/off, settings) with a developer install. **User Stories 4–5** (installer, release) and FR-013–FR-016, SC-002, SC-004 and SC-005 move to **013 Windows installer and release**; they stay below, marked *→ 013*, as that feature's starting point (research R14).

**Input**: User description: "012 Windows input method and installer: Windows users can type Vietnamese with MinuxKey in any app (Notepad, Word, browsers), using the same shared engine as macOS: Telex and VNI, free mark placement, Backspace, restoring English words, new/old tone style. It is a real Windows text input processor (Text Services Framework) for Windows 10 and 11, on x64 and ARM64, that shows the word being composed underlined until it's finished. Users switch Vietnamese on and off with a keyboard shortcut and see the current mode (VI/EN) in the taskbar's input indicator. Input method and tone style can be chosen and are remembered (a minimal settings surface is enough; the full settings window stays in 014). Each version tag also publishes a Windows installer on the same GitHub release as the macOS files, with checksums and build attestations; it installs for the current user if possible, registers MinuxKey as a Vietnamese keyboard, and uninstalls cleanly from Settings → Apps. MinuxKey never logs, stores or sends typed text and never connects to the network; Windows turns input methods off in password fields. The maintainer tests on a Windows laptop; CI builds and tests both architectures. Out of scope: Windows code signing beyond what's free and available now (an unsigned installer shows a SmartScreen warning, documented), Microsoft Store, winget, Linux."

## Clarifications

### Session 2026-12-03

- Scope (asked before writing the spec): **input method and installer** in one feature, Windows
  10 and 11, x64 and ARM64; the maintainer tests on a Windows laptop.
- Q1: Which on/off shortcut? → A: **Ctrl+Shift pressed and released alone, as on macOS.** Where it
  clashes with Windows' Ctrl+Shift keyboard switch, the docs show how to turn that off.
- Q2: 32-bit apps? → A: **Included**: a 32-bit build ships too, so older 32-bit programs work.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Type Vietnamese in any Windows app (Priority: P1) 🎯 MVP

A Windows user adds MinuxKey as a keyboard, picks it in the taskbar's input indicator, and
types Telex in Notepad, Word or a browser. `tieesng vieetj` becomes `tiếng việt`, exactly as on
macOS, because both use the same engine. While a word is being typed it is underlined; when the
word ends (Space, punctuation, Enter, a click elsewhere) it becomes normal text.

**Why this priority**: this is the product. Everything else in this feature (settings, the
installer, releases) only matters once typing works.

**Independent Test**: on the maintainer's Windows laptop, install MinuxKey with the developer
install script, add it as a keyboard, and type the 005 manual test words in Notepad, Word (or
WordPad) and a browser.

**Acceptance Scenarios**:

1. **Given** MinuxKey selected and Vietnamese on, **When** the user types `tieesng vieetj` in
   Notepad, **Then** Notepad shows `tiếng việt`.
2. **Given** a word in progress, **When** the user looks at it, **Then** it is underlined, and
   the underline disappears when the word ends.
3. **Given** a word in progress, **When** the user presses Backspace, **Then** the word is edited
   as the engine defines (003); with no word in progress, Backspace reaches the app.
4. **Given** Vietnamese on, **When** the user types an English word such as `class`, **Then** the
   raw keystrokes are restored when the word ends (004).
5. **Given** a word in progress, **When** the user presses a shortcut with Ctrl or Alt (for
   example Ctrl+S), or clicks into another place or app, **Then** the word is committed first
   and the shortcut or click works as usual.
6. **Given** a password field, **When** the user types, **Then** MinuxKey does not see the keys
   (Windows turns input methods off there).

---

### User Story 2 - Switch Vietnamese on and off and see the mode (Priority: P1)

The user switches between Vietnamese and plain English typing with a keyboard shortcut, without
leaving the keyboard. The taskbar's input indicator shows **VI** or **EN**, and the choice is
remembered.

**Why this priority**: Vietnamese users type English all day (code, URLs, names); without a
fast switch MinuxKey is unusable for them.

**Independent Test**: in Notepad, type a word, press the shortcut, type the same keys again;
the first is Vietnamese, the second plain. The indicator changes between VI and EN.

**Acceptance Scenarios**:

1. **Given** Vietnamese on, **When** the user presses the on/off shortcut, **Then** the indicator
   shows EN and keys reach the app unchanged.
2. **Given** a word in progress, **When** the user switches off, **Then** the word is committed
   first (with the end-of-word restore check).
3. **Given** the user turned Vietnamese off, **When** they switch to another app, sign out and
   back in, or restart, **Then** it is still off.
4. **Given** MinuxKey selected, **When** the user clicks the indicator, **Then** they can also
   switch on and off from there.

---

### User Story 3 - Choose the input method and tone style (Priority: P2)

From MinuxKey's menu on the input indicator, the user chooses **Telex** or **VNI** and the
tone style **new** (`hoà`) or **old** (`hòa`). Changes apply from the next word and are
remembered. Defaults are Telex and new style, as on macOS.

**Why this priority**: VNI users can't use MinuxKey at all without it, but Telex users (the
majority) are served by the defaults.

**Independent Test**: choose VNI, type `tie6ng1` → `tiếng`; choose old style, type `hoaf` (Telex)
or `hoa2` (VNI) → `hòa`; restart Windows; the choices are still set.

**Acceptance Scenarios**:

1. **Given** Telex chosen, **When** the user chooses VNI in the menu, **Then** the next word
   follows VNI rules; the word in progress is not changed.
2. **Given** a choice made, **When** the user signs out and back in, **Then** it is still in
   effect.
3. **Given** a fresh install, **When** the user types, **Then** Telex and new style are used.

---

### User Story 4 - Download, install, update and uninstall (Priority: P2) → 013

A user downloads the Windows installer from the project's GitHub release page (the same release
as the macOS files), runs it, and MinuxKey is added as a Vietnamese keyboard. A newer installer
updates it in place, keeping the settings. MinuxKey can be removed from **Settings → Apps** like
any other program.

**Why this priority**: it turns the developer build into something other people can use; until
then only the maintainer can test it.

**Independent Test**: on a Windows 10 or 11 PC that never had MinuxKey, download the installer
from a release, install, type in Notepad, install a newer version over it, then uninstall from
Settings → Apps; afterwards no MinuxKey keyboard remains.

**Acceptance Scenarios**:

1. **Given** a PC without MinuxKey, **When** the user runs the installer, **Then** MinuxKey is
   installed and appears as a keyboard under Vietnamese, ready to select (no manual
   registration step).
2. **Given** Windows shows a "Windows protected your PC" (SmartScreen) warning for the unsigned
   installer, **When** the user follows the release notes ("More info → Run anyway"), **Then**
   the install proceeds. The release notes explain why the warning appears and how to verify
   the download instead (checksum and build attestation).
3. **Given** version N installed with VNI chosen, **When** the user installs version N+1,
   **Then** N+1 is used after the user switches keyboards (or signs in again) and VNI is still
   chosen.
4. **Given** MinuxKey installed, **When** the user uninstalls it from Settings → Apps, **Then**
   its files and keyboard registration are removed and Windows switches to another keyboard;
   the settings may be kept (documented, with how to remove them).
5. **Given** an x64 PC or an ARM64 PC, **When** the user runs the installer for their PC (or a
   single installer that covers both), **Then** MinuxKey works in that PC's apps, 64-bit and
   32-bit alike.

---

### User Story 5 - Publish the Windows installer from a version tag (Priority: P3) → 013

When the maintainer pushes a version tag, the existing release workflow also builds the Windows
installer for x64 and ARM64 and attaches it to the same GitHub release, with a checksum file and
a build attestation, like the macOS files.

**Why this priority**: it makes releases repeatable, but the first installers could be built by
hand if needed.

**Independent Test**: push a test tag in a fork (or the next real tag): the release contains the
macOS files plus the Windows installer(s), each with a `.sha256`, and
`gh attestation verify <installer> --repo mrkhoa99/minuxkey` succeeds.

**Acceptance Scenarios**:

1. **Given** a version tag, **When** the release workflow runs, **Then** the Windows installer
   is built from the tagged source, with the same version number as the macOS files.
2. **Given** the Windows build fails, **When** the workflow stops, **Then** no partial release
   is published (the macOS and Windows files are published together, or not at all).

---

### Edge Cases

- **Password fields**: Windows turns third-party input methods off in password fields; MinuxKey
  must not interfere.
- **Apps that don't support composition well** (some terminals, games, remote-desktop windows):
  typing must still produce the right text, or at worst pass keys through unchanged; it must
  never lose or duplicate characters.
- **Elevated (administrator) apps and Windows' own search and Start menu**: MinuxKey works
  there too, or the limitation is documented.
- **32-bit apps** (some older desktop programs): MinuxKey works there too, which needs a 32-bit
  build alongside the 64-bit ones (Q2).
- **x64 apps on an ARM64 PC** (run through emulation) load an x64 input method, so an ARM64
  install must cover them too.
- **Uppercase and Caps Lock**: `VIEETJ` with Shift or Caps Lock gives `VIỆT` (001 case rules).
- **AltGr and Alt combinations** commit the word and pass through unchanged.
- **Non-QWERTY keyboard layouts**: out of scope, as on macOS.
- **Fast typing and key repeat**: never drops or reorders characters.
- **Escape**: commits the word (with the restore check) and passes Escape through.
- **Several windows and fields**: each field has its own word in progress; switching fields
  commits it.
- **Installing over the developer build**, or installing while MinuxKey is in use: the result is
  one working MinuxKey; a sign-out may be required, and the installer says so.
- **Uninstalling while MinuxKey is selected**: Windows falls back to another keyboard; no
  "unknown keyboard" entry is left behind.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: MinuxKey MUST be installable as a Windows keyboard listed under Vietnamese, on
  Windows 10 and 11, for x64 and ARM64 PCs, and MUST work in 64-bit and 32-bit apps (and x64
  apps emulated on ARM64).
- **FR-002**: With Vietnamese on, letter keys MUST go to the shared engine, and the text shown
  and committed MUST be exactly what the engine produces. No Vietnamese rule may live in the
  Windows code (constitution I).
- **FR-003**: A non-letter key MUST commit the word in progress and then have its usual effect.
- **FR-004**: Backspace MUST edit the word in progress, or reach the app when there is none (003).
- **FR-005**: When the field loses focus, the app or keyboard changes, or the user clicks
  elsewhere in the text, the word in progress MUST be committed with the end-of-word restore
  check (004).
- **FR-006**: Key combinations with Ctrl, Alt or the Windows key MUST commit the word and then
  reach the app unchanged (except the on/off shortcut).
- **FR-007**: While a word is in progress it MUST be shown as text being composed (underlined),
  and replaced by the committed text when the word ends.
- **FR-008**: The user MUST be able to turn Vietnamese on and off with a keyboard shortcut and
  from the input indicator. The shortcut is **Ctrl+Shift pressed and released
  alone**, as on macOS (Q1). Where it clashes with Windows' own Ctrl+Shift keyboard switch, the
  documentation shows how to turn that Windows hotkey off. Changing the shortcut is roadmap 014.
- **FR-009**: The current mode (VI or EN) MUST be visible in the taskbar's input indicator while
  MinuxKey is selected, and MUST be remembered across apps, sign-outs and restarts.
- **FR-010**: The user MUST be able to choose the input method (Telex or VNI) and the tone style
  (new or old) from MinuxKey's menu on the input indicator. Choices apply from the next word and
  are remembered. Defaults: Telex, new style, Vietnamese on.
- **FR-011**: MinuxKey MUST NOT log, store or send typed text, and MUST NOT make network
  requests (constitution IV). It stores only: on/off, input method, tone style.
- **FR-012**: Restore (004) and free mark placement (007) MUST be on, as on macOS; making them
  switchable is roadmap 014.
- **FR-013** *(→ 013)*: An installer MUST add MinuxKey as a Vietnamese keyboard without any manual
  registration step, asking for administrator approval only if Windows requires it for an input
  method; installing a newer version MUST replace the old one and keep the settings.
- **FR-014** *(→ 013)*: MinuxKey MUST be removable from Settings → Apps, removing its files and its
  keyboard registration. The documentation says how to also remove the settings.
- **FR-015** *(→ 013)*: Each version tag MUST publish the Windows installer(s) on the same GitHub release
  as the macOS files, each with a SHA-256 checksum file and a build attestation, built from the
  tagged source by the release workflow. If any build fails, nothing is published.
- **FR-016a** *(→ 013)*: The installer MUST offer to make MinuxKey the user's default input
  method (a checkbox, ticked by default), and uninstalling MUST clear that choice if it still
  points at MinuxKey. The same checkbox MUST turn on Windows' *different input method for each
  app window*, so MinuxKey stays after sign-in, unlock and UAC prompts, and set Windows'
  "Switch Keyboard Layout" hot key to Not Assigned, so Ctrl+Shift reaches MinuxKey; uninstalling
  MUST undo each only if the installer changed it (research R10). MinuxKey MUST NOT change
  either setting on its own while running.
- **FR-016** *(→ 013)*: The installer is not code-signed in this feature. The release notes MUST explain
  the resulting SmartScreen warning and how to verify the download (checksum, attestation).
- **FR-017**: CI MUST build the Windows input method for x64, ARM64 and x86 (32-bit) on every pull request and
  run its automated tests.
- **FR-018**: The repository MUST document how to build and install a developer build on
  Windows (a script that registers the DLLs, needing administrator approval), and a Windows manual test checklist (Notepad, Word or WordPad, a browser, a terminal,
  a password field), as for macOS (constitution II).

### Key Entities

- **Settings**: on/off, input method (Telex or VNI), tone style (new or old). Per Windows user,
  kept across restarts. Never contains typed text.
- **Windows installer**: one release file per supported architecture, or one for both, with a
  checksum file and a build attestation; same version number as the macOS release.
- **Keyboard registration**: what makes Windows list MinuxKey under Vietnamese; created by the
  installer (or the developer install script) and removed on uninstall.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: On Windows 10 and 11 (x64 and ARM64), the 005/008/009 manual test words produce the
  same text as on macOS in Notepad, Word or WordPad, and a browser, with zero lost or duplicated
  characters.
- **SC-002** *(→ 013)*: A user who has never used MinuxKey goes from the release page to typing Vietnamese
  in Notepad in under 5 minutes, following the release notes.
- **SC-003**: Typing feels instant: no visible delay between a key press and the text appearing,
  including at 10+ keys per second.
- **SC-004** *(→ 013)*: After uninstalling from Settings → Apps, no MinuxKey keyboard, file or program entry
  remains (settings excepted, as documented).
- **SC-005** *(→ 013)*: A version tag produces the macOS and Windows files together on one release, and
  every file passes its checksum and attestation check.

## Assumptions

- The maintainer has a Windows laptop to test on. CI (GitHub's Windows runners) builds and runs
  automated tests but can't type into real apps.
- Windows 10 and 11 still support third-party text input processors for both classic desktop
  apps and modern apps; any app class where this isn't possible is documented.
- Behavior matches macOS wherever Windows allows it (commit rules, Escape, Ctrl/Alt shortcuts,
  case rules); differences are documented in the manual test checklist.
- An input method's registration may require administrator approval on Windows; per-user install
  is used if Windows allows it, otherwise the installer asks once.
- No code-signing certificate is available; SmartScreen warnings are accepted and documented.
  Signing, the Microsoft Store and winget are possible later features.
- The settings surface is the input indicator's menu; a full settings window stays in roadmap 014.
- Scope check: the constitution limits a feature to about 15 tasks. If `/speckit-tasks` produces
  more, the installer and release work (User Stories 4 and 5) becomes its own feature (renumbering
  Linux and settings), and 012 keeps typing, on/off and settings (User Stories 1–3).
