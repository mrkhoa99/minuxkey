# Research: Free Mark Placement (Telex)

## R1 — Candidates, then the first one that keeps the word Vietnamese

- **Decision**: `mark_key(letters, key)` lists candidate targets in order:
  1. the letter right before the key (today's adjacent rule, so every 001 case is tried first);
  2. the other letters of the word's **vowel group** (`placement::first_vowel_group`, which
     already skips the `u` of `qu` and the `i` of `gi`), from last to first, whose base matches
     the key (`w`: `a`, `o`, `u` and the `uo` pair; `a`/`e`/`o`: the same vowel);
  3. for `d`: the word's first letter, if it is `d`.

  For each candidate, apply the mark to a copy and ask `spelling::could_become_valid`. Take the
  first candidate that passes. If none passes, use candidate 1 if it exists (exactly today's
  behavior, also with restore off) or return `NotMark`.
- **Rationale**: Validity picks the right vowel without a hand-written table per pair:
  `xua` + `w`: `xuă` fails, `xưa` passes; `hoa` + `w`: `hơa` fails, `hoă` passes; `boi` + `w` →
  `bơi`. The fallback keeps every adjacent 001–003 expectation, including non-words with restore
  off (`baoo` → `baô`).
- **Alternatives considered**: (a) a fixed table "vowel pair + `w` → result": duplicates the 004
  nucleus table and drifts from it. (b) Unikey's approach (mark the last eligible vowel): gets
  `xuaw` wrong without extra special cases.

## R2 — Cancel is still a toggle

- **Decision**: if the chosen target already has exactly that mark, remove it (`Cancelled`); for
  the `uo` pair, remove both horns. Unchanged 003 semantics (`aaa` → `aa`, `uoww` → `uow`,
  `uwoww` → `uow`), now also for free targets (`xuaww` → `xuaw`, `didd` → `did`).
- **Rationale**: no new engine state; "press the key again to undo" works wherever the mark went.

## R3 — `uơ` vs `ươ` by what follows

- **Decision**: `w` on `u o` marks both. After every letter key and every Backspace (Normal mode),
  `normalize_uo_horn` looks for `u o` with a horned `o` in the vowel group (not after `q`) and
  sets the `u`'s horn to "is there any letter after the `o`?".
- **Rationale**: The shape depends on the rest of the syllable, which isn't known when `w` is
  typed (`dduow` then `ng`). Recomputing it from the letters, like tone placement, keeps it right
  after any edit: `huow` → `huơ`, `+u` → `hươu`, Backspace → `huơ`. Typing `ư` explicitly
  (`uwow`) also ends as `uơ` when nothing follows; open `ươ` isn't a valid syllable anyway.
- **Alternatives considered**: a flag remembering "the horn came from `w`" (more state, and
  Backspace would need to update it).

## R4 — The 004 stopgap

- **Decision**: `n("ươ", true, true)` back to `n("ươ", false, true)` in `spelling.rs`.
- **Rationale**: Nothing produces open `ươ` any more (R3), and accepting it let `thưở` through.

## R5 — `d` and English words

- **Decision**: free `d` only targets the word's first letter.
- **Rationale**: In Vietnamese, `đ` only starts a syllable. Restricting the target keeps most
  English words with a second `d` invalid, so restore (004) still gives them back (`add`, `odd`).
  `did` → `đi` and `dad` → `đa` become valid Vietnamese and are not restored: the same known limit
  as `mix` → `mĩ` (spec edge case).

## R7 — Free circumflex only before a tone (decided during implementation)

- **Finding**: with free circumflex placement, `express` → `êps`: `e x p r` keeps the word
  possibly Vietnamese (`ẻp`), the second `e` reaches back (`ếp`), and `ss` cancels into a literal
  word that restore never touches. `sense` → `sến` and the 002 row `bansa` → `bấn` the same way.
  A comparison over 353 common English words found only these besides `did`.
- **Decision (maintainer)**: the circumflex reaches back only while the word has no tone
  (`mark_key_with_tone`); after a tone, only the adjacent letter (001). Vietnamese is normally
  typed with the tone last, so `tienes` → `tiến` keeps working.

## R6 — Testing

- `FREE_PLACEMENT` (≥ 40): every row of the spec's three tables, the acceptance scenarios, and the
  edge cases (cancel, uppercase, Backspace with `hươu`, no-target keys, `quaw`).
- `MARKS_AT_END` (≥ 40): common words with every mark key typed after the letters
  (`nguoiwf` người, `dduocwj` được, `tienges` tiếng, `dongd` đong, `vietej` việt…),
  each checked with restore on.
- All earlier tables re-run; changed rows listed in plan.md with a `// 007:` comment.
- Unit tests: candidate order and fallback in `telex.rs`; `normalize_uo_horn` both ways.
