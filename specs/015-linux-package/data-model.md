# Data Model: Linux Package and Release

No new data in the program. This file lists what the package and the release contain.

## The `.deb` package

| Field | Value |
|---|---|
| file name | `minuxkey_<version>_<arch>.deb`, `<arch>` = `amd64` (x86_64) or `arm64` |
| `Package` | `minuxkey` |
| `Version` | the workspace version from `Cargo.toml` (e.g. `0.3.0`) |
| `Architecture` | `amd64` or `arm64` |
| `Depends` | `dpkg-shlibdeps` output for the binary, then `ibus (>= 1.5.26)` (research R3) |
| `Section` / `Priority` | `utils` / `optional` |
| `Maintainer` | `Khoa Dinh Truong <…@users.noreply.github.com>` (research R4) |
| `Homepage` | `https://github.com/mrkhoa99/minuxkey` |
| `Description` | one line: "Vietnamese input method (Telex and VNI) for IBus", then a short paragraph |
| `Installed-Size` | computed from the staging folder |

### Files (research R4)

```text
/usr/libexec/ibus-engine-minuxkey             0755  the engine (release build, stripped)
/usr/share/ibus/component/minuxkey.xml        0644  IBus component (@EXEC@ = the line above)
/usr/share/doc/minuxkey/copyright             0644  machine-readable copyright, MIT and Apache-2.0
/usr/share/doc/minuxkey/changelog.gz          0644  one entry per version
```

No maintainer scripts (`postinst`, `prerm`, `postrm`): research R5.

### Lifecycle

| Action | Result |
|---|---|
| install | the four files appear; IBus lists MinuxKey at the next log-in or `ibus restart` |
| install a newer version | files replaced; running IBus keeps the old process until it restarts; settings untouched |
| install the same version | files replaced (repair) |
| remove / purge | the four files removed; each user's `~/.config/minuxkey/` stays |
| over a 014 developer install | component replaced; `/usr/local/lib/minuxkey/` left unused (research R7) |

## The release (one per version tag)

| File | From |
|---|---|
| `MinuxKey-<v>.dmg`, `.pkg`, `.zip` + `.sha256` each | `macos` job (010, 011) |
| `MinuxKey-<v>-setup.exe` + `.sha256` | `windows` job (013) |
| `minuxkey_<v>_amd64.deb` + `.sha256` | `linux` job, `ubuntu-22.04` |
| `minuxkey_<v>_arm64.deb` + `.sha256` | `linux` job, `ubuntu-22.04-arm` |

Every file except the checksums has a build attestation. Release notes: macOS, Windows, Linux
sections, in that order.
