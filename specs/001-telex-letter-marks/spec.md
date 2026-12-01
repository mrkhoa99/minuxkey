# Feature Specification: Telex Letter Marks

**Feature Branch**: `001-telex-letter-marks`

**Created**: 2026-12-01

**Status**: Implemented (2026-12-01)

**Input**: User description: "Telex letter transformation: as a user typing a single Vietnamese word, when I type aa, aw, ee, oo, ow, uw, or dd, the letters become â, ă, ê, ô, ơ, ư, đ. Uppercase works (AA → Â, Dd → Đ). Tone marks are out of scope. The result can be tried with a small command-line demo that reads keystrokes and prints the word."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Type Vietnamese letters with Telex key pairs (Priority: P1)

A person typing a single Vietnamese word presses ordinary Latin keys. When they press one of the
Telex letter-mark combinations, the word they see contains the corresponding Vietnamese letter
instead of the two Latin keys.

| Keys typed | Letter produced |
|---|---|
| `aa` | â |
| `aw` | ă |
| `ee` | ê |
| `oo` | ô |
| `ow` | ơ |
| `uw` | ư |
| `dd` | đ |

**Why this priority**: These seven letters are what makes Vietnamese text different from plain
Latin text, apart from tones. Without them nothing else in the IME is useful.

**Independent Test**: Give a sequence of keystrokes for one word and compare the produced word
with the expected word, e.g. `ddaau` → `đâu`, `nhaa` → `nhâ`, `bowi` → `bơi`, `tuw` → `tư`, `ddoo` → `đô`, `heet` → `hêt`, `aw` → `ă`.

**Acceptance Scenarios**:

1. **Given** an empty word, **When** the user types `d`, `d`, **Then** the word is `đ`.
2. **Given** an empty word, **When** the user types `b`, `o`, `w`, `i`, **Then** the word is `bơi`.
3. **Given** an empty word, **When** the user types `c`, `h`, `a`, `a`, `n`, **Then** the word is `chân`.
4. **Given** an empty word, **When** the user types `t`, `e`, `e`, `n`, **Then** the word is `tên`.
5. **Given** an empty word, **When** the user types `c`, `a`, `w`, `n`, **Then** the word is `căn`.
6. **Given** an empty word, **When** the user types `h`, `o`, `o`, `c`, **Then** the word is `hôc`.
7. **Given** an empty word, **When** the user types `t`, `u`, `w`, **Then** the word is `tư`.

---

### User Story 2 - Uppercase and mixed case (Priority: P2)

The user types with Shift or Caps Lock. The produced Vietnamese letter keeps the case of the
**first** key of the pair, so typing a capitalised word works naturally.

**Why this priority**: Names, sentence starts and acronyms need capitals; without this the
feature is incomplete but still demonstrable for lowercase.

**Independent Test**: `DDa` → `Đa`, `Dd` → `Đ`, `AA` → `Â`, `Aa` → `Â`, `aA` → `â`,
`OW` → `Ơ`, `Ow` → `Ơ`, `UW` → `Ư`, `CHAAN` → `CHÂN`.

**Acceptance Scenarios**:

1. **Given** an empty word, **When** the user types `D`, `d`, **Then** the word is `Đ`.
2. **Given** an empty word, **When** the user types `A`, `A`, **Then** the word is `Â`.
3. **Given** an empty word, **When** the user types `a`, `A`, **Then** the word is `â`.
4. **Given** an empty word, **When** the user types `C`, `H`, `A`, `A`, `N`, **Then** the word is `CHÂN`.

---

### User Story 3 - Try it from a command-line demo (Priority: P3)

A developer or curious contributor runs a small demo program, types the keys of a word
(one word per line), and sees the resulting Vietnamese word printed. This lets people try the
engine before any operating-system integration exists.

**Why this priority**: It is the visible "demo when done" for this feature (constitution:
every feature ends with something runnable), but the engine behavior in Stories 1–2 is what
carries the value.

**Independent Test**: Run the demo, enter `ddaau`, see `đâu`; enter `CHAAN`, see `CHÂN`;
end input, the demo exits cleanly.

**Acceptance Scenarios**:

1. **Given** the demo is running, **When** the user enters the line `ddaau`, **Then** the demo prints `đâu`.
2. **Given** the demo is running, **When** the user enters several space-separated words such as `ddi hocj`, **Then** each word is transformed independently and printed in order (`đi hocj` — tones are out of scope).
3. **Given** the demo is running, **When** input ends (end-of-file), **Then** the demo exits without error.
4. **Given** the demo is running, **When** input is piped from a file, **Then** each line is transformed and printed, so the demo can be used in scripts.

---

### Edge Cases

- **Keys that do not form a pair** stay as typed: `ae` → `ae`, `dw` → `dw`, `ew` → `ew`, `iw` → `iw`.
- **Mark key with nothing to modify**: a word starting with `w` → `w` (stays a plain `w` in this feature).
- **Already-marked letter followed by the same key** (`aaa`, `ddd`, `aww`): the third key is
  appended as a plain letter (`aaa` → `âa`, `ddd` → `đd`). Cancelling a mark with a repeated
  key is out of scope (roadmap feature 003).
- **Uppercase mark key after a lowercase letter** (`aW`, `dD`): the case of the first key wins (`ă`, `đ`).
- **Non-letter keys** (digits, punctuation, space) are word boundaries: the current word is
  finished and the key is passed through unchanged.
- **Non-Vietnamese words** may be altered (`book` → `bôk`); restoring them is out of scope
  (roadmap feature 004).
- **Combination `uow`**: `w` typed right after `uo` turns both vowels into `ươ`
  (`dduowng` → `đương`, `nguowi` → `ngươi`, `UOW` → `ƯƠ`, each vowel keeping its own case).
  Apart from this case, a mark key only affects the letter immediately before it; free
  placement anywhere in the word (`dduong` + `w`, `did` → `đi`) is a later roadmap feature.

## Clarifications

### Session 2026-12-01

- Q: Should `w` after `uo` turn both vowels into `ươ`, or only the adjacent `o`? → A: Option B —
  adjacent pairs plus the `uo` + `w` → `ươ` special case. Full free placement (option C) is the
  preferred long-term behavior and is scheduled as its own roadmap feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST transform each of the seven key pairs `aa, aw, ee, oo, ow, uw, dd`
  into `â, ă, ê, ô, ơ, ư, đ` respectively when the two keys are typed consecutively within one word.
- **FR-001a**: When `w` is typed immediately after the vowels `uo`, the system MUST turn them into
  `ươ`, each vowel keeping its own case.
- **FR-002**: The transformation MUST happen as soon as the second key of the pair is typed, so
  the word shown after every keystroke is already correct.
- **FR-003**: The produced letter MUST take the case of the first key of the pair.
- **FR-004**: Keys that do not complete a pair MUST appear in the word exactly as typed, including case.
- **FR-005**: The system MUST treat any non-letter key (space, digit, punctuation) as the end of
  the current word and pass that key through unchanged.
- **FR-006**: Words MUST be produced as standard Unicode text using single precomposed characters
  for each Vietnamese letter (so `â` is one character, not `a` plus a combining mark).
- **FR-007**: The system MUST NOT fail or stop on any key sequence; unknown or unexpected keys
  are passed through unchanged.
- **FR-008**: A command-line demo MUST read words from standard input (interactive or piped),
  transform each word independently, and print the results one line per input line.
- **FR-009**: The system MUST NOT record, store, or transmit any typed text (constitution, principle IV).
- **FR-010**: Tone marks (`s, f, r, x, j, z`) are out of scope: those keys MUST be treated as
  ordinary letters in this feature.

### Key Entities

- **Keystroke**: one key the user presses — a character and its case.
- **Word in progress**: the sequence of letters produced so far for the current word; it is
  updated after every keystroke and reset at a word boundary.
- **Letter-mark rule**: a pair (base letter, mark key) → Vietnamese letter, e.g. (`a`, `w`) → `ă`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of a published table of at least 50 keystroke → word examples (all seven
  pairs, in lower, upper and mixed case, plus the edge cases above) produce the expected word.
- **SC-002**: A newcomer can run the demo and see `đâu` from `ddaau` within 5 minutes of cloning
  the repository, by following the README alone.
- **SC-003**: Feeding 10,000 randomly generated key sequences produces no failure or crash, and
  every output is valid standard Unicode text.
- **SC-004**: Transforming a word feels instantaneous: each keystroke is handled in well under one
  millisecond on a typical laptop.

## Assumptions

- Only one input method (Telex) is supported in this feature; VNI is roadmap feature 008.
- Only the letter-mark pairs listed are in scope; tones, undo/backspace, repeated-key cancel,
  and English-word restore are later roadmap features (002–004).
- The demo is line-based (a line is entered, then transformed) rather than live per-key display;
  the engine itself still processes one key at a time so it can be reused by the OS frontends.
- No operating-system integration is part of this feature.
- The primary users of this feature are developers and early contributors; end users arrive
  with the first OS frontend (feature 005).
