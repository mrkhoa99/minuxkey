# Feature Specification: Engine Options on Windows and Linux

**Feature Branch**: `020-windows-linux-settings`

**Created**: 2026-12-07

**Status**: Done (2026-12-08): implemented 2026-12-07; device tests passed on Windows (E1–E6) and Linux (L1–L6)

**Builds on**: 016 (the three engine options in the core, the CLI and the macOS Settings window:
names, defaults and behavior), 012 (Windows input method: the VI/EN indicator's menu with
Telex/VNI and tone style, shared by every app and kept across restarts) and 014 (Linux IBus
input method: the same choices in the IBus menu, kept in the user's settings file).

**Input**: User description: "020 Engine options on Windows and Linux: the three engine options
of 016 (restore English words on/off, mark placement free/strict, tone target when vowels are
split: first group / last group / plain letter) in the Windows language-bar (VI/EN indicator) menu
and the Linux IBus menu, next to the existing Telex/VNI and tone style choices; kept across
restarts in each OS's existing settings store (Windows registry, Linux settings file); applied
from the next word, in every app (Windows: shared across processes like the existing method and
tone style). Defaults keep today's behavior. Same names, defaults and behavior as macOS 016. The
configurable on/off shortcut is split off as roadmap 021 (all three OSes)."

## Clarifications

### Session 2026-12-07

- Q: The roadmap's 020 (settings on Windows and Linux + the on/off shortcut) is over the ~15-task
  limit. How is it split? → A: **020 = the three 016 options on Windows and Linux**; the
  configurable on/off shortcut becomes **021** (all three OSes).

## User Scenarios & Testing *(mandatory)*

The typing results are exactly 016's (its tables are the reference); this feature makes the
choices reachable on Windows and Linux. Examples are typed keys followed by a space.

### User Story 1 - Turn off restoring English words on Windows and Linux (Priority: P1) 🎯 MVP

A Windows or Linux user opens MinuxKey's menu (Windows: the VI/EN indicator in the taskbar;
Linux: the VI/EN indicator in the top bar) and turns "Restore English words" off; `text` then
types `tẽt`. On by default.

**Why this priority**: the most useful of the three, and the one users of other Vietnamese input
methods expect; it is also the smallest change that proves the whole path (menu → saved → every
app).

**Independent Test**: on Windows (Notepad) and Linux (Text Editor): menu → Restore English words
off; type `text ` → `tẽt `; open another app, type `text ` → `tẽt `; restart (log out and in):
still off; turn it on: `text ` → `text `.

**Acceptance Scenarios**:

1. **Given** default settings, **When** the user opens the menu, **Then** it shows "Restore
   English words" checked, next to the existing Telex/VNI and tone style choices.
2. **Given** restore turned off from the menu, **When** the user types `text ` in any app,
   **Then** the result is `tẽt `, from the next word.
3. **Given** restore off on Windows, **When** the user switches to another app that was already
   open, **Then** that app also types with restore off, without opening the menu there.
4. **Given** restore off, **When** the user logs out and in, **Then** it is still off.

---

### User Story 2 - Choose strict mark placement on Windows and Linux (Priority: P2)

The user picks "Mark placement: Free / Strict" in the same menu, as on macOS.

**Why this priority**: an alternative style for users who want it; free stays the default.

**Independent Test**: menu → Strict; type `dduongw ` → `dduongw ` (restore on) and
`dduowngf ` → `đường `; back to Free → `đương `; kept after a restart and shared by every app.

**Acceptance Scenarios**:

1. **Given** default settings, **When** the user opens the menu, **Then** "Free" is chosen.
2. **Given** Strict chosen, **When** the user types the 016 US2 table (Telex and VNI), **Then** the
   results match its "Strict" column, in every app, and after a restart.

---

### User Story 3 - Choose the tone target for split vowels on Windows and Linux (Priority: P3)

The user picks where the tone goes when a word's vowels are split (first group / last group /
tone key as a letter), as on macOS; the menu says it applies only when restore is off.

**Why this priority**: it only matters for non-Vietnamese words with restore off (016 R6).

**Independent Test**: restore off; menu → Last group; `minus ` → `minú `; → Tone key as a letter;
`bansi ` → `bansi `; kept after a restart and shared by every app.

**Acceptance Scenarios**:

1. **Given** default settings, **When** the user opens the menu, **Then** "First group" is chosen.
2. **Given** a choice, **When** the user types the 016 US3 table with restore off, **Then** the
   results match that column, in every app, and after a restart.
3. **Given** restore on, **When** the user types those words, **Then** they come back as typed,
   whatever the choice (016 R6); the menu's wording says the choice applies with restore off.

---

### Edge Cases

- **Changing a choice in the middle of a word**: the word finishes as it started; the change
  applies from the next word (as 016 and 012).
- **Settings saved by an older MinuxKey** (no value for the new options): the defaults, so
  updating changes nothing until the user chooses.
- **A saved value MinuxKey doesn't recognise** (edited by hand, or written by a newer version):
  that option falls back to its default; the other choices are still read.
- **Windows: an app opened before the change and one opened after** both type with the new
  choices from their next word.
- **Windows: 32-bit and 64-bit apps, and ARM64** (012): the same choices everywhere.
- **Linux: the menu's length**: GNOME shows the IBus menu as one list; the new choices are
  grouped with separators and stay readable (no more than about 16 entries in total).
- **Linux settings file edited while MinuxKey runs**: as today (014), the file is read when
  MinuxKey starts; changes from the menu are written at once.
- **Uninstall / reinstall** (013, 015): the new values stay in the user's settings like the
  existing ones; the release notes' "delete your settings" steps cover them.
- **macOS**: unchanged (016 already has the choices).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The Windows VI/EN indicator menu and the Linux IBus menu MUST offer the three 016
  options next to the existing choices: "Restore English words" (on/off), "Mark placement"
  (Free / Strict) and "Split vowels" (Tone on first group / Tone on last group / Tone key as a
  letter), with the currently chosen value marked.
- **FR-002**: Choosing a value MUST take effect from the next word, in every app (on Windows
  across all running apps, as the existing method and tone style do since 012).
- **FR-003**: The choices MUST be kept across restarts and log-ins in each OS's existing
  settings store, under names matching 016's (`restore` on/off, `free`/`strict`,
  `first`/`last`/`plain`).
- **FR-004**: Missing values MUST give the defaults (restore on, free, first group), so an update
  from an earlier version behaves exactly as before; an unknown value falls back for that option
  only.
- **FR-005**: The typing results MUST be identical to 016 for the same choices (same engine);
  the menus MUST NOT add any Vietnamese-language rule (constitution I).
- **FR-006**: The menu labels MUST be short and, where the menu allows, give one example per
  choice (as 016's window), and say that the split-vowel choice applies only with restore off.
- **FR-007**: Only these choices are stored; never typed text (constitution IV).
- **FR-008**: macOS MUST be unchanged.
- **FR-009**: The documentation (Windows and Linux READMEs or release notes, manual tests) MUST
  describe the new menu entries.

### Key Entities

- **Saved settings (Windows, Linux)**: today on/off, method and tone style; gains restore,
  placement and split-vowel target, stored by the same names as on macOS.
- **Menu**: the OS's indicator menu; gains a checkable item and two groups of choices.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: On Windows and Linux, a user finds and changes any of the three options in under
  30 seconds from the VI/EN indicator, and the next word they type follows it.
- **SC-002**: 100% of the 016 table rows give the same result on Windows and Linux as in the
  engine tests (checked automatically through the shared engine, and by hand for a sample row
  of each option on each OS).
- **SC-003**: After a log-out and log-in, 100% of the chosen options are still in effect.
- **SC-004**: Users who update without opening the menu see no change in typing (defaults).
- **SC-005**: All existing tests pass with unchanged expected results; CI stays green on all
  three OSes.

## Assumptions

- The engine, its options and the saved names come from 016, which is merged first (this branch
  is built on it).
- Windows shares choices across apps the way it shares method and tone style today; Linux runs
  one MinuxKey for all apps, so a change applies everywhere at once.
- The on/off shortcut (configurable) is roadmap 021, not this feature.
- Device tests: Windows on the maintainer's ThinkPad (as 012/013), Linux on the Ubuntu 26.04 VM
  (as 014/015).
- No new release is cut by this feature.
