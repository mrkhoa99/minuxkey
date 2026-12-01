# Quickstart: validate feature 008

## 1. Gates (the same ones CI runs, see CONTRIBUTING.md)

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check
cargo test --workspace
PROPTEST_CASES=10000 cargo test -p minuxkey-core --test properties
```

Expected: every Telex table from 001–007 passes unchanged; `tests/vni_table.rs` passes,
including the 270 Vietnamese words in both VNI passes (SC-002) and ≥ 30 literal inputs (SC-003).

## 2. Demo

```bash
printf 'tieng61 vie65t nguoi72 d9uong7 ca8n Mo65t\nxua7 cua73 thuo73 huo7u quan8\n2024 mp3 h2o2 a11 ba0 covid19\naa ow dd as\n' \
  | cargo run -q -p minuxkey-cli -- --method vni
```

Expected:

```text
tiếng việt người đương căn Một
xưa cửa thuở hươu quăn
2024 mp3 h2o2 a1 ba0 covid19
aa ow dd as
```

Telex is still the default, and bad values are rejected:

```bash
printf 'tieesng 2024\n' | cargo run -q -p minuxkey-cli          # tiếng 2024
cargo run -q -p minuxkey-cli -- --method foo < /dev/null; echo $?  # usage on stderr, 2
```

## 3. On the Mac

No change expected: `scripts/macos/install.sh`, then type `tieesng` (Telex) in TextEdit.

## 4. CI

Push the branch and open a PR: `ci` must be green.
