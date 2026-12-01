# Quickstart: validate feature 007

## 1. Gates (the same ones CI runs, see CONTRIBUTING.md)

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check
cargo test --workspace
PROPTEST_CASES=10000 cargo test -p minuxkey-core --test properties
```

Expected: `FREE_PLACEMENT` (≥ 40) and `MARKS_AT_END` (≥ 40) pass; all earlier tables pass, with
the changes listed in plan.md commented `// 007:`.

## 2. Demo

```bash
printf 'xuaw muaw cuawr dduongw boiw nguoiwf quanw\nthuowr huow huowu dduowcj\ndid dongd tiene tienes\nxuaww text class keep\n' \
  | cargo run -q -p minuxkey-cli
```

Expected:

```text
xưa mưa cửa đương bơi người quăn
thuở huơ hươu được
đi đong tiên tiến
xuaw text class keep
```

## 3. On the Mac

`scripts/macos/install.sh`, switch to MinuxKey, and type the demo lines in TextEdit: same output
(the input method shows whatever the engine produces).

## 4. CI

Push the branch and open a PR: `ci` must be green.
