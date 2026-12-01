# Contract: `minuxkey-cli` — changes in feature 004

Builds on [001](../../001-telex-letter-marks/contracts/cli.md) and
[003](../../003-backspace-cancel/contracts/cli.md).

```text
minuxkey-cli [--no-restore]
minuxkey-cli --help
```

| Argument | Behavior |
|---|---|
| (none) | Restore on (default engine config) |
| `--no-restore` | Restore off: output exactly as in feature 003 |
| `--help`, `-h` | Usage on stdout, exit `0`, stdin not read |
| anything else | Usage on stderr, exit `2`, stdin not read |

Input, output, Backspace mapping, errors and privacy are unchanged.

## Examples

```text
$ printf 'text class fix\nhass bosss boss\n' | minuxkey-cli
text class fix
has boss bos

$ printf 'text class fix\n' | minuxkey-cli --no-restore
tẽt clas fĩ
```

Existing CLI tests whose input contains non-words (003's `classs bosss`) are updated: with the
default config, `classs` now prints `classs`.
