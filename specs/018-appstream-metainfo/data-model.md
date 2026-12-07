# Data Model: AppStream Description for the Linux Package

Static files only; no runtime data, no settings.

## Software description (AppStream metainfo)

Installed as `/usr/share/metainfo/io.github.mrkhoa99.minuxkey.metainfo.xml` (research R2).
Template: `crates/minuxkey-linux/data/minuxkey.metainfo.xml.in`.

| Field (tag) | Value | Source / rule |
|---|---|---|
| kind (`component type`) | `inputmethod` | fixed |
| `id` | `io.github.mrkhoa99.minuxkey` | fixed, permanent (R2) |
| `metadata_license` | `MIT` | fixed; must be an AppStream permissive license (R3) |
| `project_license` | `MIT OR Apache-2.0` | fixed; SPDX expression, same as `Cargo.toml` |
| `name` | `MinuxKey` | fixed |
| `summary` | `Vietnamese input method: Telex and VNI` | fixed; one line, no final period |
| `description` | 3 paragraphs: what and where (IBus, GNOME, Ctrl+Shift); privacy; after installing (log out and in, Settings → Keyboard → Add Input Source → Vietnamese) | spec FR-002, FR-009 |
| `developer` | ID `io.github.mrkhoa99`, name `Khoa Dinh Truong` | same name as the IBus component and changelog |
| `icon` (stock) | `io.github.mrkhoa99.minuxkey` | must match the icon file's name |
| `url` homepage | `https://github.com/mrkhoa99/minuxkey` | same as `control` `Homepage` |
| `url` bugtracker | `https://github.com/mrkhoa99/minuxkey/issues` | |
| `keywords` | Vietnamese, Telex, VNI, IBus, tiếng Việt | search terms (spec US1 #2) |
| `release` | `version="@VERSION@" date="@DATE@"` | filled by `package.sh` (R4): version = `Cargo.toml` = newest changelog entry; date = that entry's date, `YYYY-MM-DD` |

**Validation rules**: `appstreamcli validate --strict --no-net` passes (AppStream ≥ 1.0); the
check script additionally requires `project_license`, the release version equal to the package
version, and the icon name equal to the installed icon (R6).

## Icon

| Field | Value |
|---|---|
| Installed path | `/usr/share/icons/hicolor/scalable/apps/io.github.mrkhoa99.minuxkey.svg` |
| Source | `docs/images/minuxkey-leaf.svg` (unchanged, copied by `package.sh`) |

## Package (changed from 015)

Two files added to the `.deb` (both architectures); nothing else changes: same dependencies,
no install scripts, `md5sums` and `Installed-Size` computed as before.
