# Quickstart: validate 014 Linux input method

## 1. Automated (any OS, and CI)

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # pure modules: keymap, props, settings_store, bus_address
cargo deny check
```

On Linux, `cargo test -p minuxkey-linux` also runs the `wire` tests (IBus object signatures,
contracts/ibus-dbus.md). CI runs them on x86_64 and aarch64.

## 2. Device: Ubuntu 24.04 LTS (GNOME), VM or real machine

Prerequisites: Rust via rustup, `git`, `build-essential` (a linker). IBus is preinstalled.

```sh
git clone https://github.com/mrkhoa99/minuxkey && cd minuxkey
git switch 014-linux-input-method
scripts/linux/dev-install.sh
```

Then **Settings → Keyboard → Add Input Source → Vietnamese → MinuxKey**, and pick it with
Super+Space (or the top-bar indicator). The indicator shows **VI**.

| # | Do | Expect |
|---|---|---|
| Q1 | gedit (or GNOME Text Editor): type `tieesng vieetj ` | `tiếng việt `, word underlined while typing (US1) |
| Q2 | type `class ` | `class ` (restore, 004) |
| Q3 | type `vieetj`, Backspace ×2, `t ` | per 003 rules, no stray letters |
| Q4 | type `vieet`, then Ctrl+S | `viêt` committed, Save dialog opens |
| Q5 | Ctrl+Shift tap, type `tieesng`, Ctrl+Shift tap | indicator EN, text `tieesng`; back to VI (US2) |
| Q6 | indicator menu → VNI; type `tie6ng1 ` | `tiếng ` (US3) |
| Q7 | menu → Old style; Telex `hoaf ` / VNI `hoa2 ` | `hòa ` |
| Q8 | log out and in | VI/EN, method and tone style unchanged |
| Q9 | Firefox: a search box and a password field | Vietnamese in the box; password gets raw keys, no underline |
| Q10 | GNOME Terminal | same text as Q1, nothing lost or doubled |
| Q11 | repeat Q1, Q5, Q9 in an X11 session ("Ubuntu on Xorg") | same results |
| Q12 | `scripts/linux/dev-install.sh --uninstall --purge` | MinuxKey no longer in Add Input Source; `~/.config/minuxkey` gone |

The full checklist (with Qt app, Electron app, Snap Firefox notes) is
`docs/linux/manual-test.md`.
