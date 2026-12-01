# Contract: `MinuxKey.app` bundle and install scripts

## Bundle layout

```text
MinuxKey.app/
└── Contents/
    ├── Info.plist          # crates/minuxkey-macos/bundle/Info.plist (keys: research.md R3)
    ├── MacOS/
    │   └── minuxkey-macos  # release binary
    └── Resources/
        ├── leaf.tiff       # input-source icon: a bamboo leaf (from scripts/macos/make-icons.py)
        ├── vi.tiff         # status icon: Vietnamese on
        ├── en.tiff         # status icon: Vietnamese off
        └── en.lproj/InfoPlist.strings   # mode names
```

Installed at `~/Library/Input Methods/MinuxKey.app` (per user, no `sudo`).

## Scripts (`scripts/macos/`)

| Command | Does | Exit |
|---|---|---|
| `install.sh` | build release, assemble bundle in `target/MinuxKey.app`, ad hoc sign, stop running copy, update the installed copy **in place** (`rsync --delete`: deleting and recopying made macOS drop MinuxKey from its saved input sources), print next step | 0 on success; non-zero with a message if not on macOS or the build fails |
| `uninstall.sh` | stop running copy, remove the installed bundle | 0 (also if not installed) |

Both are idempotent and never touch anything outside `target/` and
`~/Library/Input Methods/MinuxKey.app`.

## User-visible names

| Where | Text |
|---|---|
| System Settings → Input Sources → + → Vietnamese | "MinuxKey" with a **bamboo leaf** icon (one input mode) |
| Menu bar | MinuxKey's own icon: **VI** (on) / **EN** (off) |
| Its menu | "Turn Vietnamese Off  (⌃⇧)" / "Turn Vietnamese On  (⌃⇧)"; "MinuxKey 0.1.0" (disabled, the version) |

Changes during implementation: icons are TIFF (Apple's samples use TIFF; rendered from vector PDFs
by `make-icons.py`); the mode is named "MinuxKey" (it was "Vietnamese (Telex)", then "MinuxKey Telex"; renamed by
the maintainer once only one mode was left); "About" is a disabled version item instead of a window. The planned second input mode
("English") was dropped: macOS won't let an app enable it, so the indicator is MinuxKey's own
status icon (`LSUIElement` instead of `LSBackgroundOnly`, so it may show one).
