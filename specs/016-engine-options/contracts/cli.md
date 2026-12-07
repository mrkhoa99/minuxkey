# Contract: CLI flags

```text
Usage: minuxkey-cli [--method telex|vni] [--tone-style new|old] [--no-restore]
                    [--placement free|strict] [--split-tone first|last|plain]

  --placement free|strict      Letter marks: free (default, dduongw → đương) or strict
                               (only the letter right before the key)
  --split-tone first|last|plain
                               Tone when vowels are split by consonants, with --no-restore:
                               first group (default, minus → mínu), last (minú) or plain (minus)
```

- `--placement=strict` and `--split-tone=last` forms are accepted, as for the existing options.
- Unknown values: `error: …`, the usage, exit status 2 (as `--method foo` today).
- Demo lines:
  - `echo dduongw | minuxkey-cli --placement strict` → `dduongw`
  - `echo minus | minuxkey-cli --no-restore --split-tone last` → `minú`
  - `echo text | minuxkey-cli --no-restore` → `tẽt` (unchanged)
