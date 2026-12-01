# Contract: `minuxkey-cli` — changes in feature 008

Builds on [004](../../004-restore-english-words/contracts/cli.md).

```text
minuxkey-cli [--method telex|vni] [--no-restore]
minuxkey-cli --help
```

| Argument | Behavior |
|---|---|
| (none) | Telex, restore on (unchanged) |
| `--method telex`, `--method=telex` | Telex |
| `--method vni`, `--method=vni` | VNI |
| `--method` with no value or another value | Usage on stderr, exit `2`, stdin not read |
| `--no-restore` | Restore off, with either method |
| `--help`, `-h` | Usage on stdout (now listing `--method`), exit `0` |

Arguments may come in any order; the last `--method` wins. Input, output, Backspace mapping,
errors and privacy are unchanged.

## Examples

```text
$ printf 'tieng61 vie65t\n' | minuxkey-cli --method vni
tiếng việt

$ printf 'tieesng 2024\n' | minuxkey-cli
tiếng 2024
```
