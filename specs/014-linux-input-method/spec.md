# Feature Specification: Linux Input Method (IBus)

**Feature Branch**: `014-linux-input-method`

**Created**: 2026-12-05

**Status**: Implemented (2026-12-05); device-tested 2026-12-07 on Ubuntu 26.04 Wayland (docs/linux/manual-test.md; X11 not tested)

**Input**: User description: "014 Linux input method (IBus): an IBus engine for MinuxKey so Vietnamese can be typed in Linux apps (gedit as the demo) the same way as on macOS and Windows — Telex and VNI, new/old tone style, on/off toggle, composing (preedit) word, Backspace, English-word restore. Developer install script (build + register the engine + uninstall). Linux package (.deb/Flatpak) and release are split out to the next roadmap item (015), not in scope. Fcitx5 is out of scope. Settings beyond method/tone style/on-off stay in the later settings item."

## Clarifications

### Session 2026-12-05

- Scope (agreed before writing the spec): **IBus only** (the default input framework on GNOME,
  e.g. Ubuntu and Fedora); Fcitx5 is a possible later feature. The Linux package and its
  release are **015**; the remaining settings move to **016**.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Type Vietnamese in Linux apps (Priority: P1) 🎯 MVP

A Linux user installs the developer build, adds **MinuxKey** as an input source (Vietnamese) in
their desktop's keyboard settings, selects it, and types Telex in gedit (or GNOME Text Editor),
Firefox or a terminal. `tieesng vieetj` becomes `tiếng việt`, exactly as on macOS and Windows,
because all three use the same engine. While a word is being typed it is shown as text being
composed (underlined); when the word ends (Space, punctuation, Enter, a click elsewhere) it
becomes normal text.

**Why this priority**: this is the product on Linux. On/off and settings only matter once typing
works.

**Independent Test**: on a Linux desktop with IBus (Ubuntu 24.04 LTS, GNOME, Wayland session),
install MinuxKey with the developer install script, add it as an input source, and type the
005/008/009 manual test words in gedit or GNOME Text Editor, Firefox and GNOME Terminal.

**Acceptance Scenarios**:

1. **Given** MinuxKey selected and Vietnamese on, **When** the user types `tieesng vieetj` in
   gedit, **Then** gedit shows `tiếng việt`.
2. **Given** a word in progress, **When** the user looks at it, **Then** it is shown as text
   being composed (underlined), and that marking disappears when the word ends.
3. **Given** a word in progress, **When** the user presses Backspace, **Then** the word is edited
   as the engine defines (003); with no word in progress, Backspace reaches the app.
4. **Given** Vietnamese on, **When** the user types an English word such as `class`, **Then** the
   raw keystrokes are restored when the word ends (004).
5. **Given** a word in progress, **When** the user presses a shortcut with Ctrl, Alt or Super
   (for example Ctrl+S), or clicks into another place or app, **Then** the word is committed
   first and the shortcut or click works as usual.
6. **Given** a password field, **When** the user types, **Then** MinuxKey passes every key
   through unchanged and composes nothing.

---

### User Story 2 - Switch Vietnamese on and off and see the mode (Priority: P1)

The user switches between Vietnamese and plain English typing with **Ctrl+Shift pressed and
released alone**, as on macOS and Windows, without leaving the keyboard or changing input
source. The desktop's input indicator shows whether MinuxKey is in **VI** or **EN** mode, and the
choice is remembered.

**Why this priority**: Vietnamese users type English all day (code, URLs, names); without a fast
switch MinuxKey is unusable for them.

**Independent Test**: in gedit, type a word, press Ctrl+Shift, type the same keys again; the
first is Vietnamese, the second plain. The indicator changes between VI and EN.

**Acceptance Scenarios**:

1. **Given** Vietnamese on, **When** the user presses and releases Ctrl+Shift alone, **Then** the
   indicator shows EN and keys reach the app unchanged.
2. **Given** a word in progress, **When** the user switches off, **Then** the word is committed
   first (with the end-of-word restore check).
3. **Given** the user turned Vietnamese off, **When** they switch to another app, log out and
   back in, or restart, **Then** it is still off.
4. **Given** MinuxKey selected, **When** the user opens MinuxKey's menu from the input
   indicator, **Then** they can also switch on and off from there.

---

### User Story 3 - Choose the input method and tone style (Priority: P2)

From MinuxKey's menu on the input indicator, the user chooses **Telex** or **VNI** and the tone
style **new** (`hoà`) or **old** (`hòa`). Changes apply from the next word and are remembered.
Defaults are Telex, new style and Vietnamese on, as on macOS and Windows.

**Why this priority**: VNI users can't use MinuxKey at all without it, but Telex users (the
majority) are served by the defaults.

**Independent Test**: choose VNI, type `tie6ng1` → `tiếng`; choose old style, type `hoaf` (Telex)
or `hoa2` (VNI) → `hòa`; log out and back in; the choices are still set.

**Acceptance Scenarios**:

1. **Given** Telex chosen, **When** the user chooses VNI in the menu, **Then** the next word
   follows VNI rules; the word in progress is not changed.
2. **Given** a choice made, **When** the user logs out and back in, **Then** it is still in
   effect.
3. **Given** a fresh install, **When** the user types, **Then** Telex, new style and Vietnamese
   on are used.

---

### User Story 4 - Developer install and uninstall (Priority: P2)

A developer (first of all the maintainer) builds MinuxKey from source and installs it with one
script, which makes MinuxKey available as an input source; the same script removes it again.

**Why this priority**: until the Linux package (015) exists, this is the only way to get
MinuxKey onto a Linux machine, and it is what the manual tests use.

**Independent Test**: on a fresh Ubuntu 24.04 machine (or VM) with the documented build
prerequisites, run the install script, add MinuxKey in Settings → Keyboard, type in gedit; run
the uninstall step; MinuxKey is no longer offered as an input source.

**Acceptance Scenarios**:

1. **Given** the prerequisites from the docs, **When** the developer runs the install script,
   **Then** MinuxKey can be added as an input source without further manual registration (a
   log-out or an IBus restart may be needed, and the script says so).
2. **Given** an earlier developer build installed, **When** the developer runs the install
   script again, **Then** the new build is used after the documented restart, and the settings
   are kept.
3. **Given** MinuxKey installed, **When** the developer runs the uninstall step, **Then** its
   files and registration are removed; the settings may be kept (documented, with how to remove
   them).

---

### Edge Cases

- **Password and PIN fields**: apps that mark a field as a password must get keys unchanged;
  MinuxKey composes nothing there and sees no text it could keep.
- **Apps with weak input-method support** (some terminals, Electron apps such as VS Code,
  games, remote-desktop windows, X11 apps under Wayland): typing must still produce the right
  text, or at worst pass keys through unchanged; it must never lose or duplicate characters.
  Known limitations are documented in the manual test checklist.
- **Sandboxed apps** (Snap Firefox on Ubuntu, Flatpak apps): MinuxKey works there too, or the
  limitation is documented.
- **Qt and KDE apps** under IBus: MinuxKey works there, or the limitation is documented.
- **X11 and Wayland sessions**: both work; differences are documented.
- **Uppercase and Caps Lock**: `VIEETJ` with Shift or Caps Lock gives `VIỆT` (001 case rules).
- **Ctrl+Shift clashing with another shortcut** (desktop or app): the docs say how to resolve it;
  changing the shortcut is roadmap 016.
- **Non-QWERTY keyboard layouts**: out of scope, as on macOS and Windows.
- **Fast typing and key repeat**: never drops or reorders characters.
- **Escape**: commits the word (with the restore check) and passes Escape through.
- **Several windows and fields**: each field has its own word in progress; switching fields
  commits it.
- **Switching input source** (e.g. Super+Space to an English layout) with a word in progress:
  the word is committed first.
- **IBus restarted or MinuxKey crashing**: the desktop falls back to plain typing; no text
  already committed is changed.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: MinuxKey MUST be available as an IBus input source listed under Vietnamese on
  Linux desktops that use IBus, in X11 and Wayland sessions, on x86_64 and ARM64 (aarch64).
- **FR-002**: With Vietnamese on, letter keys MUST go to the shared engine, and the text shown
  and committed MUST be exactly what the engine produces. No Vietnamese rule may live in the
  Linux code (constitution I); key routing, commit and toggle behavior MUST reuse the shared
  frontend logic that macOS and Windows use.
- **FR-003**: A non-letter key MUST commit the word in progress and then have its usual effect.
- **FR-004**: Backspace MUST edit the word in progress, or reach the app when there is none (003).
- **FR-005**: When the field loses focus, the app or input source changes, the field is reset,
  or the user clicks elsewhere in the text, the word in progress MUST be committed (never lost
  or doubled). *Amended during implementation (research R6)*: IBus itself commits the word as
  shown in these cases, so the end-of-word restore check (004) runs only when a key ends the
  word; documented as a known difference from macOS and Windows.
- **FR-006**: Key combinations with Ctrl, Alt or Super MUST commit the word and then reach the
  app unchanged (except the on/off shortcut).
- **FR-007**: While a word is in progress it MUST be shown as text being composed (underlined),
  and replaced by the committed text when the word ends.
- **FR-008**: The user MUST be able to turn Vietnamese on and off with **Ctrl+Shift pressed and
  released alone**, and from MinuxKey's menu on the input indicator. Changing the shortcut is
  roadmap 016.
- **FR-009**: The current mode (VI or EN) MUST be visible in the desktop's input indicator while
  MinuxKey is selected (on desktops whose indicator shows it, GNOME first), and MUST be
  remembered across apps, log-outs and restarts.
- **FR-010**: The user MUST be able to choose the input method (Telex or VNI) and the tone style
  (new or old) from MinuxKey's menu on the input indicator. Choices apply from the next word and
  are remembered per user. Defaults: Telex, new style, Vietnamese on.
- **FR-011**: In fields marked as password or PIN, MinuxKey MUST pass keys through unchanged and
  compose nothing.
- **FR-012**: MinuxKey MUST NOT log, store or send typed text, and MUST NOT make network
  requests (constitution IV). It stores only: on/off, input method, tone style.
- **FR-013**: Restore (004) and free mark placement (007) MUST be on, as on macOS and Windows;
  making them switchable is roadmap 016.
- **FR-014**: The repository MUST provide a developer install script that builds MinuxKey,
  registers it with IBus (asking for administrator approval only where the system requires it)
  and can remove it again, plus documentation of the build prerequisites.
- **FR-015**: The repository MUST provide a Linux manual test checklist (gedit or GNOME Text
  Editor, Firefox, GNOME Terminal, a password field, a Qt app, X11 and Wayland), as for macOS
  and Windows (constitution II).
- **FR-016**: CI MUST build the Linux input method and run its automated tests on every pull
  request and push to `main`.

### Key Entities

- **Settings**: on/off, input method (Telex or VNI), tone style (new or old). Per Linux user,
  kept across log-outs and restarts. Never contains typed text. Same names and defaults as on
  macOS and Windows.
- **Input source registration**: what makes IBus offer MinuxKey under Vietnamese; created by
  the developer install script and removed by its uninstall step.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: On Ubuntu 24.04 LTS (GNOME), in both a Wayland and an X11 session, the 005/008/009
  manual test words produce the same text as on macOS and Windows in gedit or GNOME Text Editor,
  Firefox and GNOME Terminal, with zero lost or duplicated characters.
- **SC-002**: Typing feels instant: no visible delay between a key press and the text appearing,
  including at 10+ keys per second.
- **SC-003**: A developer with the documented prerequisites goes from a fresh clone to typing
  Vietnamese in gedit in under 15 minutes (build time included).
- **SC-004**: After the uninstall step, MinuxKey is no longer offered as an input source and none
  of its installed files remain (settings excepted, as documented).
- **SC-005**: Every Linux manual test checklist row passes, or its limitation is documented.

## Assumptions

- The maintainer tests on an Ubuntu 24.04 LTS desktop (a virtual machine on the Mac is enough,
  ARM64 or x86_64). CI (GitHub's Linux runners) builds and runs automated tests but can't type
  into real apps.
- IBus is the input framework: the default on GNOME (Ubuntu, Fedora). Other desktops that run
  IBus (KDE, Xfce) should work but are not part of the success criteria. Fcitx5 is out of scope
  (a possible later feature).
- Behavior matches macOS and Windows wherever IBus allows it (commit rules, Escape, Ctrl/Alt
  shortcuts, case rules); differences are documented in the manual test checklist.
- Registering an input source with IBus may need administrator approval on a typical
  distribution; the developer script asks once.
- The settings surface is MinuxKey's menu on the input indicator; a full settings window and the
  other settings stay in roadmap 016.
- Out of scope: a distributable package and its release (015), Fcitx5, non-QWERTY layouts.
- Scope check: the constitution limits a feature to about 15 tasks. If `/speckit-tasks` produces
  more, User Story 3 (method and tone style menu) can move to its own feature, keeping typing,
  on/off and the developer install in 014.
