# Contract: `minuxkey-core` public API — changes in feature 002

**The public API is unchanged.** `Engine`, `KeyOutcome`, `Engine::{new, process_key, preedit,
reset}` and `transform_text` keep the signatures from
[001's contract](../../001-telex-letter-marks/contracts/core-api.md). The CLI contract
([001 cli.md](../../001-telex-letter-marks/contracts/cli.md)) is also unchanged. Only its
output now includes tones.

## Behavior additions (guarantees)

| Guarantee | Source |
|---|---|
| `s f r x j` (any case) add a tone when the word has a vowel; otherwise they are plain letters | FR-001, FR-007 |
| `preedit()` shows the tone on the vowel chosen by the placement rules for the current letters | FR-002, FR-003 |
| A different tone key replaces the tone; the same key is a plain letter; `z` removes a tone or is a plain letter | FR-004–FR-006 |
| At most one tone per word; only the first vowel group can carry it | FR-008, FR-008a |
| Output characters are drawn from: input non-letters, ASCII letters, and the 134 Vietnamese letters (14 from 001 + 120 toned vowels) | FR-011 |
| Everything that 001 guaranteed for input without tone keys is unchanged | FR-009, SC-003 |

`reset()` and a word-ending key now also clear the word's tone.

**Changed 001 expectations** (001 FR-010 "tone keys are plain letters" is superseded): the 001 CLI
contract example now prints `đi học` and `người` instead of `đi hocj` and `ngươif`.
