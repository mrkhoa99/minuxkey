# Quickstart: validate feature 003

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
- `CANCEL` + `LITERAL` + `BACKSPACE_CASES` tables have ≥ 40 cases together and cover every row of
  [data-model.md → Walkthrough examples](data-model.md#walkthrough-examples) (SC-001).
- The `ENGLISH` table passes for every SC-002 word.
- All 001/002 tests pass; the 11 superseded expectations listed in the spec are updated with
  comments (SC-003).
- Properties with Backspace in the alphabet hold for 10,000 inputs (SC-004).

## 3. Try the demo

```bash
printf 'vieetj\\b\nhoaf\\b\nbas\\ba\naaa ddd aww uoww ass\nclasss bosss offf boook\nadddress cofffee successs\n' \
  | cargo run -q -p minuxkey-cli
```

Expected:

```text
việ
hò
ba
aa dd aw uow as
class boss off book
address coffee success
```

Interactive: `cargo run -q -p minuxkey-cli`, then type `vieetj\b` and press Enter to see `việ`.

## 4. Performance (SC-005)

```bash
cargo bench -p minuxkey-core
```

Expected: still well under 1 ms per key (002 baseline ≈ 12 ns/key).
