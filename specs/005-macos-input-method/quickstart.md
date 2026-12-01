# Quickstart: validate feature 005

Prerequisites: macOS 13+, Rust (stable), Xcode Command Line Tools (`xcode-select --install`, for
`codesign`).

## 1. Quality gates (any OS)

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check
cargo test --workspace          # includes minuxkey-macos session tests
```

## 2. Install (macOS)

```bash
scripts/macos/install.sh
```

First install only: System Settings → Keyboard → Text Input → Input Sources → Edit… → **+** →
Vietnamese → **MinuxKey** → Add. Then pick MinuxKey in the menu-bar input menu.
(If it isn't listed yet, log out and in once.)

## 3. Smoke test (SC-001 subset)

In TextEdit, with MinuxKey selected:

| Type | Expect |
|---|---|
| `Tieengs Vieetj laf mootj ngoon nguwx.` | `Tiếng Việt là một ngôn ngữ.` |
| `text class fix ` | `text class fix ` |
| `tieeng` ⌫ space | `tiên ` |
| ⌃⇧ (release), `vieetj `, ⌃⇧, `vieetj ` | `vieetj việt `; MinuxKey's VI/EN icon changes each time |

The full 25-line checklist, for TextEdit, Safari and Terminal: `docs/macos/manual-test.md`.

## 4. Uninstall

```bash
scripts/macos/uninstall.sh
```

Then remove MinuxKey from Input Sources if it is still listed.
