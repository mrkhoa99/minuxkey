# Contract: building and checking the `.deb`

## `scripts/linux/package.sh`

```text
scripts/linux/package.sh            build target/minuxkey_<version>_<arch>.deb for this machine
```

- Runs on Debian/Ubuntu (x86_64 or ARM64). Needs `cargo`, `dpkg-deb`, `dpkg-shlibdeps`
  (`dpkg-dev`), `gzip`. Fails with a clear message, naming the missing tool, otherwise.
- `<version>`: the first `version = "…"` line of `Cargo.toml` (as `check-version.sh` reads it).
  `<arch>`: `dpkg --print-architecture`.
- Steps: `cargo build --release --locked -p minuxkey-linux`; strip the binary; stage the four
  files of data-model.md under a temporary root with their modes; write `DEBIAN/control`
  (fields in data-model.md; `Depends` from `dpkg-shlibdeps`, research R3); `dpkg-deb --build
  --root-owner-group <root> target/minuxkey_<version>_<arch>.deb`; print the file name.
- Writes nothing outside `target/` and a temporary folder it removes. No network beyond
  Cargo's usual crate download. Exit 0 on success, non-zero with one error line otherwise.
- shellcheck-clean, like the other scripts.

## Files in the repository

| File | Purpose |
|---|---|
| `crates/minuxkey-linux/data/minuxkey.xml.in` | (014, unchanged) component template |
| `crates/minuxkey-linux/data/copyright` | Debian machine-readable copyright: `Files: *`, `Copyright: Khoa Dinh Truong`, `License: MIT or Apache-2.0`, with both license texts |
| `crates/minuxkey-linux/data/changelog` | Debian changelog format, one short entry per version ("See the GitHub release vX.Y.Z") |
| `crates/minuxkey-linux/data/lintian-overrides` | the few lintian tags accepted on purpose, each with a comment why |

The release task adds a changelog entry for each new version (the version check fails the
package build if the newest entry doesn't match `Cargo.toml`).

## Checks a package must pass (CI, research R8)

1. `dpkg-deb --info` / `--contents` list the four files with the modes of data-model.md and the
   control fields; `Version` equals `Cargo.toml`'s.
2. `lintian` reports no error.
3. Installed with `apt-get install ./…deb` on Ubuntu 22.04 (runner), 24.04, 26.04 and Debian 12
   (containers, x86_64), and on Ubuntu 22.04 ARM64 (runner).
4. `scripts/linux/ibus-smoke-test.sh --installed` passes (below).
5. After `apt-get remove minuxkey`, none of the files from step 1 exists.

## `scripts/linux/ibus-smoke-test.sh --installed`

```text
scripts/linux/ibus-smoke-test.sh path/to/ibus-engine-minuxkey     014: private component, --cache=none
scripts/linux/ibus-smoke-test.sh --installed                      015: the installed package
```

`--installed` uses `IBUS_COMPONENT_PATH=/usr/share/ibus/component` (the installed component,
which names `/usr/libexec/ibus-engine-minuxkey`) and starts ibus-daemon with its default cache,
in the same private D-Bus session and temporary home. Every 014 check runs unchanged.

## `scripts/linux/dev-install.sh` (014, changed: research R7)

- Install: if `dpkg-query -W -f='${Status}' minuxkey` says installed, stop with "MinuxKey's
  package is installed; remove it first (sudo apt remove minuxkey)" and change nothing.
- `--uninstall`: if `dpkg -S /usr/share/ibus/component/minuxkey.xml` names the package, remove
  only `/usr/local/lib/minuxkey/` and say that the packaged MinuxKey stays.
