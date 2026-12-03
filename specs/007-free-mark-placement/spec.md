# Feature Specification: Free Mark Placement (Telex)

**Feature Branch**: `007-free-mark-placement`

**Created**: 2026-12-02

**Status**: Implemented (2026-12-02)

**Input**: User description: "for 007 free mark placement (Telex): a mark key (w, a repeated vowel a/e/o, or d) modifies a matching letter anywhere earlier in the word, not only the letter right before it, like Unikey: dduong+w → đương, did → đi, xuaw → xưa, muaw → mưa, cuawr → của (reported while dogfooding 005), while quaw stays quă. Also uo + w with no final consonant should horn only the o (thuowr → thuở, huow → huơ), and the stopgap that accepts open ươ in the 004 spelling rules is removed. Restore (004), cancel and Backspace (003) and the macOS input method keep working."

(`cuawr` gives **cửa** (door): `w` adds a horn. **của** is typed `cuar`. Corrected here and in ROADMAP.)

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Add the horn or breve after the rest of the word (Priority: P1)

The user types a word's letters first and the `w` later, the way many Unikey users type. The
horn or breve goes on the right vowel of the word, not only on the letter right before `w`.

| Keys | Today (001–006) | After 007 |
|---|---|---|
| `xuaw` | `xuaw` (restored: `xuă` isn't Vietnamese) | `xưa` |
| `muaw` | `muaw` | `mưa` |
| `cuawr` | `cuawr` | `cửa` |
| `dduongw` | `đuongw` | `đương` |
| `boiw` | `boiw` | `bơi` |
| `nguoiwf` | `nguoiwf` | `người` |
| `quaw` | `quaw` (restored: `quă` alone isn't a syllable) | `quaw` (unchanged: after `q` the `u` belongs to `qu`, so never `qưa`) |
| `quanw` | `quanw` | `quăn` |

**Why this priority**: Reported while dogfooding the macOS input method (005): typing `xuaw`
gave `xuaw`. It is the most common way experienced Telex users type, and the maintainer's stated
long-term preference (Unikey-style free placement).

**Independent Test**: Type each row's keys followed by a space and compare with "After 007".

**Acceptance Scenarios**:

1. **Given** no word in progress, **When** the user types `xuaw` and a space, **Then** the output is `xưa `.
2. **Given** the word `đuong` (typed `dduong`), **When** the user types `w`, **Then** the word is `đương`.
3. **Given** the word `qua`, **When** the user types `w`, **Then** the word shows `quă` (the `u` of `qu` never takes the horn); `quanw` gives `quăn`.
4. **Given** the word `nguoi`, **When** the user types `w` then `f`, **Then** the word is `người`.

---

### User Story 2 - `ơ` alone after `u` when the word ends there (Priority: P1)

In `thuở`, `huơ` and `quở` only the `o` carries a horn. When `uo` + `w` ends the syllable, only
the `o` gets the horn; as soon as a final consonant or another vowel follows (`ng`, `c`, `i`,
`u`…), both get it (`ươ`), so `đương`, `được`, `người`, `rượu` keep working.

| Keys | Today | After 007 |
|---|---|---|
| `thuowr` | `thưở` (wrong, accepted by a stopgap) | `thuở` |
| `huow` | `hươ` | `huơ` |
| `quowr` | `quở` | `quở` (unchanged) |
| `dduowng` | `đương` | `đương` |
| `dduowcj` | `được` | `được` |
| `ruwowuj` | `rượu` | `rượu` |

**Why this priority**: `thuở` ("time, era") is a common word that can't be typed today.

**Independent Test**: The rows above, each followed by a space.

**Acceptance Scenarios**:

1. **Given** no word in progress, **When** the user types `thuowr` and a space, **Then** the output is `thuở `.
2. **Given** the word `huơ` (typed `huow`), **When** the user types `u`, **Then** the word is `hươu` (both horns once a vowel follows).
3. **Given** the word `đuơ` while typing `dduowng`, **When** `n` is typed, **Then** the word shows `đươn`.

---

### User Story 3 - `đ` and the circumflex placed later too (Priority: P2)

The other mark keys work the same way: `d` makes the word's initial `d` into `đ`, and a repeated
`a`/`e`/`o` puts a circumflex on that vowel even if consonants were typed in between.

| Keys | Today | After 007 |
|---|---|---|
| `did` | `did` (restored) | `đi` |
| `dongd` | `dongd` | `đong` |
| `tiene` | `tiene` | `tiên` |
| `tienes` | `tiené` → restored `tienes` | `tiến` |
| `toon` | `tôn` | `tôn` (adjacent still works) |

**Why this priority**: Completes free placement, but `w` (US1) is where users actually got stuck.

**Independent Test**: The rows above, each followed by a space.

**Acceptance Scenarios**:

1. **Given** no word in progress, **When** the user types `did` and a space, **Then** the output is `đi `.
2. **Given** the word `tien`, **When** the user types `e`, **Then** the word is `tiên`.

---

### Edge Cases

- **Which vowel gets the mark** when there are several: the one that makes a valid Vietnamese
  vowel combination (`ua` + `w` → `ưa`, not `uă`; `oa` + `w` → `oă` as in `hoặc`; `ui` + `w` →
  `ưi` as in `gửi`). The exact table is in the plan, derived from the 004 spelling rules.
- **No matching letter**: the key is a plain letter, as today (`bw` → `bw`, `thd` → `thd`).
- **`d` only marks the first letter**: `d` turns the word's initial `d` into `đ`; a `d` elsewhere
  is a plain letter (and such words are not Vietnamese, so restore handles them: `add` → `add`).
- **Cancel (003)**: pressing the same mark key again right away cancels it, wherever it was
  placed, and the word becomes literal: `xuaww` → `xuaw`, `didd` → `did`.
- **Restore (004)**: unchanged. Words that free placement turns into valid Vietnamese are no
  longer restored; that is intended for Vietnamese and a known limit for some English words:
  `did` → `đi`, like `mix` → `mĩ` today. The ENGLISH_NATURAL words from 004 must still come out
  as typed.
- **Backspace (003)**: removes the last character shown; if that changes whether `uo` is followed
  by something, the horns follow the rule again (`hươu` ⌫ → `huơ`).
- **Uppercase**: case rules from 001 (`XUAW` → `XƯA`, `Did` → `Đi`).
- **The 004 stopgap is removed**: open `ươ` (no final, no vowel after) is not a valid syllable
  again; nothing produces it any more.

## Clarifications

### Session 2026-12-02

- Q: Free circumflex placement turned `express` into `êps` (and `sense` into `sến`, `bansa` into
  `bấn`), always after a tone key typed before the later vowel. How to handle it? → A: **a
  repeated `a`/`e`/`o` reaches back only while no tone has been typed in the word** (FR-005).
  `tienes` → `tiến` and `vietej` → `việt` still work; free `w` and `d` are unaffected. Measured
  on 353 common English words: only `did` (intended) changed besides these.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The `w` key MUST put the horn/breve on the vowel(s) of the word's vowel group that
  form a valid Vietnamese vowel combination, even when consonants were typed after them.
- **FR-002**: After `q`, the `u` belongs to `qu` and never takes the horn (`qua` + `w` shows `quă`, `quanw` → `quăn`, `quow` → `quơ`).
- **FR-003**: `uo` + horn MUST show as `uơ` while nothing follows it in the syllable, and as `ươ`
  as soon as a final consonant or another vowel follows (`thuở`, `huơ`; `đương`, `người`, `rượu`).
- **FR-004**: The `d` key MUST turn the word's first letter `d` into `đ`, wherever the key is typed in the word.
- **FR-005**: A repeated `a`, `e` or `o` MUST put a circumflex on the matching vowel of the
  word's vowel group, even when consonants were typed after it, **as long as no tone has been
  typed in the word** (clarification); after a tone, only the letter right before it (001).
- **FR-006**: When no letter can take the mark, the key MUST be a plain letter (today's behavior).
- **FR-007**: Pressing the same mark key again right after it took effect MUST cancel that mark
  and make the word literal (003), wherever the mark was placed.
- **FR-008**: The 004 stopgap that accepts open `ươ` MUST be removed.
- **FR-009**: All 001–006 tests MUST keep passing, except expectations this feature changes on
  purpose, each listed in the test changes with a comment naming 007.
- **FR-010**: Placement MUST be decided by the shared engine only, so the command-line demo and the
  macOS input method behave identically (constitution I).

### Key Entities

- **Mark key**: `w` (horn/breve), `a`/`e`/`o` (circumflex), `d` (stroke).
- **Vowel group** (002): the vowels that carry the tone; the target of free placement.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every row of the three tables above produces the "After 007" text.
- **SC-002**: A published table of at least 40 free-placement cases (stories and edge cases) passes 100%.
- **SC-003**: The 270-word Vietnamese table from 004 still passes, and a table of at least 40
  common words typed with their marks at the end of the word (e.g. `nguoiwf` for `người`,
  `dduocwj` for `được`) passes 100%.
- **SC-004**: The 15 English words from 004's ENGLISH_NATURAL still come out exactly as typed.
- **SC-005**: 10,000 random key sequences produce no failure; output is valid Unicode with at most one tone per word.
- **SC-006**: Typing still feels instantaneous (each key well under one millisecond).

## Assumptions

- Behavior follows Unikey's free typing where this spec doesn't say otherwise.
- Free placement is always on; making it a setting (strict vs free) belongs to roadmap 014.
- Telex only (VNI is roadmap 008); new-style tone placement (002) unchanged.
- The macOS input method needs no change: it shows whatever the engine produces (005 design).
