# Feature Specification: Engine Options on macOS

**Feature Branch**: `016-engine-options`

**Created**: 2026-12-07

**Status**: Done (2026-12-08): implemented 2026-12-07, macOS device test S1–S8 passed

**Builds on**: 004 (restore English words), 007 (free mark placement), 002 FR-008a (tone on the
first vowel group), 008 (VNI), and 010 (the macOS Settings window with method and tone style,
kept across restarts, applied from the next word).

**Input**: User description: "016 Engine options on macOS: three more choices in the macOS
Settings window, kept across restarts, applied from the next word, also available as CLI flags:
(1) restore English words on/off (004; today always on); (2) mark placement free (007, today's
behavior and default) or strict (marks only on the letter right before the key, as in 001);
(3) tone target when a word's vowels are split by consonants: first vowel group (002 FR-008a,
today's behavior and default), last vowel group, or type the tone key as a plain letter. Defaults
keep today's behavior exactly. Windows and Linux keep the defaults; their settings and the on/off
shortcut are a separate roadmap item split off from 016. The composing-underline option is
dropped from 016: typing without underline is roadmap 017's opt-in mode."

## Clarifications

### Session 2026-12-07

- Q: The roadmap's 016 (more settings) is too big for one feature. How is it split? → A: **016 =
  the three engine options, in the core and the macOS Settings window (plus the CLI)**. Settings
  on Windows and Linux and the on/off shortcut become a separate roadmap item. The
  composing-underline option is dropped: 017 (type without underline) covers that need.

## User Scenarios & Testing *(mandatory)*

All examples are typed keys followed by a space. "Restore on/off" is option 1.

### User Story 1 - Turn off restoring English words (Priority: P1) 🎯 MVP

Some users type only Vietnamese, or prefer to see exactly what the engine made of their keys,
and find it surprising when a word "jumps back" to the typed keys at the space. They can turn
restore off; it stays on by default.

| Keys (Telex) | Restore on (default, unchanged) | Restore off |
|---|---|---|
| `text` | `text` | `tẽt` |
| `fix` | `fix` | `fĩ` |
| `case` | `case` | `cáe` |
| `tieengs` | `tiếng` | `tiếng` |
| `dduowcj` | `được` | `được` |

**Why this priority**: it is the most requested of the three and already exists in the engine
and the CLI (`--no-restore`); this makes it reachable for macOS users.

**Independent Test**: in the macOS Settings window, turn restore off; in TextEdit type
`text ` → `tẽt `; turn it back on; type `text ` → `text `. Quit and restart MinuxKey (or log out
and in): the choice is kept.

**Acceptance Scenarios**:

1. **Given** default settings, **When** the user types `text `, **Then** the result is `text `
   (unchanged behavior).
2. **Given** restore turned off in Settings, **When** the user types `text ` in any app, **Then**
   the result is `tẽt `, starting from the next word after the change.
3. **Given** restore off, **When** the user types Vietnamese words (`tieengs `, `dduowcj `),
   **Then** they come out exactly as with restore on.
4. **Given** restore off, **When** MinuxKey restarts, **Then** restore is still off.
5. **Given** VNI and restore off, **When** the user types `te4xt `, **Then** the result is
   `tẽxt `; with restore on it is `te4xt ` as today.

---

### User Story 2 - Choose strict mark placement (Priority: P2)

Free placement (007, the default) lets a mark key modify a matching letter anywhere earlier in
the word. Some users are used to the stricter style, where a mark key only modifies the letter
right before it, and otherwise is a plain letter; it surprises them less in English words and
abbreviations. They can choose strict; free stays the default.

| Keys | Free (default, unchanged) | Strict (restore on) |
|---|---|---|
| `dduongw` | `đương` | `dduongw` |
| `did` | `đi` | `did` |
| `xuaw` | `xưa` | `xuaw` |
| `cuawr` | `cửa` | `cuawr` |
| `dduowngf` | `đường` | `đường` (marks typed right after their letter work in both) |
| `tieengs` | `tiếng` | `tiếng` |
| `thuowr` | `thuở` | `thuở` |
| VNI `dung9` | `đung` | `dung9` |
| VNI `d9ung` | `đung` | `đung` |
| VNI `mua7` | `mưa` | `mua7` |

In strict mode the mark key that doesn't apply becomes a plain letter (Telex) or stays a digit
(VNI), and the usual restore rule then applies at the end of the word, so with restore on the
words above come back as typed.

**Why this priority**: an alternative style for users who want it; the default already serves
most users (the maintainer prefers free).

**Independent Test**: choose strict in Settings, type the table in TextEdit (Telex, then VNI),
compare with the "Strict" column; choose free again and compare with the "Free" column.

**Acceptance Scenarios**:

1. **Given** default settings, **When** the user types any row, **Then** the result is the
   "Free" column (unchanged behavior, all 007 and 008 cases keep passing).
2. **Given** strict, **When** a mark key (`w`, a repeated `a`/`e`/`o`, `d` after `d` in Telex;
   `6`–`9` in VNI) follows the letter it modifies, **Then** it applies exactly as today (001's
   adjacent rules, including `uow` → `ươ` and 007's `uo` + `w` with no final → `uơ`).
3. **Given** strict, **When** a mark key would only apply to a letter further back, **Then** it
   is a plain letter (Telex) or a digit (VNI).
4. **Given** strict, **When** the user types tone keys, **Then** tones are placed exactly as
   today (strict affects letter marks only, not tones).
5. **Given** strict, **When** MinuxKey restarts, **Then** strict is still chosen.

---

### User Story 3 - Choose where the tone goes when vowels are split (Priority: P3)

A Vietnamese syllable has one group of vowels. When a "word" has vowels split by a consonant
(`minus`, `hotel`, `bansi`), it isn't Vietnamese, and a tone key typed in it today goes on the
**first** vowel group (002 FR-008a). The user can choose the **last** group instead, or have the
tone key typed as a **plain letter** in such words. First group stays the default.

| Keys (Telex, restore off) | First group (default, unchanged) | Last group | Plain letter |
|---|---|---|---|
| `minus` | `mínu` | `minú` | `minus` |
| `hotels` | `hótel` | `hotél` | `hotels` |
| `bansi` | `báni` | `baní` | `bansi` |
| VNI `minu1` | `mínu` | `minú` | `minu1` |

`bansi`: the tone is typed while the word still has one vowel group (`bans` → `bán`); when `i`
splits the vowels, the tone follows the chosen rule (moves to the last group, or becomes the
letter `s` again).

**Why this priority**: it matters only in words that can't be Vietnamese, and only with
restore off: no Vietnamese syllable has two vowel groups, so with restore on (the default) a word
goes back to its typed keys the moment its vowels split, before any tone could move. The Settings
window says so next to this option.

**Independent Test**: with restore off, choose each value in Settings and type the table in
TextEdit; compare with that column.

**Acceptance Scenarios**:

1. **Given** default settings, **When** the user types any row (restore off), **Then** the
   result is the "First group" column (unchanged behavior).
2. **Given** "last group", **When** a tone key is typed in a word whose vowels are split, or a
   later vowel group appears after the tone, **Then** the tone sits on the last vowel group,
   placed within that group by the usual rules (including the tone style).
3. **Given** "plain letter", **When** the word's vowels become split, **Then** every tone key
   in it, typed before or after the split, is shown as the letter (Telex) or digit (VNI) that was
   typed, at the place it was typed, and stays a letter for the rest of the word. In VNI the
   tone digit becomes a plain digit, and, as for any digit with nothing to change (008), the
   rest of the word is typed as is: a mark digit typed after it stays a digit too
   (`minu1` + `6` → `minu16`).
4. **Given** any choice, **When** the word has a single vowel group (every Vietnamese word),
   **Then** the result is the same as today.
5. **Given** restore on (default) and any choice, **When** the user types `minus `, **Then**
   the result is `minus ` as today, and the choice has no visible effect while typing either.
6. **Given** a choice, **When** MinuxKey restarts, **Then** it is kept.

---

### Edge Cases

- **Changing a setting in the middle of a word**: the word being typed finishes with the
  settings it started with; the change applies from the next word (as 010).
- **Backspace (003)** removes the last character shown, under every combination of the
  options. With "plain letter", a tone key that became a letter stays a letter after Backspace
  (as after a cancel in 003).
- **Cancel by doubling (003)**: `ss` → `s`, `aaa` → `aa`, `ww` → `w` keep working in both
  placement modes and all tone-target choices.
- **Uppercase**: options never change letter case rules (001/002).
- **A literal word** (after a cancel, 003, or a VNI digit with nothing to change, 008) keeps its
  tone on the group where it is shown: letters typed after can't move it (`u1` `6` `y` → `ú6y`
  with every choice; found by a property test, research R5b).
- **Every combination** of the options, methods and tone styles never crashes and always gives
  valid precomposed (NFC) text.
- **A saved value that MinuxKey doesn't recognise** (for example, written by a newer version):
  that option falls back to its default; the others are still read (as 010).
- **Windows and Linux**: unchanged, they use the defaults (identical to today) until their own
  settings feature.
- **Settings window size**: three more choices still fit on a 13-inch laptop screen without
  scrolling.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The engine MUST offer three options, passed in with its existing configuration:
  restore (on/off), mark placement (free/strict) and split-vowel tone target (first group /
  last group / plain letter). Defaults: restore on, free, first group, which MUST reproduce
  today's behavior exactly for every key sequence.
- **FR-002**: Restore off MUST leave words as the engine made them when the word ends (004's
  restore step skipped), for both Telex and VNI.
- **FR-003**: Strict placement MUST apply a letter-mark key (Telex `w`, repeated `a`/`e`/`o`,
  `d` after `d`; VNI `6`, `7`, `8`, `9`) only to the letter right before it, using 001's adjacent
  rules (including `uow` → `ươ`) and 007's `uo` + `w` with no final; otherwise the key is a plain
  letter (Telex) or digit (VNI). Tone keys are not affected.
- **FR-004**: The split-vowel tone target MUST decide where a word's tone goes when its vowels
  form more than one group: on the first group (today), on the last group, or nowhere (every
  tone key in the word shown as typed, at its place). Words with one vowel group MUST be
  unaffected. With restore on the option has no effect (the word is restored when its vowels
  split, as today).
- **FR-005**: The command-line demo MUST accept the three options (restore already has
  `--no-restore`), with the defaults when not given, and reject unknown values with an error and
  the usage, as for `--method` and `--tone-style`.
- **FR-006**: The macOS Settings window MUST show the three options next to the input method and
  tone style, with short labels and an example for each choice so a user can tell them apart
  without documentation (for example "Free: dduongw → đương"), and a note that the split-vowel
  choice applies only when restore is off.
- **FR-007**: Changes MUST apply from the next word and MUST be kept across restarts and
  log-ins, as the existing two settings are. A missing or unknown saved value gives that
  option's default without affecting the others.
- **FR-008**: Only these choices are stored; never typed text (constitution IV).
- **FR-009**: Windows and Linux MUST keep behaving exactly as today (defaults).
- **FR-010**: Every behavior above MUST be covered by table-driven engine tests
  (`keys → expected text`) for both methods, written before the implementation (constitution
  II), including all existing tests passing unchanged with the defaults.

### Key Entities

- **Engine options**: restore (on/off), placement (free/strict), split-vowel tone target
  (first/last/plain); part of the engine configuration with method and tone style.
- **Saved settings (macOS)**: the five choices (method, tone style, and these three), each
  stored by name; unknown or missing → default.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With default settings, 100% of the existing engine and frontend tests pass with
  unchanged expected results (only how a test builds its settings may change) (no behavior change for current users).
- **SC-002**: A published table of at least 30 cases across the three options and both methods
  passes 100%.
- **SC-003**: A macOS user can find and change any of the three options in under 30 seconds
  from the menu-bar icon, and the next word they type follows it.
- **SC-004**: After a restart or log-in, 100% of the chosen options are still in effect.
- **SC-005**: Every key still takes under 1 ms to process (p99) with any combination of
  options (constitution VI).

## Assumptions

- The CLI is the demo for every option; macOS is the only app frontend that gets the Settings
  controls in this feature.
- Strict placement means 001's adjacent rules plus the later correctness fixes that aren't about
  placement (007's `uo` + `w` with no final → `uơ`); it does not bring back old bugs.
- "Last group" places the tone within that group by the same rules as today (marked vowel
  first, tone style for open `oa`/`oe`/`uy`).
- The composing underline stays as it is; typing without it is roadmap 017.
- Settings on Windows and Linux (all five choices) and the on/off shortcut are a separate
  roadmap item added with this spec.
- The next release after this feature carries it; this feature doesn't cut a release.
