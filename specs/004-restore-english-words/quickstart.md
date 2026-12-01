# Quickstart: validate feature 004

Prerequisites are the same as [001's quickstart](../001-telex-letter-marks/quickstart.md).

## 1. Quality gates

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check
```

## 2. Tests

```bash
cargo test --workspace
PROPTEST_CASES=10000 cargo test -p minuxkey-core --test properties
```

Expected:
- `RESTORE` has ≥ 40 cases and covers every row of
  [data-model.md → Walkthrough examples](data-model.md#walkthrough-examples) (SC-002).
- `ENGLISH_NATURAL` passes for all 15 SC-001 words.
- `VIETNAMESE_WORDS` (≥ 200) and every valid-syllable row of the 001–003 tables are unchanged with
  restore on (SC-003).
- The 001–003 tables pass unchanged with restore off (SC-004).
- Properties hold for 10,000 inputs with restore on and off, including "restore-on output is the
  restore-off output or the typed keys" (SC-005).

## 3. Try the demo

```bash
printf 'text next fix case class\ngood book keep address success\nabout before string express file\ntieengs dduowcj nguowif khuyur\nhass iss bosss cofffee\nboss mix\n' \
  | cargo run -q -p minuxkey-cli
```

Expected:

```text
text next fix case class
good book keep address success
about before string express file
tiếng được người khuỷu
has is boss coffee
bos mĩ
```

The last two lines show clarification Q1 (a cancel keeps what you see) and a known limit (`mix` is
valid Vietnamese spelling).

Restore off:

```bash
printf 'text class fix\n' | cargo run -q -p minuxkey-cli -- --no-restore
```

Expected: `tẽt clas fĩ`.

## 4. Performance (SC-006)

```bash
cargo bench -p minuxkey-core
```

Expected: still well under 1 ms per key (003 baseline: tens of ns per key).
