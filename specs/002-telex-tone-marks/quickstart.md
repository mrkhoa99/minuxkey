# Quickstart: validate feature 002

Prerequisites are the same as [001's quickstart](../001-telex-letter-marks/quickstart.md)
(Rust toolchain, cargo-deny).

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
- All 001 tests pass unchanged (SC-003).
- The tone render test covers all 120 toned vowels (SC-001).
- The four tone tables (`TONE_KEYS`, `PLACEMENT`, `CHANGE_REMOVE`, `TONE_CASE`) have ≥ 60
  entries together, covering every row in
  [data-model.md → Rule walkthrough](data-model.md#rule-walkthrough-examples) and every spec edge case (SC-002).
- The property "≤ 1 tone mark per word" holds for 10,000 inputs (SC-004).

## 3. Try the demo

```bash
printf 'tieengs vieetj\ndduowcj nguowif\nhoaf muaf toanf\nquas giaf gif\nbaf bafs basz ass\nVIEETJ Hoaf\ncase bansa\n' \
  | cargo run -q -p minuxkey-cli
```

Expected (`ass` gives `as` since feature 003, which cancels a repeated tone key; it was `ás` in 002):

```text
tiếng việt
được người
hoà mùa toàn
quá già gì
bà bá ba as
VIỆT Hoà
cáe bána
```

## 4. Performance (SC-005)

```bash
cargo bench -p minuxkey-core
```

Expected: still well under 1 ms per key (001 baseline ≈ 9 ns/key).
