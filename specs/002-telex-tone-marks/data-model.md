# Data Model: Telex Tone Marks

Extends [001's data model](../001-telex-letter-marks/data-model.md). All types are private to
`minuxkey-core`.

## Tone (enum) — NEW

| Variant | Vietnamese | Telex key | Index | Example on `a` |
|---|---|---|---|---|
| `None` (default) | ngang | — / `z` removes | 0 | a |
| `Acute` | sắc | `s` | 1 | á |
| `Grave` | huyền | `f` | 2 | à |
| `HookAbove` | hỏi | `r` | 3 | ả |
| `Tilde` | ngã | `x` | 4 | ã |
| `DotBelow` | nặng | `j` | 5 | ạ |

## Toned vowel table (rendering) — NEW, `tone::apply`

| Vowel | none | sắc | huyền | hỏi | ngã | nặng |
|---|---|---|---|---|---|---|
| a | a | á | à | ả | ã | ạ |
| ă | ă | ắ | ằ | ẳ | ẵ | ặ |
| â | â | ấ | ầ | ẩ | ẫ | ậ |
| e | e | é | è | ẻ | ẽ | ẹ |
| ê | ê | ế | ề | ể | ễ | ệ |
| i | i | í | ì | ỉ | ĩ | ị |
| o | o | ó | ò | ỏ | õ | ọ |
| ô | ô | ố | ồ | ổ | ỗ | ộ |
| ơ | ơ | ớ | ờ | ở | ỡ | ợ |
| u | u | ú | ù | ủ | ũ | ụ |
| ư | ư | ứ | ừ | ử | ữ | ự |
| y | y | ý | ỳ | ỷ | ỹ | ỵ |

Uppercase is derived with `to_uppercase()`, giving 120 characters in total (SC-001).

## Letter — extended

| Addition | Meaning |
|---|---|
| `fn is_vowel(self) -> bool` | `base` ∈ {a, e, i, o, u, y} |
| `fn has_vowel_mark(self) -> bool` | vowel with `mark` ∈ {Circumflex, Breve, Horn} |
| `fn to_char_with(self, tone: Tone) -> char` | marked char → `tone::apply` → uppercase if `upper` |

## Engine — extended

| Field | Type | Meaning |
|---|---|---|
| `letters` | `Vec<Letter>` | unchanged |
| `tone` | `Tone` | **NEW**: the word's tone. Reset to `None` at a word boundary and by `reset()` |

### Tone key handling (per `process_key(key)` for an ASCII letter, after the 001 mark rules)

| `tone_key(key)` | `tone_position(letters)` | Current `tone` | Effect |
|---|---|---|---|
| `Some(Set(t))` | `Some(_)` | `≠ t` | `tone = t` (absorbed) |
| `Some(Set(t))` | `Some(_)` | `== t` | push plain letter (Q1) |
| `Some(Remove)` | `Some(_)` | `≠ None` | `tone = None` (absorbed) |
| `Some(Remove)` | `Some(_)` | `None` | push plain letter |
| `Some(_)` | `None` | any | push plain letter (no vowel, FR-007) |
| `None` | — | — | push plain letter |

## Placement algorithm — NEW, `placement.rs`

```text
first_vowel_group(letters) -> Option<start..end>
    start = index of first vowel; end = first non-vowel after start (or len)
    if start == 1 and end - start >= 2 and letters[0..2] is "qu" or "gi":   # rule 1
        start += 1
    ── single choke point for the future "which vowel group" setting (roadmap 012) ──

tone_position(letters) -> Option<usize>
    group = first_vowel_group(letters)?                       # None → no vowel
    if any letter in group has_vowel_mark → last such index   # rule 2
    if group.len() == 1 → group.start                         # rule 3
    if group's first two bases ∈ {oa, oe, uy} → group.start+1 # rule 4
    if group.end < letters.len() → group.end - 1              # rule 5 (final consonant)
    if group.len() == 2 → group.start else group.start + 1    # rule 6
```

### Rule walkthrough examples

| Keys | Letters (after marks) | Group | Rule | Result |
|---|---|---|---|---|
| `tieengs` | t i ê n g | i ê | 2 | tiếng |
| `dduowcj` | đ ư ơ c | ư ơ | 2 (last marked) | được |
| `hoaf` | h o a | o a | 4 | hoà |
| `toanf` | t o a n | o a | 4 | toàn |
| `muaf` | m u a | u a | 6 | mùa |
| `ngoaif` | n g o a i | o a i | 4 | ngoài |
| `quas` | q u a | ~~u~~ a | 1 → 3 | quá |
| `quys` | q u y | ~~u~~ y | 1 → 3 | quý |
| `giaf` | g i a | ~~i~~ a | 1 → 3 | già |
| `gif` | g i | i | 3 | gì |
| `cas` + `e` | c a e | a e (`s` was absorbed, so the vowels are adjacent) | 6 | cáe |
| `bans` + `a` | b a n a | a (first group only; the second `a` is split off by `n`) | 3 | bána |
