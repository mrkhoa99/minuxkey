# Data Model: Restore English Words

Extends [003's data model](../003-backspace-cancel/data-model.md).

## Engine: changed

| Field | Type | Meaning |
|---|---|---|
| `letters` | `Vec<Letter>` | unchanged |
| `tone` | `Tone` | unchanged (002) |
| `mode` | `Mode` | **replaces `literal: bool`** (003) |
| `keys` | `Vec<char>` | **NEW**: keys of the word in progress, as typed (FR-001). Cleared with the word |
| `config` | `Config` | **NEW**: fixed for the engine's lifetime; kept by `reset()` |

## Mode (enum): NEW, replaces `literal`

| Variant | Set by | Letter keys | Restore checks |
|---|---|---|---|
| `Normal` (default) | new word, `reset()`, Backspace emptying the word | 001–003 rules | yes, if `config.restore` |
| `Cancelled` | a mark or tone cancel (003) | pushed as typed | **never** (FR-010, Q1 = B) |
| `Restored` | a restore while typing (FR-002) | pushed as typed | no (already raw keys) |

## Config (struct): NEW, public

| Field | Type | Default | Meaning |
|---|---|---|---|
| `restore` | `bool` | `true` | Restore non-Vietnamese words to their keys (FR-008) |

## Letter: addition

`Letter::keys(self) -> impl Iterator<Item = char>` (or a small array): the canonical keys that
type this letter, in the letter's case.

| Letter | Keys |
|---|---|
| plain `x` | `x` |
| `â ê ô` | `aa ee oo` |
| `ă` | `aw` |
| `ơ ư` | `ow uw` |
| `đ` | `dd` |

Canonical keys of a word = each letter's keys, then the tone key (`s f r x j`, lowercase) if
there is a tone. Example: `tĩ` → `tix`; `được` → `dduwowcj`, which retypes `được`.

## Spelling tables (`spelling.rs`)

Written as lowercase text with marked letters (`"ươ"`), compared against the word rendered
**without tone and in lowercase**.

### Initials

`b c ch d đ g gh gi h k kh l m n ng ngh nh p ph qu r s t th tr v x`, or none.

### Finals

`c ch m n ng nh p t`, or none. **Stop finals**: `c ch p t`: tone must be sắc or nặng.

### Nuclei

O = valid with no final (open), C = valid before a final (closed).

| Nucleus | O | C | | Nucleus | O | C | | Nucleus | O | C |
|---|---|---|---|---|---|---|---|---|---|---|
| a | ✓ | ✓ | | ia | ✓ | | | iêu | ✓ | |
| ă | | ✓ | | iu | ✓ | | | yêu | ✓ | |
| â | | ✓ | | iê | | ✓ | | oai | ✓ | |
| e | ✓ | ✓ | | yê | | ✓ | | oao | ✓ | |
| ê | ✓ | ✓ | | oa | ✓ | ✓ | | oay | ✓ | |
| i | ✓ | ✓ | | oă | | ✓ | | oeo | ✓ | |
| o | ✓ | ✓ | | oe | ✓ | ✓ | | uây | ✓ | |
| ô | ✓ | ✓ | | oi | ✓ | | | uôi | ✓ | |
| ơ | ✓ | ✓ | | ôi | ✓ | | | uya | ✓ | |
| u | ✓ | ✓ | | ơi | ✓ | | | uyê | | ✓ |
| ư | ✓ | ✓ | | oo | | ✓ | | uyu | ✓ | |
| y | ✓ | | | ua | ✓ | | | ươi | ✓ | |
| ai | ✓ | | | uâ | | ✓ | | ươu | ✓ | |
| ao | ✓ | | | uê | ✓ | ✓ | | | | |
| au | ✓ | | | ui | ✓ | | | | | |
| âu | ✓ | | | uô | | ✓ | | | | |
| ay | ✓ | | | uơ | ✓ | | | | | |
| ây | ✓ | | | uy | ✓ | ✓ | | | | |
| eo | ✓ | | | ưa | ✓ | | | | | |
| êu | ✓ | | | ưi | ✓ | | | | | |
| | | | | ươ | | ✓ | | | | |
| | | | | ưu | ✓ | | | | | |

The implementation task cross-checks this table against the sources in research R3.

## Check algorithm

`split(L)`: every way to write `L = I · V · F` with `I` from the initials (all matching ones, not
only the longest: `gin` is `g·i·n`, `gia` is `gi·a`).

- **`is_valid_syllable(letters, tone)`**: some split has `I` an initial or empty, `V` a nucleus,
  and either `F` empty and `V` open, or `F` a final and `V` closed; and if `F` is a stop final, the
  tone is sắc or nặng.
- **`could_become_valid(letters)`**: for some *variant* of `L` (L itself, plus the last letter with
  each mark the next key could add, plus `uo` → `ươ`), some split has:
  - `V` and `F` empty and `I` a prefix of an initial (`q`, `n`, `ng`, `g`, …); or
  - `I` an initial or empty, `F` empty, and `V` a non-empty prefix of a nucleus; or
  - `I` an initial or empty, `V` a closed nucleus, and `F` a non-empty prefix of a final.

Words with no vowel are never checked (FR-005); the word-end check also skips one-letter words.

## State transitions (letter keys, `config.restore = true`)

```text
           letter key: 003 rules, then could_become_valid?
Normal ───────────────────────────────────────────────────▶ Normal          (yes, or no vowel yet)
  │  └──────────────── no ─────────────────────────────────▶ Restored       (letters := keys, tone := None)
  └── repeat mark/tone key (003 cancel) ───────────────────▶ Cancelled
Cancelled / Restored ── letter key ──▶ same mode (key pushed as typed)
any ── Backspace empties the word ──▶ Normal (reset)
any ── non-letter key ──▶ WordEnded { word: keys if Normal ∧ ≥2 letters ∧ has vowel ∧ !is_valid_syllable,
                                    else preedit }; reset
```

## Walkthrough examples (restore on)

| Keys | After each key | Result |
|---|---|---|
| `class␣` | `c`, `cl`, `cla` ✗ → Restored `cla`, `clas`, `class` | `class` |
| `fix␣` | `f`, `fi` ✗ → Restored, `fix` | `fix` |
| `text␣` | `t`, `te`, `tẽ`, `tẽt` (could become `tét`) · end: tilde + stop final ✗ | `text` |
| `keep␣` | `k`, `ke`, `kê`, `kêp` · end: stop final, no tone ✗ | `keep` |
| `address␣` | `a`, `ad`, `ađ` ✗ → Restored `add`, `addr`, …, `address` | `address` |
| `express␣` | `e`, `ẽ`, `ẽp`, `ẽpr` ✗ → Restored `expr`, …, `express` | `express` |
| `hass␣` | `h`, `ha`, `há`, `has` (Cancelled) · end: never restored | `has` |
| `boss␣` | `b`, `bo`, `bó`, `bos` (Cancelled) | `bos` |
| `bosss␣` | … `bos` (Cancelled), `boss` | `boss` |
| `classs␣` | … Restored at `cla`, `clas`, `class`, `classs` | `classs` |
| `mix␣` | `m`, `mi`, `mĩ` · end: valid | `mĩ` |
| `tieseng␣` | `t`, `ti`, `tie` (variant `tiê`), `tié`, `tiế`, `tiến`, `tiếng` | `tiếng` |
| `tieex⌫t␣` | … `tiễ`, ⌫ `tĩ` (keys `tix`), `tĩt` · end ✗ | `tixt` |
| `ddc␣` | `d`, `đ`, `đc` (no vowel) | `đc` |
| `aa␣` | `a`, `â` · end: one letter, kept | `â` |
| `FiX␣` | `F`, `Fi` ✗ → Restored, `FiX` | `FiX` |
