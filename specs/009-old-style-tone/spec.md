# Feature Specification: Old-Style Tone Placement Option

**Feature Branch**: `009-old-style-tone`

**Created**: 2026-12-02

**Status**: Implemented (2026-12-02)

**Input**: User description: "Next roadmap item, 009: old-style tone placement option (`hòa` vs `hoà`), demoed with a CLI flag."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Choose old-style tone placement (Priority: P1) 🎯 MVP

Many Vietnamese writers, schools and older texts put the tone on the first vowel of `oa`, `oe`
and `uy` when nothing follows them: `hòa`, `khỏe`, `thủy`. MinuxKey places it new-style today
(`hoà`, `khoẻ`, `thuỷ`). The user can choose old style; new style stays the default.

| Keys (Telex) | New style (default, unchanged) | Old style |
|---|---|---|
| `hoaf` | `hoà` | `hòa` |
| `hoef` | `hoè` | `hòe` |
| `khoer` | `khoẻ` | `khỏe` |
| `thuyr` | `thuỷ` | `thủy` |
| `thuys` | `thuý` | `thúy` |
| `uys` | `uý` | `úy` |
| `hoaj` | `hoạ` | `họa` |
| `loaf` | `loà` | `lòa` |

**Why this priority**: it is the whole feature; the constitution (principle III) requires both
styles to be selectable.

**Independent Test**: Type each row with old style chosen, followed by a space, and compare with
the "Old style" column; then without choosing a style, compare with the "New style" column.

**Acceptance Scenarios**:

1. **Given** the demo started with old style, **When** the user types `hoaf` and a space, **Then** the output is `hòa `.
2. **Given** the demo started without a style option, **When** the user types `hoaf`, **Then** the output is `hoà` (unchanged).
3. **Given** old style and VNI, **When** the user types `hoa2`, **Then** the output is `hòa`.
4. **Given** an unknown style value, **Then** the demo prints an error and the usage, and exits with a failure status.

---

### User Story 2 - Words where both styles agree stay the same (Priority: P1)

Old style only changes the open `oa`/`oe`/`uy` pairs. Everywhere else both styles give the same
result, so switching style never breaks other words.

| Keys (Telex) | Both styles |
|---|---|
| `hoanf` | `hoàn` (a final consonant: the tone goes on the last vowel) |
| `toans` | `toán` |
| `huyts` | `huýt` |
| `ngoaif` | `ngoài` (three vowels) |
| `xoays` | `xoáy` |
| `khuyur` | `khuỷu` |
| `quas` | `quá` (`qu` is a consonant: only one vowel) |
| `tieengs` | `tiếng` (a marked vowel takes the tone) |
| `dduowcj` | `được` |

**Why this priority**: a style option that disturbed other words would be worse than none.

**Independent Test**: The rows above, plus the 004 Vietnamese word table, with each style.

**Acceptance Scenarios**:

1. **Given** old style, **When** the user types `hoanf` and a space, **Then** the output is `hoàn `.
2. **Given** old style, **When** the user types `hoaf` then `n`, **Then** the tone moves to the `a` (`hòa` → `hoàn`), as tones already move with later keys (002).

---

### Edge Cases

- **The tone moves as the word grows**: `hòa` + `n` → `hoàn`; Backspace back to `hòa` (003).
- **Restore (004)** is not affected: old-style words are valid Vietnamese and are kept; English
  words are restored as before.
- **Uppercase** keeps the 001/002 rules: `HOAF` → `HÒA`.
- **Free placement (007) and VNI (008)** work with either style: only *where the tone shows*
  changes, not which keys type it.
- **`uy` after `q`**: `quys` → `quý` in both styles (`qu` is a consonant, so `y` is the only vowel).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The engine MUST offer two tone styles, new and old; new style MUST stay the default.
- **FR-002**: In old style, when a word's vowels are exactly `oa`, `oe` or `uy` with no letter
  after them, the tone MUST go on the first of the two (`hòa`, `khỏe`, `thủy`).
- **FR-003**: In every other case, old style MUST place the tone exactly as new style does.
- **FR-004**: The style MUST apply with both input methods (Telex and VNI) and with free placement.
- **FR-005**: The tone MUST move between the two vowels as later keys and Backspace change the
  word, in either style.
- **FR-006**: The command-line demo MUST accept a tone style option (old or new, combinable with
  the method and restore options) and reject other values with an error and the usage.
- **FR-007**: The macOS input method MUST keep new style; choosing the style there belongs to
  Settings (roadmap 010).
- **FR-008**: All 001–008 tests MUST keep passing unchanged.

### Key Entities

- **Tone style**: new (`hoà`) or old (`hòa`); decides where the tone shows in open `oa`/`oe`/`uy`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every row of the two tables above produces the output shown, in each style.
- **SC-002**: The 270-word Vietnamese table from 004 passes in old style, with only the words
  ending in open `oa`/`oe`/`uy` written old-style in the expected results.
- **SC-003**: 10,000 random key sequences in old style produce no failure, valid Unicode, and at
  most one tone per word.
- **SC-004**: Typing still feels instantaneous (each key well under one millisecond).

## Assumptions

- "Old style" means the traditional rule for `oa`, `oe`, `uy` only, as in Unikey's "old style"
  setting; no other placement difference is in scope.
- The style is chosen once per run of the demo; a settings window comes with roadmap 010.
- Restore and spelling rules don't depend on where the tone is shown.
