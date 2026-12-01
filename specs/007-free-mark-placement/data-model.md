# Data Model: Free Mark Placement (Telex)

No new fields in `Engine` or `Letter`; this feature changes *which* letter a mark key changes.

## Mark keys and their candidates (research R1)

| Key | Mark | Candidates, in order |
|---|---|---|
| `w` | horn (`o`→`ơ`, `u`→`ư`, both for `uo`) or breve (`a`→`ă`) | 1. the letter before the key (or the `uo` pair ending there) · 2. the `uo` pair, then `a`/`o`/`u` in the vowel group, last to first |
| `a` / `e` / `o` | circumflex (`â` `ê` `ô`) | 1. the letter before the key, if the same vowel · 2. the same vowel in the vowel group, last to first |
| `d` | stroke (`đ`) | 1. the letter before the key, if `d` · 2. the word's first letter, if `d` |

The vowel group is `placement::first_vowel_group` (002), which skips the `u` of `qu…` and the
`i` of `gi…` (so `quaw` → `quă`, never `qưa`).

## Choosing

```text
for candidate in candidates:
    if candidate already has this mark → remove it (uo pair: both) → Cancelled     (003 toggle)
    if word with the mark applied could still be Vietnamese → apply → Applied
if candidate 1 exists → apply it anyway (today's behavior) → Applied
else → NotMark (the key is a tone key or a plain letter)
```

## `uơ` / `ươ` (FR-003)

`normalize_uo_horn(letters)`, run after each letter key and Backspace in `Normal` mode:

| Vowel group contains | Letter after the `o`? | Result |
|---|---|---|
| `u` + `ơ` (or `ư` + `ơ`), not after `q` | no | `uơ` (`thuở`, `huơ`) |
| same | yes (`n`, `ng`, `c`, `i`, `u`, …) | `ươ` (`đương`, `người`, `rượu`) |

## Walkthrough

| Keys | After each key | Result |
|---|---|---|
| `xuaw` | `x`, `xu`, `xua`, `xưa` (`xuă` not Vietnamese; `xưa` is) | `xưa` |
| `dduongw` | `d`, `đ`, `đu`, `đuo`, `đuon`, `đuong`, `đương` | `đương` |
| `thuowr` | … `thuo`, `thuơ` (nothing after `o`), `thuở` | `thuở` |
| `huowu` | `h`, `hu`, `huo`, `huơ`, `hươu` (a vowel follows) | `hươu` |
| `did` | `d`, `di`, `đi` (`d` marks the first letter) | `đi` |
| `tienes` | … `tien`, `tiên`, `tiến` | `tiến` |
| `xuaww` | … `xưa`, `xua` + `w` (cancel → literal) | `xuaw` |
| `quaw` | `q`, `qu`, `qua`, `quă` (`u` belongs to `qu`) | `quă` |
