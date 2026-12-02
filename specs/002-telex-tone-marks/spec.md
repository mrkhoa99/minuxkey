# Feature Specification: Telex Tone Marks

**Feature Branch**: `002-telex-tone-marks`

**Created**: 2026-12-01

**Status**: Implemented (2026-12-01)

**Input**: User description: "Telex tone marks: as a user typing a single Vietnamese word with Telex, I can add one of the five tones with the keys s (sắc), f (huyền), r (hỏi), x (ngã), j (nặng), and remove the tone with z. The tone is placed on the correct vowel of the syllable using the new-style placement rules (e.g. tieengs → tiếng, hoaf → hoà, quaas → quấn style). Tones combine with the letter marks from feature 001 (dduowcj → được) and keep the case behavior of 001. Typing a tone key when the word has no vowel leaves it as a plain letter. Old-style placement, backspace/undo, repeated-key cancel (ss → s), and English-word restore are out of scope. Try it with the existing command-line demo."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Add a tone to a word (Priority: P1)

A person typing a Vietnamese word presses a tone key. The word they see now carries that tone
on the right vowel.

| Tone key | Tone | Example keys → word |
|---|---|---|
| `s` | sắc (acute) | `bas` → `bá` |
| `f` | huyền (grave) | `baf` → `bà` |
| `r` | hỏi (hook above) | `bar` → `bả` |
| `x` | ngã (tilde) | `bax` → `bã` |
| `j` | nặng (dot below) | `baj` → `bạ` |

**Why this priority**: Vietnamese words are meaningless without tones (`ma`, `má`, `mà`, `mả`,
`mã`, `mạ` are six different words). With feature 001, this makes real Vietnamese typeable.

**Independent Test**: Give the keystrokes of one word and compare the result, e.g.
`tieengs` → `tiếng`, `vieetj` → `việt`, `dduowcj` → `được`, `nguowif` → `người`.

**Acceptance Scenarios**:

1. **Given** an empty word, **When** the user types `v`, `i`, `e`, `e`, `t`, `j`, **Then** the word is `việt`.
2. **Given** an empty word, **When** the user types `t`, `i`, `e`, `e`, `n`, `g`, `s`, **Then** the word is `tiếng`.
3. **Given** an empty word, **When** the user types `d`, `d`, `u`, `o`, `w`, `c`, `j`, **Then** the word is `được`.
4. **Given** an empty word, **When** the user types `m`, `a`, `f`, **Then** the word is `mà`.
5. **Given** an empty word, **When** the user types `n`, `g`, `u`, `o`, `w`, `i`, `f`, **Then** the word is `người`.

---

### User Story 2 - The tone lands on the correct vowel (Priority: P1)

When a word has more than one vowel, the tone is placed according to Vietnamese spelling
(new-style placement), and it **moves** if later keys change which vowel is correct. The user
does not have to think about where the tone goes.

**Why this priority**: A tone on the wrong vowel is a spelling error and makes text look broken.
Placement is as essential as the tone itself, so it shares priority P1.

**Independent Test**: For each placement rule below, typed words produce the correct spelling,
e.g. `hoaf` → `hoà`, `muaf` → `mùa`, `toanf` → `toàn`, `quas` → `quá`, `gif` → `gì`, `giaf` → `già`.

**Placement rules** (applied in order; "vowels" are `a ă â e ê i o ô ơ u ư y`). The rules look
only at the word's **first vowel group** (consecutive vowels); vowels after a consonant that
follows that group never carry the tone:

1. `qu` and `gi` at the start of a word: the `u` / `i` belongs to the consonant and is not a
   vowel candidate, **unless** it is the only vowel (`gì`, `gí`).
2. If a vowel carries a letter mark (`ă â ê ô ơ ư`), the tone goes on it. In `ươ` it goes on `ơ`.
3. If only one vowel remains, the tone goes on it.
4. New-style pairs `oa`, `oe`, `uy` (the group's first two vowels): the tone goes on the
   **second** vowel, with or without a final consonant (`hoà`, `hoè`, `thuý`, `toàn`, `hoàng`,
   and three-vowel groups `ngoài`, `xoáy`, `khuỷu`).
5. If the vowels are followed by a final consonant, the tone goes on the **last** vowel.
   Real words almost never reach this rule: unmarked vowel pairs before a final consonant are
   `oa`/`oe`/`uy` (rule 4) or carry a mark (rule 2, e.g. `quyết`). It exists so that any typed
   letters get a predictable result (`cuinf` → `cuìn`).
6. Otherwise (no final consonant): with two vowels the tone goes on the **first** (`mùa`, `mái`,
   `kìa`); with three or more it goes on the **middle** one (again only reached by non-words;
   real three-vowel groups are handled by rules 2 and 4).

**Acceptance Scenarios**:

1. **Given** an empty word, **When** the user types `h`, `o`, `a`, `f`, **Then** the word is `hoà` (rule 4).
2. **Given** an empty word, **When** the user types `m`, `u`, `a`, `f`, **Then** the word is `mùa` (rule 6).
3. **Given** an empty word, **When** the user types `t`, `o`, `a`, `n`, `f`, **Then** the word is `toàn` (rule 4, even with a final consonant).
4. **Given** an empty word, **When** the user types `q`, `u`, `a`, `s`, **Then** the word is `quá` (rule 1).
5. **Given** an empty word, **When** the user types `g`, `i`, `a`, `f`, **Then** the word is `già` (rule 1); and `g`, `i`, `f` gives `gì`.
6. **Given** the word `mú` (typed `m`, `u`, `s`), **When** the user types `a`, **Then** the word becomes `múa`; **and given** `hó` (typed `h`, `o`, `s`), **When** the user types `a`, **Then** it becomes `hoá`, because the tone moves to follow rule 4.

---

### User Story 3 - Change or remove a tone (Priority: P2)

The user typed the wrong tone. Pressing another tone key replaces it; pressing `z` removes it.

**Why this priority**: Mistakes are common, but without backspace (feature 003) this is the only
way to fix a tone. It is useful, but the word can still be typed correctly the first time without it.

**Independent Test**: `baf` + `s` → `bá`, `bas` + `z` → `ba`, `tieengsz` → `tiêng`.

**Acceptance Scenarios**:

1. **Given** the word `bà` (typed `b`, `a`, `f`), **When** the user types `s`, **Then** the word is `bá`.
2. **Given** the word `bá`, **When** the user types `z`, **Then** the word is `ba`.
3. **Given** the word `ba` with no tone, **When** the user types `z`, **Then** the word is `baz` (`z` is a plain letter).

---

### User Story 4 - Uppercase and the demo (Priority: P3)

Tones work in uppercase and mixed-case words, keeping feature 001's case rules. The command-line
demo from feature 001 shows tones without any change in how it is used.

**Why this priority**: Case handling follows directly from 001, and the demo already exists;
this story makes sure nothing regresses.

**Independent Test**: `VIEETJ` → `VIỆT`, `Hoaf` → `Hoà`, `DDUOWCJ` → `ĐƯỢC`; piping
`tieengs vieetj` into the demo prints `tiếng việt`.

**Acceptance Scenarios**:

1. **Given** an empty word, **When** the user types `V`, `I`, `E`, `E`, `T`, `J`, **Then** the word is `VIỆT`.
2. **Given** an empty word, **When** the user types `H`, `o`, `a`, `f`, **Then** the word is `Hoà`.
3. **Given** the demo is running, **When** the user enters `tieengs vieetj`, **Then** it prints `tiếng việt`.

---

### Edge Cases

- **Tone key with no vowel yet** stays a plain letter: `s` → `s`, `fl` → `fl`, `str` → `str`.
- **The same tone key again** (`ass`, `baff`) is added as a plain letter and the tone is kept:
  `ás`, `bàf`. Cancelling a tone by repeating its key (Unikey's `ass` → `as`) is feature 003,
  together with letter-mark cancel (`aaa` → `aa`).
- **Letters typed after the tone** keep it, and it is re-placed if needed: `mus` + `a` → `múa`,
  `hos` + `a` → `hoá`.
- **Letter marks typed after the tone** still apply, and the tone moves onto the marked vowel:
  `ties` + `e` → `tiế`. So both the usual order `tieengs` and the tone-early order `tieseng`
  give `tiếng`.
- **Vowels split by consonants**: only the first vowel group counts (FR-008a), so the tone
  never jumps to a later group: `bans` + `a` → `bána`, `banana` + `s` → `bánana`.
- **Tone keys inside English words** may add tones (`case` → `cáe`, `fix` → `fĩ`); restoring
  English words is out of scope (feature 004).
- **Uppercase tone keys** (`S`, `F`, …) work like lowercase ones and never change the case of
  the word: `BAS` → `BÁ`, `baS` → `bá`.
- **Consonant-only "words"** (`nh`, `ng`) followed by a tone key: the key is a plain letter.

## Clarifications

### Session 2026-12-01

- Q: What happens when the user presses the current tone's key again (`ass`)? → A: Option A — the key is
  added as a plain letter and the tone is kept (`ass` → `ás`), consistent with 001's `aaa` → `âa`.
  Double-key cancel for both letter marks and tones is designed together in feature 003.
- Q: When a word's vowels are split by consonants (`case`), which vowel group can carry the tone?
  → A: Option A — only the **first** vowel group (`bans` + `a` → `bána`). (Note from planning:
  `case` turned out not to be a split example — the `s` is absorbed as a tone, so `a e` are
  adjacent and rule 6 gives `cáe`.) The maintainer wants this to
  become a user setting later (first / last group / plain letter); recorded on the roadmap
  under feature 014 (settings).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST apply a tone when a tone key (`s`, `f`, `r`, `x`, `j`, any case) is
  typed and the word in progress contains at least one vowel: `s` sắc, `f` huyền, `r` hỏi, `x` ngã, `j` nặng.
- **FR-002**: The system MUST place the tone on the vowel chosen by the placement rules of User Story 2.
- **FR-003**: After every keystroke, the tone MUST be on the vowel the placement rules choose for
  the letters present at that moment (the tone moves when needed).
- **FR-004**: Typing a different tone key on a word that already has a tone MUST replace the tone.
- **FR-005**: Typing `z` on a word that has a tone MUST remove the tone; with no tone, `z` is a plain letter.
- **FR-006**: Typing the same tone key as the current tone MUST add the key as a plain letter.
- **FR-007**: A tone key typed when the word has no vowel MUST be added as a plain letter.
- **FR-008**: A word MUST carry at most one tone.
- **FR-008a**: Only the word's first vowel group may carry the tone; vowels separated from it by a
  consonant are never tone candidates (`bans` + `a` → `bána`, `banana` + `s` → `bánana`).
- **FR-009**: Tones MUST combine with all letter marks from feature 001 (`ấ ầ ẩ ẫ ậ`, `ướ`, `đ` words, …),
  and feature 001's behavior MUST be unchanged for words without tone keys.
- **FR-010**: The case of every letter MUST follow feature 001 (first key's case wins); tone keys
  never change case.
- **FR-011**: Output MUST be standard Unicode with one precomposed character per toned vowel
  (all 12 vowels × 5 tones, lower and upper case).
- **FR-012**: The command-line demo MUST show tones without changes to how it is run.

### Key Entities

- **Tone**: one of none, sắc, huyền, hỏi, ngã, nặng. It belongs to the **word**, not to a letter
  the user picked, and is displayed on the vowel chosen by the placement rules.
- **Word in progress** (from 001): the letters typed so far, now plus the word's tone.
- **Placement rule**: given the letters of a word, chooses which vowel displays the tone.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All 120 toned vowels (12 vowels × 5 tones × lower/upper case) render correctly.
- **SC-002**: A published table of at least 60 entries, covering every placement rule and every
  edge case above, produces the expected spelling for 100% of entries. Entries are real
  Vietnamese words wherever a rule is reachable by real words; rules that only non-words reach
  (rule 5, rule 6 with three vowels) use synthetic entries.
- **SC-003**: Every feature 001 test case still passes unchanged, except the expectations that
  encoded 001's temporary rule "tone keys are plain letters" (001 FR-010), which this feature
  supersedes on purpose: `hocj` → `học`, `ddi hocj` → `đi học`, `Ddi Hocj` → `Đi Học`, the CLI
  example `nguowif` → `người`, and pass-through tests whose input contained a tone key after a
  vowel (`world`). Each changed expectation is commented in the test file.
- **SC-004**: 10,000 random key sequences produce no failure, and every output is valid standard
  Unicode text that never contains more than one tone mark per word.
- **SC-005**: Typing still feels instantaneous: each keystroke is handled in well under one
  millisecond on a typical laptop.

## Assumptions

- New-style placement only (`hoà`, `thuý`). Old style (`hòa`, `thúy`) is roadmap feature 009.
- Tone keys may be typed anywhere after the first vowel, typically at the end of the word,
  as in common Telex keyboards.
- Valid-syllable checking is not part of this feature: tones are placed on any letters typed,
  even non-words. Using spelling to decide between a tone and a plain letter belongs to
  feature 004 (restore).
- `y` is a vowel (`tý`, `khuỷu`). `d`/`đ` and all other letters are consonants.
- Backspace, repeated-key cancel and English-word restore are features 003 and 004.
- No change to how the demo is run; it reuses feature 001's line-based design.
