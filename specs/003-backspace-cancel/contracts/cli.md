# Contract: `minuxkey-cli` — changes in feature 003

Builds on [001's CLI contract](../../001-telex-letter-marks/contracts/cli.md). Usage is unchanged.

| Input | Treated as |
|---|---|
| `\b` (backslash followed by `b`) | Backspace, for typing interactively; the terminal consumes the real key |
| U+0008 (BS) | Backspace (piped input) |
| U+007F (DEL) | Backspace (what many terminals send for the Backspace key) |

A Backspace with no word in progress is passed through, so the output line contains U+0008.

## Examples

```text
$ printf 'vieetj\\b\nhoaf\\b\nbas\\ba\nclasss bosss\nadddress cofffee\n' | minuxkey-cli
việ
hò
ba
class boss
address coffee
```

> **004 note**: restore is on by default since feature 004. With the default config this example
> prints `vieej` (`việ` is not a complete syllable), `classs boss` and `adddress coffee`. Run
> `minuxkey-cli --no-restore` to get the output above. See
> [004's CLI contract](../../004-restore-english-words/contracts/cli.md).
