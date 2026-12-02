# Feature Specification: Restore English Words

**Feature Branch**: `004-restore-english-words`

**Created**: 2026-12-01

**Status**: Implemented (2026-12-01)

**Input**: User description: "for 004 Restore English words" (roadmap 004: "Restore raw keys for
non-Vietnamese words (`text`, `class`, `fix`)").

## User Scenarios & Testing *(mandatory)*

### User Story 1 - English words come out as typed (Priority: P1)

The user types an English word (or code, a name, a URL fragment) without switching Telex off.
When the letters can no longer be a Vietnamese syllable, the input method gives back exactly the
keys that were typed, the way Unikey's "restore keys for invalid words" works.

| Keys | Telex alone (001–003) | With restore |
|---|---|---|
| `text` | `tẽt` | `text` |
| `next` | `nẽt` | `next` |
| `fix` | `fĩ` | `fix` |
| `case` | `cáe` | `case` |
| `class` | `clas` | `class` |
| `good` | `gôd` | `good` |
| `book` | `bôk` | `book` |
| `keep` | `kêp` | `keep` |
| `address` | `ađres` | `address` |
| `before` | `bẻoe` | `before` |

**Why this priority**: Roadmap 005 ships the macOS input method for daily use. Daily typing mixes
Vietnamese with English words, code and names; without restore, every such word is corrupted and
must be fixed by hand. The constitution (principle III) requires the engine not to corrupt text
that is not Vietnamese.

**Independent Test**: Give the keystrokes of each word above followed by a space; the output is the
keys exactly as typed.

**Acceptance Scenarios**:

1. **Given** no word in progress, **When** the user types `text` and a space, **Then** the output is `text `.
2. **Given** no word in progress, **When** the user types `fix`, **Then** the word shows `fix` (restored as soon as `fi` could not be Vietnamese, so `x` is a plain letter).
3. **Given** no word in progress, **When** the user types `class`, **Then** the word shows `class` (restored at `cla`, so neither `s` is a tone).
4. **Given** no word in progress, **When** the user types `keep` and a space, **Then** the output is `keep ` (`kêp` is a valid start of a syllable while typing, but a finished syllable ending in `p` needs a sắc or nặng tone).
5. **Given** the user typed `has` (`há`), **When** they type `s` and the word ends, **Then** the output is `has`: a word with a cancel is kept as shown, not restored (clarification Q1).
6. **Given** the user types `Text` or `TEXT`, **When** the word ends, **Then** the output is `Text` or `TEXT`: the keys come back with the case they were typed in.

---

### User Story 2 - Vietnamese words are never restored (Priority: P1)

Restore must never undo a correct Vietnamese word, in any key order that features 001–003 accept.

**Why this priority**: A false restore breaks the main job of the product. Users stop trusting an
input method that occasionally un-types their Vietnamese.

**Independent Test**: Every word from the 001–003 test tables that is a valid Vietnamese syllable
(`tiếng`, `được`, `người`, `rượu`, `khuỷu`, `quốc`, `giữa`, …), typed in each key order those
features accept (e.g. `tieengs` and `tieseng`), comes out unchanged; so does a list of common
Vietnamese words.

**Acceptance Scenarios**:

1. **Given** no word in progress, **When** the user types `tieseng` (tone typed early), **Then** the word is `tiếng` and is never restored along the way.
2. **Given** no word in progress, **When** the user types `dduowcj`, **Then** the word is `được`.
3. **Given** the word `đc` (a common chat abbreviation with no vowel), **When** the word ends, **Then** it stays `đc`.
4. **Given** no word in progress, **When** the user types `aa` and a space, **Then** the output is `â ` (a single vowel letter on its own is always kept).

---

### User Story 3 - Restore can be switched off (Priority: P2)

A user (or a test) can turn restore off and get exactly the behavior of features 001–003. The
command-line demo has an option for it.

**Why this priority**: Some users prefer Telex to transform every key (Unikey has this switch), and
it lets the existing 001–003 test tables keep checking the mark and tone rules on their own. The
settings screen that exposes it to end users is roadmap 014.

**Independent Test**: With restore off, `text` gives `tẽt` and every 001–003 test passes unchanged.

**Acceptance Scenarios**:

1. **Given** restore is off, **When** the user types `text`, **Then** the word is `tẽt`.
2. **Given** the demo is started with restore off, **When** it processes `text class`, **Then** it prints `tẽt clas`.
3. **Given** the demo is started normally, **When** it processes `text class`, **Then** it prints `text class`.

---

### Edge Cases

- **Restore makes the word literal**: after a restore, the rest of the word is typed as plain
  letters (like after a cancel in 003): `fix` → `fi` is restored, then `x` is a letter.
- **Restore is decided as early as possible**: as soon as no further key could turn the word into a
  valid Vietnamese syllable, the word is restored and shown as typed (`cla` in `class`, `fi` in
  `fix`, `ađ` in `address`, `ẽpr` in `express`). The tone doesn't count while typing, because a
  later tone key can still change it: `tẽt` could become `tét`. Words that are only incomplete
  (`tẽt`, `kêp`, `tiê`) are checked again when the word ends, so `text` is restored at the space.
- **Valid Vietnamese spelling that is also English**: restore uses spelling rules, not a
  dictionary, so words that are valid Vietnamese stay Vietnamese: `mix` → `mĩ`, `has` → `há`,
  `is` → `í`, `tree` → `trê`, `see` → `sê`. The 003 cancel still works for these (`iss` → `is`).
- **No vowel**: a word without a vowel is never restored (`đc`, `nh`, `str`).
- **Single vowel letter**: a word that is one vowel letter with marks or tone is always kept
  (`â`, `ă`, `ế`), so typing letter names keeps working.
- **Cancel, then the word is invalid**: a cancel means "keep what I see", so a word that had a
  cancel is never restored (clarification Q1): `hass` → `has`, `iss` → `is`, `boss` → `bos`,
  `coffee` → `cofee`. English words whose doubled letter is a cancel key right after a valid start
  still need 003's extra key, and all 003 results stay the same: `bosss` → `boss`,
  `offf` → `off`, `cofffee` → `coffee`, `boook` → `book`.
- **Restore before any cancel wins**: if the word was already restored, later repeated keys are
  plain letters, not cancels: `classs` → `classs` (type `class`), `adddress` → `adddress`.
- **Backspace after a restore**: removes the last character; the word stays literal until it is
  empty (003 FR-008). `fix⌫` → `fi`, and a following `s` is a plain letter: `fix⌫s` → `fis`.
- **Backspace before a restore**: the remembered keys follow what is shown, as if the remaining
  word had been typed in the usual order (letters, then marks, then the tone). Example: `tieex`
  shows `tiễ`; Backspace gives `tĩ` (remembered keys `tix`); `t` then makes `tĩt`, which can never
  be valid, so the word becomes `tixt`.
- **Vowels split by consonants** (002 FR-008a) are not a Vietnamese syllable, so they are restored:
  `bansa` → `bansa`, `bananas` → `bananas`.
- **Uppercase and mixed case**: the restored text is the keys with the case they were typed in
  (`FiX` → `FiX`). After Backspace the keys are rebuilt from what is shown, and each rebuilt key
  takes the case of its letter (the first key's case wins, 001), so the case may differ from what
  was typed: `Ddaw⌫ak` → `DDak`. The tone key takes the case of the letter that shows the tone.
  The property test compares letters ignoring case for this reason.
- **Previous words** are never changed; restore only affects the word in progress.

## Clarifications

### Session 2026-12-01

- Q: After a cancel (003), should restore still apply when the word ends invalid? → A: Option B:
  **no; a cancel means "keep what I see"**. `hass` → `has` and `iss` → `is` stay typeable, and every
  003 result is unchanged (`bosss` → `boss`, `cofffee` → `coffee`); `boss` alone gives `bos`.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The engine MUST remember the keys that produced the word in progress, in the order
  and case typed.
- **FR-002**: When restore is on and the word in progress has a vowel and can no longer become a
  valid Vietnamese syllable whatever keys follow (ignoring the tone, which later keys can change), the word MUST be replaced by its remembered keys
  and become literal (003 FR-003).
- **FR-003**: When restore is on and a word ends while it is not a complete valid Vietnamese
  syllable, the committed word MUST be its remembered keys.
- **FR-004**: A valid Vietnamese syllable is: an optional initial consonant (`b c ch d đ g gh gi h
  k kh l m n ng ngh nh p ph qu r s t th tr v x`), a standard Vietnamese vowel combination, an
  optional final consonant (`c ch m n ng nh p t`), and a tone, where a syllable ending in `c`,
  `ch`, `p` or `t` takes only sắc or nặng. The exact vowel combinations allowed with and without a
  final are listed in the plan, from a cited Vietnamese spelling reference.
- **FR-005**: Words without a vowel, and words that are a single vowel letter, MUST never be restored.
- **FR-006**: Any word that features 001–003 produce as a valid Vietnamese syllable MUST NOT be
  restored, whatever key order those features accept for it.
- **FR-007**: Backspace MUST keep the remembered keys consistent with the word shown, so a later
  restore gives back keys that would type the remaining word.
- **FR-008**: Restore MUST be on by default and MUST be possible to switch off. With restore off,
  behavior MUST be exactly that of features 001–003.
- **FR-009**: The demo MUST have an option to switch restore off.
- **FR-010**: A word in which a mark or tone was cancelled (003 FR-001, FR-002) MUST NOT be
  restored, either while typing or when the word ends; it is committed as shown.
- **FR-011**: The remembered keys are part of the word in progress only: they MUST be discarded
  when the word ends and MUST NOT be logged or stored (constitution IV).

### Expectations replaced on purpose

With restore on, some 001–003 expectations for non-words change. The 001–003 tables run with restore
off and stay unchanged; the 004 table pins the new results, for example:

| Input | 001–003 | 004 (restore on) |
|---|---|---|
| `book` | `bôk` | `book` |
| `case` | `cáe` | `case` |
| `bansa`, `bananas` | `bána`, `bánana` | `bansa`, `bananas` |
| `heet`, `mawt`, `uwt` | `hêt`, `măt`, `ưt` | `heet`, `mawt`, `uwt` |
| `classs`, `adddress`, `successs` | `class`, `address`, `success` | `classs`, `adddress`, `successs` (now typed `class`, `address`, `success`) |

### Key Entities

- **Word in progress** (001–003): letters, tone and the literal flag. It now also holds the
  **remembered keys** (FR-001).
- **Restore setting**: on or off, given to the engine as plain configuration.
- **Spelling rules**: the initial consonants, vowel combinations, final consonants and tone rule
  that define a valid Vietnamese syllable (FR-004).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: These English words, typed naturally with Telex on, come out exactly as typed: `text`,
  `next`, `fix`, `file`, `case`, `class`, `good`, `book`, `keep`, `address`, `success`, `about`,
  `before`, `string`, `express`.
- **SC-002**: A published table of at least 40 restore cases, covering every acceptance scenario and
  edge case, produces the expected result for 100% of entries.
- **SC-003**: Every valid Vietnamese word in the 001–003 tables, plus a list of at least 200 common
  Vietnamese words in Telex, comes out unchanged with restore on (zero false restores).
- **SC-004**: With restore off, all 001–003 tests pass unchanged.
- **SC-005**: 10,000 random key sequences, including Backspace, produce no failure with restore on
  or off; a restored word is always exactly its typed keys.
- **SC-006**: Typing still feels instantaneous: each keystroke is handled in well under one
  millisecond on a typical laptop.

## Assumptions

- Behavior follows Unikey's "restore keys for invalid words" where this spec doesn't say otherwise.
- Validity is decided by Vietnamese spelling rules, not by an English or Vietnamese dictionary.
  English words that are valid Vietnamese spelling stay Vietnamese (edge cases).
- Spelling pairs that depend on the next vowel (`c`/`k`, `g`/`gh`, `ng`/`ngh`) are not checked:
  `ce` or `ka` is accepted. This keeps the rules small and only affects rare cases.
- The user-facing settings screen for the restore switch is roadmap 014; this feature provides the
  switch in the engine and the demo.
- Free mark placement (roadmap 007), VNI (008) and OS integration (005) are out of scope.
