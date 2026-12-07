# Quickstart: validating the engine options on Windows and Linux

## Automated

```sh
cargo test --workspace
# The Windows and Linux code type-checks from any machine (research R6):
for t in x86_64-pc-windows-msvc aarch64-pc-windows-msvc i686-pc-windows-msvc x86_64-unknown-linux-gnu; do
  cargo clippy --workspace --all-targets --target "$t" -- -D warnings
done
```

CI: `test (Windows)`, `lint (Windows)`, `windows (32-bit, ARM64, installer)`, `linux (IBus)` and
the Linux package jobs stay green.

## By hand: Windows (ThinkPad, 012/013 install)

| # | Do | Expect |
|---|---|---|
| W1 | Right-click VI → the menu | the contract's list; Restore ✓, Marks: free ●, Split vowels: first ● |
| W2 | Uncheck Restore; Notepad: `text ` | `tẽt ` |
| W3 | Switch to an app opened before W2 (WordPad, a browser field): `text ` | `tẽt ` |
| W4 | Marks: strict; `dduongw ` / `dduowngf ` | `đuongw ` (restore off), `đường ` |
| W5 | Split vowels: last group; `minus ` | `minú ` |
| W6 | Sign out and in; open the menu; then `reg query HKCU\Software\MinuxKey` | choices kept; values `Restore`, `MarkPlacement`, `SplitTone` next to the old three |

## By hand: Linux (Ubuntu 26.04 VM, 015 package or dev install)

| # | Do | Expect |
|---|---|---|
| L1 | Top bar VI → the menu | the contract's list; Restore is a switch, on |
| L2 | Turn Restore off; Text Editor: `text ` | `tẽt ` |
| L3 | Marks: strict; `dduongw ` | `đuongw ` |
| L4 | Split vowels: tone key as a letter; `bansi ` | `bansi ` |
| L5 | Log out and in; open the menu | choices kept |
| L6 | `cat ~/.config/minuxkey/settings` | six lines: the old three plus `restore`, `placement`, `split_tone` |

Record the results in `docs/windows/manual-test.md` and `docs/linux/manual-test.md`.
