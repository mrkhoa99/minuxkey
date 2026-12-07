# Contract: Windows and Linux menus

## Windows: the VI/EN indicator menu (right click; language bar menu)

```text
Turn Vietnamese Off
──────────────
● Telex
  VNI
──────────────
● Tone style: new (hoà)
  Tone style: old (hòa)
──────────────
✓ Restore English words (text stays text)           ← new: check mark, toggles
──────────────
● Marks: free (dduongw → đương)                      ← new radio group
  Marks: strict (only right after a letter)
──────────────
● Split vowels: tone on first group (minus → mínu)  ← new radio group
  Split vowels: tone on last group (minus → minú)
  Split vowels: tone key as a letter (minus → minus)
  Split vowels apply only when restore is off        ← grayed, not selectable
──────────────
About MinuxKey…
```

Both menu paths (pop-up and `ITfMenu`) come from the same list. Choosing an item saves it
(compartment + registry) and every app uses it from the next word.

## Linux: the IBus menu (GNOME top bar, VI/EN)

```text
Vietnamese (VI)
──────────────
● Telex
  VNI
──────────────
● New style (hoà)
  Old style (hòa)
──────────────
[on] Restore English words (text stays text)        ← new: toggle (switch)
──────────────
● Marks: free (dduongw → đương)                      ← new radio group
  Marks: strict (only right after a letter)
──────────────
● Split vowels: first group (minus → mínu)          ← new radio group; tooltip:
  Split vowels: last group (minus → minú)                "Only when Restore English words
  Split vowels: tone key as a letter (minus → minus)      is off."
──────────────
MinuxKey 0.x.y
```

Property keys: `restore` (toggle), `placement.free`, `placement.strict`, `split.first`,
`split.last`, `split.plain`. Choosing saves the settings file at once and applies from the next
word.
