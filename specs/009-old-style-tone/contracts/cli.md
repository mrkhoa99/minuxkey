# Contract: `minuxkey-cli` — changes in feature 009

Builds on [008](../../008-vni-input-method/contracts/cli.md).

```text
minuxkey-cli [--method telex|vni] [--tone-style new|old] [--no-restore]
```

| Argument | Behavior |
|---|---|
| (none) | new style (unchanged) |
| `--tone-style new`, `--tone-style=new` | new style |
| `--tone-style old`, `--tone-style=old` | old style |
| `--tone-style` with no value or another value | usage on stderr, exit `2` |
| `--help` | usage lists `--tone-style new|old` |

## Examples

```text
$ printf 'hoaf khoer thuyr hoanf\n' | minuxkey-cli --tone-style old
hòa khỏe thủy hoàn

$ printf 'hoa2\n' | minuxkey-cli --method vni --tone-style old
hòa
```
