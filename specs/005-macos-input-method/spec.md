# Feature Specification: macOS Input Method

**Feature Branch**: `005-macos-input-method`

**Created**: 2026-12-01

**Status**: Implemented (dogfooding, 2026-12-01)

**Input**: User description: "for 005 macOS frontend: a macOS input method (InputMethodKit) using the minuxkey-core engine with Telex, with an on/off toggle; type Vietnamese in TextEdit, Safari and Terminal; first stable release"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Type Vietnamese in any app (Priority: P1)

The user selects MinuxKey as their input source in the macOS menu bar and types Vietnamese with
Telex in TextEdit, Safari and Terminal, exactly as the command-line demo does: marks, tones,
cancel, Backspace and English words restored (features 001–004).

**Why this priority**: This is the product. Until now the engine could only be tried in a
terminal demo; this makes it usable for daily typing (roadmap: first stable release).

**Independent Test**: With MinuxKey selected, type `Tieengs Vieetj laf mootj ngoon nguwx.` in
TextEdit and see `Tiếng Việt là một ngôn ngữ.`; repeat in a Safari text field and in Terminal.

**Acceptance Scenarios**:

1. **Given** MinuxKey is the selected input source and TextEdit has focus, **When** the user types `vieetj` and a space, **Then** the document contains `việt `.
2. **Given** the same, **When** the user types `text` and a space, **Then** the document contains `text ` (restore, 004).
3. **Given** the user is typing `tieeng`, **When** they press Backspace, **Then** the word in progress becomes `tiên` (003), and the document outside the word is unchanged.
4. **Given** no word is in progress, **When** the user presses Backspace, **Then** the application deletes the previous character as usual.
5. **Given** a word is in progress, **When** the user presses Return, Tab, an arrow key, or a punctuation key, **Then** the word is committed first and the key then does its usual job.
6. **Given** a word is in progress, **When** the user clicks elsewhere or switches to another app, **Then** the word is committed (with the 004 restore check), not lost and not left half-typed.
7. **Given** a word is in progress, **When** the user presses a shortcut with Command or Control (e.g. ⌘S), **Then** the word is committed and the shortcut works as usual.
8. **Given** Terminal has focus, **When** the user types `ls ddi` and Return, **Then** the shell receives `ls đi`.

---

### User Story 2 - Turn Vietnamese typing on and off (Priority: P1)

The user can switch between Vietnamese (Telex) and plain English typing quickly, without changing
input sources, and can always see which mode is active.

**Why this priority**: Users switch between Vietnamese and English many times a day (code,
commands, URLs). Restore (004) handles most English words, but not all (`mix` → `mĩ`), and some
text (passwords in plain fields, code) must never be transformed.

**Independent Test**: Turn Vietnamese off, type `vieetj`, see `vieetj`; turn it on again, type
`vieetj`, see `việt`. The indicator shows the mode each time.

**Acceptance Scenarios**:

1. **Given** Vietnamese is on, **When** the user presses and releases ⌃⇧ alone or chooses the on/off item in MinuxKey's menu-bar menu, **Then** keys are passed to the application unchanged until it is turned on again the same way (clarification Q1).
2. **Given** a word is in progress, **When** the user turns Vietnamese off, **Then** the word is committed first.
3. **Given** either mode, **When** the user looks at the menu bar, **Then** they can tell whether Vietnamese is on or off.
4. **Given** the user turned Vietnamese off, **When** they switch apps or restart the Mac, **Then** the mode is unchanged (it is one global setting, remembered).

---

### User Story 3 - Install and remove (Priority: P2)

A developer (the first users of this release) can build MinuxKey from source, install it with one
documented command, enable it in System Settings, and remove it again.

**Why this priority**: Nobody can use story 1 without it, but a polished, signed installer is a
separate roadmap item (Packaging & installers).

**Independent Test**: On a Mac without MinuxKey, follow the README install steps; MinuxKey
appears in System Settings → Keyboard → Input Sources under Vietnamese. Follow the uninstall
steps; it disappears.

**Acceptance Scenarios**:

1. **Given** a Mac with the developer tools, **When** the user runs the documented install command, **Then** MinuxKey can be added as an input source in System Settings.
2. **Given** MinuxKey is installed, **When** the user installs a newer build, **Then** the new version is used after the documented step (e.g. log out and in), with no leftover old copy.
3. **Given** MinuxKey is installed, **When** the user runs the documented uninstall command, **Then** it is removed and no longer listed.

---

### Edge Cases

- **Password fields**: macOS turns off third-party input methods in secure fields, so typed
  passwords never reach MinuxKey. MinuxKey must not interfere with that.
- **Typing display**: while a word is in progress, the app shows it underlined; it becomes normal text when the word is committed (clarification Q2). The underline is the app's standard style for text being composed.
- **Uppercase and Caps Lock**: `VIEETJ` with Shift or Caps Lock gives `VIỆT` (001 case rules).
- **Option key**: keys typed with Option (special characters like `é`, `©`) commit the word and pass through unchanged.
- **Non-Latin keyboard layouts**: MinuxKey assumes a US-style (QWERTY) layout for Telex letters; other layouts are out of scope.
- **Undo (⌘Z)** in the app undoes committed text as the app normally does; MinuxKey keeps no history.
- **Several windows/fields**: each text field has its own word in progress; switching fields commits the current word.
- **Fast typing and key repeat**: holding a key or typing quickly never drops or reorders characters.
- **Escape**: commits the word (with the 004 restore check, like any word end) and passes Escape through, so apps that use Escape (Vim, dialogs) keep working.

## Clarifications

### Session 2026-12-01

- Q: How does the user turn Vietnamese on and off? → A: Option A: **a keyboard shortcut, ⌃⇧Space,
  plus an item in MinuxKey's menu in the menu bar**, like Unikey/EVKey/OpenKey.
  **Amended during implementation (2026-12-01)**: ⌃⇧Space never reaches an input method (macOS
  treats it as its own ⌃Space input-source switch, with Shift). The maintainer chose **⌃⇧ pressed
  and released alone** (the OpenKey/EVKey default). And because macOS won't let an app enable a
  second input mode for itself, the mode is shown by **MinuxKey's own menu-bar icon (VI/EN)**,
  also the maintainer's choice; its menu holds the on/off item.
- Q: How is the word being typed shown? → A: Option A: **underlined while composing**, the standard
  macOS input-method style, committed when the word ends. A no-underline style could become a
  setting later (roadmap 012).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: MinuxKey MUST be selectable as a macOS input source, listed under Vietnamese.
- **FR-002**: With Vietnamese on, every letter key MUST go to the shared engine, and the text shown and committed MUST be exactly what the engine produces (no Vietnamese rule in the macOS code, constitution I).
- **FR-003**: A non-letter key MUST commit the word in progress and then have its usual effect in the app.
- **FR-004**: Backspace MUST edit the word in progress, or reach the app when there is none (003).
- **FR-005**: When the field loses focus, the app changes, or the input source changes, the word in progress MUST be committed with the end-of-word restore check (004).
- **FR-006**: Key combinations with Command or Control MUST commit the word and then reach the app unchanged.
- **FR-007**: The user MUST be able to turn Vietnamese on and off by pressing and releasing ⌃⇧ alone and with an item in MinuxKey's menu-bar menu (Q1, amended); when off, keys reach the app unchanged. The shortcut is fixed in this feature (changing it is roadmap 012).
- **FR-007a**: While a word is in progress, it MUST be shown as text being composed (underlined) and replaced by the committed text when the word ends (Q2).
- **FR-008**: The current mode MUST be visible in the menu bar (MinuxKey's own VI/EN icon) and MUST be remembered across app switches and restarts.
- **FR-009**: MinuxKey MUST NOT log, store or send typed text, and MUST NOT make network requests (constitution IV). The only thing stored is the on/off mode.
- **FR-010**: Restore (004) MUST be on, as in the engine default; changing it is roadmap 012 (settings).
- **FR-011**: The repository MUST document how to build, install, update and uninstall MinuxKey, and a manual test checklist for TextEdit, Safari and Terminal (constitution II: frontends need a documented manual checklist).

### Key Entities

- **Input session**: one text field the user is typing in. Holds one word in progress (the engine).
- **Mode**: Vietnamese on or off. One global value, remembered.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The manual checklist passes in TextEdit, Safari and Terminal: each of the 25 checklist sentences (Vietnamese words, English words, Backspace, punctuation, shortcuts) comes out exactly as expected in all three apps.
- **SC-002**: The maintainer types with MinuxKey as their only Vietnamese input method for 5 working days without losing or corrupting text.
- **SC-003**: Typing feels instantaneous: no visible delay between a key press and the text on screen, including at fast typing speed and with key repeat.
- **SC-004**: Turning Vietnamese on or off takes one action and is reflected in the menu bar immediately.
- **SC-005**: Install from a clean checkout to typing the first Vietnamese word takes under 10 minutes following the README.
- **SC-006**: MinuxKey uses less than 30 MB of memory while running (constitution VI).

## Assumptions

- macOS 13 or later (constitution). Apple silicon and Intel Macs.
- "First stable release" means stable for daily use by the maintainer and other developers
  building from source. A signed, notarized download and installer is the separate roadmap item
  "Packaging & installers"; until then the build is signed for local use only.
- Telex only (VNI is roadmap 008); new-style tone placement only (old style is 009); no settings
  screen (012). Restore is always on.
- US-style (QWERTY) keyboard layout.
- Apps that don't support macOS input methods properly (some games, remote desktops) are out of scope.
- Free mark placement (007) is out of scope.
- The shortcut was changed from ⌃⇧Space to ⌃⇧ alone during implementation (see Clarifications).
