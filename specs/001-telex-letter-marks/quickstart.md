# Quickstart: validate feature 001

## Prerequisites

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # once
cargo install cargo-deny                                         # once
```

`rust-toolchain.toml` selects the stable toolchain with rustfmt and clippy automatically.

## 1. Quality gates (constitution)

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check
```

Expected: all three succeed with no warnings.

## 2. Tests

```bash
cargo test --workspace
```

Expected:
- `telex_table`: ≥ 50 cases pass (SC-001), covering every row in [data-model.md](data-model.md#rule-telex-adjacent-only--clarification-q1--b) and every spec edge case
- `properties`: passes (SC-003), using proptest's default 256 cases. For the full SC-003 run:
  `PROPTEST_CASES=10000 cargo test -p minuxkey-core --test properties`
- `cli`: the piped example from [contracts/cli.md](contracts/cli.md) matches

## 3. Try the demo (SC-002)

```bash
cargo run -q -p minuxkey-cli
ddaau            # → đâu
CHAAN            # → CHÂN
dduowng          # → đương
aaa              # → aa    (003: the 3rd `a` cancels; was `âa` in 001)
book             # → bôk   (restore comes in feature 004)
^D               # exits 0
```

Piped:

```bash
printf 'ddaau\nddi hocj\n' | cargo run -q -p minuxkey-cli
```

## 4. Performance (SC-004)

```bash
cargo bench -p minuxkey-core
```

Expected: `process_key` takes well under 1 ms per key (typically under 1 µs).
