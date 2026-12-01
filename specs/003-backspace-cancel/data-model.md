# Data Model: Backspace & Cancel

Extends [002's data model](../002-telex-tone-marks/data-model.md).

## MarkOutcome (enum): NEW, `telex.rs`

| Variant | Meaning | Engine reaction |
|---|---|---|
| `Applied` | The key added a letter mark (001 rules) | done |
| `Cancelled` | The key's mark was already there and has been removed | push key as plain letter; `literal = true` |
| `NotMark` | The key is not a mark for the end of the word | continue with tone rules |

### Mark rules, both directions

| Tail of letters | Key | Mark | If unmarked → | If already that mark → |
|---|---|---|---|---|
| `[.., u, o]` | `w` | Horn on both | `ươ` (Applied) | `uo` (Cancelled) |
| `[.., a\|e\|o]` | same vowel | Circumflex | `â ê ô` | `a e o` |
| `[.., d]` | `d` | Stroke | `đ` | `d` |
| `[.., a]` | `w` | Breve | `ă` | `a` |
| `[.., o\|u]` | `w` | Horn | `ơ ư` | `o u` |
| anything else, or a different existing mark | — | — | NotMark | NotMark |

## Engine: extended

| Field | Type | Meaning |
|---|---|---|
| `letters` | `Vec<Letter>` | unchanged |
| `tone` | `Tone` | unchanged (002) |
| `literal` | `bool` | **NEW**: set by any cancel; letter keys are pushed as typed while it is set |

`BACKSPACE: char = '\u{8}'` is a **NEW** public constant.

### State transitions

```text
                         letter key (not literal) → marks/tones/push as 001/002
          ┌───────────────────────────────────────────────┐
          ▼                                               │
Empty ──letter──▶ Composing ──repeat mark/tone key──▶ Composing (literal)
  ▲  ▲               │  ▲                                 │   letter key → push as typed
  │  │               │  └── Backspace, letters remain ────┤   Backspace, letters remain → stays literal
  │  │               │      (tone dropped if no vowel)    │
  │  └── Backspace empties the word (reset: tone None, literal false) ◀┘
  │                  │
  └── non-letter key: WordEnded { word, key }; reset
Empty ──Backspace──▶ Empty, returns WordEnded { word: "", key: BACKSPACE } (pass through)
```

### Tone keys after 003 (changes from 002 in **bold**)

| `tone_key(key)` | vowel? | current `tone` | Effect |
|---|---|---|---|
| `Set(t)` | yes | `≠ t` | `tone = t` |
| `Set(t)` | yes | `== t` | **`tone = None`; push key; `literal = true`** (002: push key, tone kept) |
| `Remove` | yes | `≠ None` | `tone = None` |
| `Remove` | yes | `None` | push `z` |
| any | no | any | push key |

## Walkthrough examples

| Keys | After each key | Result |
|---|---|---|
| `ass` | `a`, `á`, `as` (cancel tone → literal) | `as` |
| `asss` | … `as`, `ass` (literal) | `ass` |
| `assf` | … `as`, `asf` (literal: `f` is plain) | `asf` |
| `uoww` | `u`, `uo`, `ươ`, `uow` (cancel horns) | `uow` |
| `uwoww` | `u`, `ư`, `ưo`, `ươ`, `uow` (both horns cancelled: no record of which key made which) | `uow` |
| `aasa` | `a`, `â`, `ấ`, `áa` (cancel circumflex, tone kept, literal) | `áa` |
| `tieengss` | … `tiếng`, `tiêngs` | `tiêngs` |
| `adddress` | `a`, `ad`, `ađ`, `add` (literal), `addr`, `addre`, `addres`, `address` | `address` |
| `vieetj⌫` | … `việt`, `việ` | `việ` |
| `hoaf⌫` | `h`, `ho`, `hoa`, `hoà`, `hò` (tone re-placed) | `hò` |
| `bas⌫a` | `b`, `ba`, `bá`, `b` (no vowel → tone dropped), `ba` | `ba` |
| `ass⌫⌫as` | … `as`, `a` (still literal), empty (reset), `a`, `á` | `á` |
| `⌫` | Empty → `WordEnded { "", ⌫ }` | (passed through) |
