# Contract: `minuxkey-cli` (feature 001)

```text
minuxkey-cli            # no arguments in 001
```

| Aspect | Behavior |
|---|---|
| Input | UTF-8 text on stdin, read line by line, typed interactively or piped |
| Output | For each input line, one line on stdout: `transform_text(line)` |
| Interactive hint | None. Output stays exactly one line per input line, so it is script-friendly |
| End of input | Exit code `0` |
| Read/write error | Message on stderr, exit code `1`. A broken pipe (e.g. `| head`) exits `0` silently |
| Privacy | Never writes input anywhere except stdout |

## Examples

```text
$ printf 'ddaau\nCHAAN\nddi hocj\nnguowif\n' | minuxkey-cli
đâu
CHÂN
đi hocj
ngươif
```

(`f` is a tone key, so it stays a plain letter until feature 002.)
