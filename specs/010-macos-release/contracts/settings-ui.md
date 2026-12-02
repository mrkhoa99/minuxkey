# Contract: Menu and Settings window (macOS)

## Menu of MinuxKey's VI/EN icon

```text
Turn Vietnamese Off  (⌃⇧)     ← "On" when off (005)
Settings…                     ← new: opens / brings forward the Settings window
──────────────
MinuxKey 0.1.0                ← disabled, CARGO_PKG_VERSION (005)
```

## Settings window

```text
┌ MinuxKey Settings ─────────────────────── ✕ ┐
│  Input method:   (•) Telex   ( ) VNI          │
│  Tone style:     (•) New (hoà, thuý)          │
│                  ( ) Old (hòa, thúy)          │
│                                               │
│  Changes apply from the next word.            │
└───────────────────────────────────────────────┘
```

| Behavior | Requirement |
|---|---|
| One window; "Settings…" while open brings it to the front | US1-2 |
| Shows the saved values when opened | FR-002 |
| A click saves at once and applies from the next word in every app | FR-003, FR-004 |
| Works while Vietnamese is off | edge case |
| Closing the window keeps the choices | FR-004 |
| No text fields, no network, nothing typed stored | FR-007 |

## Saved values

`defaults read io.github.mrkhoa99.inputmethod.MinuxKey` shows at most three keys:
`vietnameseEnabled` (005), `inputMethod` (`telex`/`vni`), `toneStyle` (`new`/`old`).
