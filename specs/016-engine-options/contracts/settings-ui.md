# Contract: macOS Settings window (extends 010's contracts/settings-ui.md)

```text
┌ MinuxKey Settings ──────────────────────────────────────── ✕ ┐
│  Input method:    (•) Telex   ( ) VNI                          │
│  Tone style:      (•) New (hoà, thuý)                          │
│                   ( ) Old (hòa, thúy)                          │
│  English words:   [✓] Restore (text stays text)                │
│  Mark placement:  (•) Free (dduongw → đương)                   │
│                   ( ) Strict (marks only right after a letter) │
│  Split vowels:    (•) Tone on first group (minus → mínu)       │
│                   ( ) Tone on last group (minus → minú)        │
│                   ( ) Tone key as a letter (minus → minus)     │
│                   Only when Restore is off.                    │
│                                                                │
│  Changes apply from the next word.                             │
└────────────────────────────────────────────────────────────────┘
```

| Behavior | Requirement |
|---|---|
| Shows the saved values when opened | FR-007 |
| A click saves at once (`NSUserDefaults`) and applies from the next word | FR-007 |
| Restore is a checkbox; placement and split vowels are radio groups (one action per group, the button's `tag` says which choice, as 010) | FR-006 |
| The "Only when Restore is off" note is secondary-colored text; the radios stay enabled | research R6 |
| Fits on a 13-inch screen (window ≈ 460 × 360 points) | spec edge case |
| No text fields, nothing typed stored | FR-008 |

## Saved values

`defaults read io.github.mrkhoa99.inputmethod.MinuxKey` shows at most six keys: the three of 010
plus `restore` (`on`/`off`), `markPlacement` (`free`/`strict`), `splitTone`
(`first`/`last`/`plain`).
