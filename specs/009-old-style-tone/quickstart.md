# Quickstart: validate feature 009

## 1. Gates (as CI)

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check
cargo test --workspace
PROPTEST_CASES=10000 cargo test -p minuxkey-core --test properties
```

Expected: every 001–008 table passes unchanged; the old-style tables and the 270 words in old
style (with `OLD_STYLE_WORDS` as the only differences) pass.

## 2. Demo

```bash
printf 'hoaf hoef khoer thuyr thuys uys hoaj loaf\nhoanf toans huyts ngoaif xoays khuyur quas tieengs dduowcj\n' \
  | cargo run -q -p minuxkey-cli -- --tone-style old
```

Expected:

```text
hòa hòe khỏe thủy thúy úy họa lòa
hoàn toán huýt ngoài xoáy khuỷu quá tiếng được
```

Without the flag the first line is `hoà hoè khoẻ thuỷ thuý uý hoạ loà` (unchanged). With VNI:
`printf 'hoa2\n' | cargo run -q -p minuxkey-cli -- --method vni --tone-style old` → `hòa`.
`--tone-style foo` → usage on stderr, exit 2.

## 3. On the Mac

No change: still new style (`hoaf` → `hoà`).

## 4. CI

Push the branch and open a PR: `ci` must be green.
