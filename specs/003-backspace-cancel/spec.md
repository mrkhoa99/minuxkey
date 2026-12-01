# Feature Specification: Backspace & Cancel

**Feature Branch**: `003-backspace-cancel`

**Created**: 2026-12-01

**Status**: Implemented (2026-12-01)

**Input**: User description: "Backspace & cancel: while typing a Vietnamese word with Telex, pressing Backspace edits the word in progress correctly instead of breaking it, and pressing a mark or tone key a second time cancels it and types the key as a letter, like Unikey: ass → as, aaa → aa, ddd → dd, aww → aw, uww → uw, and the tone/mark that was cancelled stays cancelled for that word. Backspace on an empty word passes through to the application. The command-line demo needs a way to send Backspace so it can be tried. Restoring English words, free mark placement and OS integration are out of scope."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Cancel a mark or tone by pressing its key again (Priority: P1)

The user typed a key that turned into a mark or tone they did not want (for example, they were
typing an English word or a name). Pressing the same key once more removes that mark or tone and
types the key as an ordinary letter, as in Unikey.

| Keys | Before the last key | Result |
|---|---|---|
| `aaa` | `â` | `aa` |
| `eee` | `ê` | `ee` |
| `ooo` | `ô` | `oo` |
| `ddd` | `đ` | `dd` |
| `aww` | `ă` | `aw` |
| `oww` | `ơ` | `ow` |
| `uww` | `ư` | `uw` |
| `uoww` | `ươ` | `uow` |
| `ass` | `á` | `as` |
| `aff` | `à` | `af` |
| `arr`, `axx`, `ajj` | `ả`, `ã`, `ạ` | `ar`, `ax`, `aj` |

**Why this priority**: Today a mark or tone, once applied, can only be removed with `z` (tones)
or not at all (marks). This makes common words containing `ss`, `ff`, `aa`, `oo`, `dd` (English
`class`, `off`, `book`, names like `Aaron`) impossible to type. It is also the main way Unikey
users correct mistakes.

**Independent Test**: Give the keystrokes of one word and compare: `ass` → `as`, `aaa` → `aa`,
`ddd` → `dd`, `uoww` → `uow`, `tieengss` → `tiêngs`.

**Acceptance Scenarios**:

1. **Given** the word `á` (typed `a`, `s`), **When** the user types `s`, **Then** the word is `as`.
2. **Given** the word `â` (typed `a`, `a`), **When** the user types `a`, **Then** the word is `aa`.
3. **Given** the word `đ` (typed `d`, `d`), **When** the user types `d`, **Then** the word is `dd`.
4. **Given** the word `ươ` (typed `u`, `o`, `w`), **When** the user types `w`, **Then** the word is `uow`.
5. **Given** the word `tiếng` (typed `tieengs`), **When** the user types `s`, **Then** the word is `tiêngs` (only the tone is cancelled; the `ê` stays).

---

### User Story 2 - A cancelled mark or tone stays cancelled (Priority: P1)

After a cancel, the rest of the word is typed literally: no mark or tone is applied any more,
including the one just cancelled. This lets the user finish English words like `class`, `address`
or `coffee` (clarification Q1).

**Why this priority**: Without this, `class` would become `clas` + `s` → `clás` again and
flip on every key. Cancelling is only useful if it sticks.

**Independent Test**: `asss` → `ass`, `aaaa` → `aaa`, `dddd` → `ddd`, `classs` → `class`,
`asssess` → `assess`. (An English word with a doubled letter takes one extra keystroke: the first
repeat cancels, the second is the letter.)

**Acceptance Scenarios**:

1. **Given** the word `as` after cancelling the tone, **When** the user types `s`, **Then** the word is `ass`.
2. **Given** the word `aa` after cancelling the circumflex, **When** the user types `a`, **Then** the word is `aaa`.
3. **Given** the user typed `c`, `l`, `a`, `s`, `s`, **When** they type a final `s`, **Then** the word is `class`.
4. **Given** the word `as` after cancelling the tone, **When** the user types `f`, **Then** the word is `asf`: after a cancel, the word is literal and no other mark or tone applies (clarification Q1).
5. **Given** the user typed `a`, `d`, `d`, `d` (`đ` cancelled → `add`), **When** they type `r`, `e`, `s`, `s`, **Then** the word is `address`.

---

### User Story 3 - Backspace edits the word in progress (Priority: P1)

While a word is being composed, Backspace removes the last character the user sees, and the rest
of the word stays correctly formed. Marks and tones on the remaining letters are kept, and the tone
moves to the right vowel if the vowels change. When there is no word in progress, Backspace is
passed to the application unchanged, so it deletes text as usual.

**Why this priority**: Every typo needs Backspace. Without correct handling, an input method feels
broken immediately, which blocks the macOS release (roadmap 005).

**Independent Test**: Type keys including Backspace (written here as `⌫`): `vieetj⌫` → `việ`,
`hoaf⌫` → `hò`, `bas⌫` → `b`, `bas⌫a` → `ba`, `dd⌫` → empty word, `⌫` on an empty word is passed through.

**Acceptance Scenarios**:

1. **Given** the word `việt`, **When** the user presses Backspace, **Then** the word is `việ`: the last character shown is removed (clarification Q2).
2. **Given** the word `hoà`, **When** the user presses Backspace, **Then** the `a` is removed and the tone moves to the remaining vowel: `hò`.
3. **Given** the word `bá`, **When** the user presses Backspace, **Then** the word is `b`, and the tone is gone because no vowel remains to carry it. Typing `a` then gives `ba`.
4. **Given** the word `đ`, **When** the user presses Backspace, **Then** the word is empty.
5. **Given** no word in progress, **When** the user presses Backspace, **Then** Backspace is passed through to the application unchanged.

---

### User Story 4 - Try Backspace in the demo (Priority: P3)

A developer can try Backspace in the command-line demo, both interactively and with piped input,
even though a terminal normally consumes the Backspace key itself before the program sees it.

**Why this priority**: The demo is how each feature is shown before OS integration (constitution:
every feature ends with something runnable). It is not needed by end users.

**Independent Test**: Entering `vieetj\b` in the demo prints `việ`; piping a line containing a real
Backspace control character gives the same result.

**Acceptance Scenarios**:

1. **Given** the demo is running, **When** the user enters `vieetj\b` (backslash, `b`), **Then** it prints `việ`.
2. **Given** a file containing `vieetj` followed by the Backspace control character, **When** it is piped into the demo, **Then** it prints `việ`.
3. **Given** the demo receives `\b` with no word in progress (e.g. at the start of a line), **When** it processes the line, **Then** the Backspace is passed through and appears in the output as the Backspace control character, exactly like any other pass-through key.

---

### Edge Cases

- **Cancel only applies to the most recent mark or tone of that kind**: `aaa` cancels the `â`
  created by the previous `a`. A key that would not have produced a mark (e.g. `aba` → no `aa`
  pair) is unaffected.
- **`ươ` typed in two steps**: `uwoww` (`ư` from `uw`, `ơ` from `ow`, then `w`) gives `uow`, the
  same as `uoww`. Both horns are cancelled, because the word doesn't record which key created each
  horn. Keystroke history arrives with restore (roadmap 004).
- **Cancelled tone, mark kept**: `tieengss` → `tiêngs`; the `ê` is a mark, not a tone, so it stays.
- **Cancelled mark, tone kept**: `aasa` → `ấ` + `a`: the circumflex is cancelled (`aa`), and the
  tone sắc, applied before the cancel, stays on the first vowel → `áa`. The word is now literal.
- **`z` is unchanged**: it removes a tone as in 002; `zz` types `z` (there is nothing to cancel).
- **Backspace after a cancel**: `ass⌫` → `a`, and the word stays literal (`ass⌫s` → `as`) until the word
  ends or Backspace empties it (an empty word starts fresh: `ass⌫⌫as` → `á`).
- **Backspace removes a marked letter**: `dduowc⌫⌫` → `đư`; the horn on `ư` is kept.
- **Backspace and the tone**: if after Backspace the word still has a vowel, the tone stays and is
  re-placed by the 002 rules (`hoaf⌫` → `hò`, `tuaafn⌫` → `tuầ`); if no vowel remains, the tone is removed.
- **Uppercase**: cancel and Backspace follow 001/002 case rules: `ASS` → `AS`, `AAA` → `AA`,
  `DDD` → `DD`, `VIEETJ⌫` → `VIỆ`.
- **Previous words**: Backspace never re-opens a word that was already committed; once the word has
  ended, Backspace goes to the application.

## Clarifications

### Session 2026-12-01

- Q: After a cancel, do other marks and tones still work in that word? → A: Option B: **after any
  cancel the word is literal**. No further marks or tones are applied until the word ends or
  Backspace empties it (`assf` → `asf`, `adddress` → `address`, `cofffee` → `coffee`). Marks and
  tones applied *before* the cancel stay (`tieengss` → `tiêngs`).
- Q: What does Backspace remove? → A: Option A: **the last character shown** (`việt` → `việ`), like
  Unikey and most IMEs.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Typing a mark key right after the letter mark it created MUST remove that mark and add
  the key as a plain letter: `aaa` → `aa`, `eee` → `ee`, `ooo` → `oo`, `ddd` → `dd`, `aww` → `aw`,
  `oww` → `ow`, `uww` → `uw`, `uoww` → `uow`.
- **FR-002**: Typing the key of the word's current tone MUST remove the tone and add the key as a plain
  letter: `ass` → `as` (and likewise for `f`, `r`, `x`, `j`).
- **FR-003**: After any cancel, the word MUST be literal: every further key, including the cancelled
  key, is added as a plain letter (`asss` → `ass`, `aaaa` → `aaa`, `assf` → `asf`) until the word
  ends or Backspace empties it.
- **FR-004**: Marks and tones applied before the cancel, other than the cancelled one, MUST be kept
  (`tieengss` → `tiêngs`, `aasa` → `áa`).
- **FR-005**: Backspace with a word in progress MUST remove the last character shown and keep the
  rest of the word correctly formed under the 001 and 002 rules.
- **FR-006**: After Backspace, the word's tone MUST be kept if a vowel remains (re-placed by the 002
  rules), and removed if no vowel remains.
- **FR-007**: Backspace with no word in progress MUST be passed through to the application unchanged.
- **FR-008**: When Backspace leaves the word empty, the word MUST start fresh: no tone, and not literal.
- **FR-009**: Case MUST follow features 001/002 (the first key's case wins; tone keys and Backspace never change case).
- **FR-010**: The demo MUST accept `\b` (backslash followed by `b`), the Backspace control character
  (U+0008) and DEL (U+007F, which many terminals send for the Backspace key) as Backspace,
  interactively and when piped.
- **FR-011**: Everything else from features 001 and 002 MUST be unchanged, except the expectations this
  feature replaces on purpose (listed below).

### Expectations replaced on purpose

Features 001 and 002 deferred cancellation to this feature and pinned the interim behavior in tests.
These expectations change, and each changed test MUST carry a comment naming this feature:

| Test table | Input | Old (001/002) | New (003) |
|---|---|---|---|
| 001 `LOWERCASE` | `aaa`, `eee`, `ooo`, `ddd`, `aww` | `âa`, `êe`, `ôo`, `đd`, `ăw` | `aa`, `ee`, `oo`, `dd`, `aw` |
| 001 `MIXED_CASE` | `AAA`, `DDD` | `ÂA`, `ĐD` | `AA`, `DD` |
| 002 `CHANGE_REMOVE` | `ass`, `baff`, `vieetjj` | `ás`, `bàf`, `việtj` | `as`, `baf`, `viêtj` |
| 002 `TONE_CASE` | `ASS` | `ÁS` | `AS` |

001's quickstart example `aaa → âa` changes to `aaa → aa`. Feature 002's clarification Q1 ("the same
tone key again is a plain letter, tone kept") is superseded by FR-002.

### Key Entities

- **Word in progress** (001/002): letters plus the word's tone. It now also remembers whether it has
  become **literal** after a cancel (FR-003).
- **Backspace**: a key that edits the word in progress, or is passed through when there is none.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A published table of at least 40 cancel and Backspace cases, covering every row of the
  User Story 1 table, every acceptance scenario and every edge case, produces the expected word for 100% of entries.
- **SC-002**: These English words can be typed exactly as spelled with Telex enabled, using only
  cancels (no `z`, no Backspace): `classs` → `class`, `bosss` → `boss`, `passs` → `pass`,
  `offf` → `off`, `boook` → `book`, `asssess` → `assess`,
  `successs` → `success`, `adddress` → `address`, `cofffee` → `coffee`.
- **SC-003**: All 001 and 002 tests pass, except the expectations listed under "Expectations replaced on
  purpose", which are updated with comments.
- **SC-004**: 10,000 random key sequences including Backspace produce no failure; every output is valid
  Unicode text with at most one tone per word.
- **SC-005**: Typing still feels instantaneous: each keystroke, including Backspace, is handled in well
  under one millisecond on a typical laptop.

## Assumptions

- Behavior follows Unikey's Telex wherever the description says "like Unikey".
- Backspace only affects the word in progress. Editing words that were already committed is the
  application's job (the IME passes Backspace through).
- `\b` is chosen for the demo because terminals consume the real Backspace key while editing a line. A
  literal backslash followed by `b` is very rare in Vietnamese text; this choice affects only the demo.
- Restoring English words automatically (roadmap 004) and free mark placement (roadmap 007) are out of
  scope. SC-002 relies only on cancels the user types.
- No OS integration (roadmap 005).
