# Data Model: Telex Letter Marks

All types live in `minuxkey-core`. Nothing is persisted.

## Mark (enum)

The diacritic that changes a letter's shape. Tones are separate and arrive in feature 002.

| Variant | Applies to | Result (lower / upper) | Telex key |
|---|---|---|---|
| `None` | any | unchanged | — |
| `Circumflex` | a, e, o | â Â, ê Ê, ô Ô | repeat the vowel |
| `Breve` | a | ă Ă | `w` |
| `Horn` | o, u | ơ Ơ, ư Ư | `w` (also `uo`+`w` → ươ) |
| `Stroke` | d | đ Đ | `dd` |

Validation: `render` only uses a (base, mark) pair from this table. Any other pair renders the
plain base letter. The rules never create such a pair, and the property tests check that the
output is always NFC.

## Letter (struct)

One visible letter of the word in progress.

| Field | Type | Meaning |
|---|---|---|
| `base` | `char` | Lowercase ASCII letter `a`–`z` as typed |
| `upper` | `bool` | Whether the key that created this letter was uppercase (FR-003: first key's case wins) |
| `mark` | `Mark` | Diacritic currently applied |

Derived: `Letter::to_char(&self) -> char`, the precomposed NFC character.

## Engine (struct)

| Field | Type | Meaning |
|---|---|---|
| `letters` | `Vec<Letter>` | The word in progress |

Kept private, so later features can add fields (`raw_keys` for restore 004, tone state for 002)
without breaking the API.

### State transitions (per `process_key(key)`)

```text
            key is ASCII letter
  ┌──────────────────────────────────────────┐
  │                                          ▼
Empty ──letter──▶ Composing ──letter──▶ Composing
  ▲                 │   (mark rule applied → modify last letter(s),
  │                 │    otherwise → push Letter{base, upper, None})
  │                 │
  │   non-letter key│  → KeyOutcome::WordEnded { word: preedit, key }
  └─────────────────┘    letters cleared
```

- From **Empty**, a non-letter key returns `WordEnded { word: "", key }`, so the caller just
  emits the key.
- `reset()` returns to Empty from any state and discards the word without returning it. A
  frontend uses this when focus changes.

## Rule (Telex, adjacent only — clarification Q1 = B)

Checked in order against the end of `letters` when an ASCII letter `k` arrives
(case-insensitive):

| # | Condition on tail of `letters` | `k` | Effect |
|---|---|---|---|
| 1 | `[.., u(None), o(None)]` | `w` | both → `Horn` (ươ) |
| 2 | `[.., x(None)]` where `x == k` and `k ∈ {a, e, o}` | same vowel | `x.mark = Circumflex` |
| 3 | `[.., d(None)]` | `d` | `Stroke` |
| 4 | `[.., a(None)]` | `w` | `Breve` |
| 5 | `[.., o(None)]` or `[.., u(None)]` | `w` | `Horn` |
| — | anything else | any | push `Letter { base: k.lower, upper: k.is_uppercase, mark: None }` |
