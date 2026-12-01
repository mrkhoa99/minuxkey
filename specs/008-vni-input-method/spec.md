# Feature Specification: VNI Input Method

**Feature Branch**: `008-vni-input-method`

**Created**: 2026-12-02

**Status**: Implemented (2026-12-02)

**Input**: User description: "for 008 VNI input method: a second typing method next to Telex, chosen in the CLI with `--method vni` (Telex stays the default). VNI keys: 1 sắc, 2 huyền, 3 hỏi, 4 ngã, 5 nặng, 0 removes the tone; 6 circumflex (â ê ô), 7 horn (ơ ư, both for uo), 8 breve (ă), 9 stroke (đ). Marks and tones are placed freely like 007 (tieng61 → tiếng, duong7 → đương needs 9: d9uong7 → đương), the uơ/ươ rule from 007 holds, pressing the same key twice cancels and leaves the digit (a11 → a1), Backspace (003) and restore of non-Vietnamese words (004) keep working, and digits that can't apply are typed as digits (e.g. 2024, abc1). The macOS input method keeps Telex for now; choosing the method there comes with Settings in 012."

(`duong7` alone gives **dương**, also a word; `đương` needs the `9` as well.)

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Type Vietnamese with VNI digits (Priority: P1) 🎯 MVP

A user who learned VNI chooses it in the command-line demo and types letters followed by digit
keys for tones and marks. Telex stays the default; with VNI, letters are always plain letters.

| Keys (VNI) | Output |
|---|---|
| `tieng61` | `tiếng` |
| `vie65t` | `việt` |
| `nguoi72` | `người` |
| `d9uong7` | `đương` |
| `duong7` | `dương` |
| `ca8n` | `căn` |
| `Mo65t` | `Một` |
| `MOT65` | `MỘT` |
| `a12` | `à` (a new tone replaces the old one) |
| `toi10` | `toi` (`0` removes the tone) |

**Why this priority**: VNI is the second most used Vietnamese method; it is the whole feature.

**Independent Test**: Run the demo with `--method vni`, type each row followed by a space, and
compare with the output column.

**Acceptance Scenarios**:

1. **Given** the demo started with `--method vni`, **When** the user types `tieng61` and a space, **Then** the output is `tiếng `.
2. **Given** the demo started without `--method`, **When** the user types `tieesng`, **Then** the output is `tiếng` (Telex, unchanged).
3. **Given** VNI, **When** the user types `aa`, `ow`, `dd` or `as`, **Then** they come out as typed (Telex keys are plain letters in VNI).
4. **Given** the demo started with `--method foo`, **Then** it prints an error and the usage, and exits with a failure status.

---

### User Story 2 - Marks typed after the rest of the word (Priority: P1)

As with Telex since 007, a mark digit can come after the whole word: it goes on the right vowel
(or on the initial `d`), and `uo` + horn follows the 007 rule (`uơ` at the end of the syllable,
`ươ` when something follows).

| Keys (VNI) | Output |
|---|---|
| `viet65` | `việt` |
| `xua7` | `xưa` |
| `cua73` | `cửa` |
| `duong79` | `đương` |
| `thuo73` | `thuở` |
| `huo7` | `huơ` |
| `huo7u` | `hươu` |
| `quan8` | `quăn` (the `u` of `qu` never takes the horn) |

**Why this priority**: VNI users type marks at the end of the word as often as Telex users;
the engine already does this for Telex (007), so VNI must not be weaker.

**Independent Test**: The rows above, each followed by a space, with `--method vni`.

**Acceptance Scenarios**:

1. **Given** VNI, **When** the user types `xua7` and a space, **Then** the output is `xưa `.
2. **Given** VNI and the word `huơ` (typed `huo7`), **When** the user types `u`, **Then** the word is `hươu`.

---

### User Story 3 - Numbers and non-Vietnamese words stay intact (Priority: P1)

Digits are also ordinary characters. A digit that has nothing to change is typed as a digit; the
same digit pressed twice cancels its effect and leaves the digit; with restore on (004), a word
that ends up not Vietnamese comes out exactly as typed.

| Keys (VNI) | Output |
|---|---|
| `2024` | `2024` |
| `mp3` | `mp3` |
| `h2o` | `h2o` |
| `ba0` | `ba0` (no tone to remove) |
| `a11` | `a1` (cancel) |
| `a66` | `a6` |
| `d99` | `d9` |
| `abc1` | `abc1` (restored) |
| `covid19` | `covid19` (restored) |

**Why this priority**: Without it, VNI is unusable for any text containing numbers.

**Independent Test**: The rows above, each followed by a space, with `--method vni` and restore on.

**Acceptance Scenarios**:

1. **Given** VNI, **When** the user types `2024` and a space, **Then** the output is `2024 `.
2. **Given** VNI and the word `á` (typed `a1`), **When** the user types `1`, **Then** the word is `a1` and further digits in the word are plain digits.
3. **Given** VNI with `--no-restore`, **When** the user types `abc1`, **Then** the output follows the VNI rules alone (as `--no-restore` does for Telex).

---

### Edge Cases

- **Digit with no target**: `6` with no `a`/`e`/`o`, `7` with no `o`/`u`, `8` with no `a`, `9`
  with no initial `d`, a tone digit with no vowel, and `0` with no tone are typed as digits.
- **Literal word**: once a digit has been typed as a digit, or a cancel happened, the rest of the
  word is literal (like a Telex cancel in 003): `h2o2` → `h2o2` (the first `2` had no vowel), while
  `a1b2` → `àb` (both digits applied; the second replaced the tone) and is then restored to `a1b2`
  on commit because `àb` isn't Vietnamese.
- **Which vowel takes `6`/`7`/`8`**: the one that keeps the word Vietnamese, searched as in 007
  (letter right before the key first, then the vowel group last to first). Unlike Telex, the
  circumflex digit `6` reaches back even after a tone: a digit can't be part of an English word,
  so the 007 limit for repeated vowels isn't needed.
- **Backspace (003)**: removes the last character shown (`tiếng` ⌫ → `tiến`); the `uơ`/`ươ` rule
  is re-applied (`hươu` ⌫ → `huơ`).
- **Uppercase**: digits have no case; letters keep theirs (`D9` → `Đ`, `MOT65` → `MỘT`).
- **Telex unchanged**: every Telex test from 001–007 keeps passing; in Telex digits behave as today.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The engine MUST support two input methods, Telex and VNI; Telex MUST stay the default.
- **FR-002**: In VNI, `1`–`5` MUST set the tone sắc, huyền, hỏi, ngã, nặng on the word (placed by
  the 002 tone rules), replacing any earlier tone; `0` MUST remove the tone.
- **FR-003**: In VNI, `6` MUST add the circumflex to `a`/`e`/`o`, `7` the horn to `o`/`u` (both
  for `uo`, with the 007 `uơ`/`ươ` rule), `8` the breve to `a`, and `9` the stroke to an initial `d`.
- **FR-004**: Mark digits MUST be placed freely, choosing the target like 007 (the letter before
  the key, then the vowel group last to first, then the initial `d`), the first one that keeps
  the word possibly Vietnamese.
- **FR-005**: A digit with no target MUST be typed as that digit.
- **FR-006**: Pressing the same tone or mark digit again right after it took effect MUST cancel it
  and type the digit; the rest of the word is then literal (as in 003).
- **FR-007**: In VNI, letters MUST never act as tone or mark keys.
- **FR-008**: Backspace (003) and restore of non-Vietnamese words (004) MUST work in VNI as in
  Telex; a restored VNI word shows the keys typed, digits included.
- **FR-009**: The command-line demo MUST accept `--method telex` and `--method vni` (combinable with
  `--no-restore`) and reject other values with an error and the usage.
- **FR-010**: The macOS input method MUST keep using Telex; choosing the method there belongs to
  roadmap 012.
- **FR-011**: All 001–007 tests MUST keep passing unchanged.

### Key Entities

- **Input method**: Telex or VNI; decides which keys are tone and mark keys.
- **VNI key**: a digit `0`–`9` with a tone or mark meaning; plain digit when it can't apply.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every row of the three tables above produces the output shown.
- **SC-002**: The 270-word Vietnamese table from 004, typed in VNI (marks and tone after the
  vowel, and a second pass with them at the end of the word), passes 100%.
- **SC-003**: A table of at least 30 number and non-Vietnamese inputs (years, prices, versions,
  codes like `mp3`, `h2o`, `covid19`) comes out exactly as typed with restore on.
- **SC-004**: 10,000 random VNI key sequences produce no failure; output is valid Unicode with at
  most one tone per word.
- **SC-005**: Typing still feels instantaneous (each key well under one millisecond).

## Assumptions

- Key meanings follow the standard VNI layout as in Unikey.
- Free placement is always on in VNI as in Telex; a strict/free setting belongs to roadmap 012.
- The method is chosen once per run of the demo; switching methods mid-text is not needed.
- In Telex, digits behave exactly as before this feature.
- The macOS input method doesn't change (FR-010); it will gain the setting in 012.
