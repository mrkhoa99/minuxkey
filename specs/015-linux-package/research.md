# Research: Linux Package and Release (`.deb`)

Sources: the 014 code and scripts (`scripts/linux/dev-install.sh`, `ibus-smoke-test.sh`,
`data/minuxkey.xml.in`), the release workflow (010/011/013), Debian Policy (binary package
layout, `control` fields, `copyright` file), the `dpkg-deb`, `dpkg-shlibdeps` and `lintian`
manuals, and three checks run in containers on 2026-12-07 (below). Items marked **verify** are
confirmed during implementation (CI) or on the device.

## R1. How the `.deb` is built: a script around `dpkg-deb`

- **Decision**: `scripts/linux/package.sh` builds the release binary, lays out a staging folder
  (the files exactly as they will sit under `/`), writes `DEBIAN/control`, and runs
  `dpkg-deb --build --root-owner-group`. The script only needs tools that every Debian/Ubuntu
  system and GitHub runner has (`dpkg-deb`, `dpkg-shlibdeps` from `dpkg-dev`, `gzip`).
- **Rationale**: the package is three files and a control file; a 100-line script shows every
  step (good for a learning project) and adds no build dependency. `--root-owner-group` makes
  every file owned by root without needing `fakeroot`.
- **Alternatives**: `cargo-deb` (a Cargo subcommand reading `[package.metadata.deb]`): less
  script, but another tool to install and trust, and its output is less visible. A full
  `debian/` source package (`dpkg-buildpackage`, `debhelper`): what the Debian archive needs,
  much heavier than a GitHub download needs; possible later with a PPA.

## R2. Which systems: build on Ubuntu 22.04

- **Decision**: build each package on Ubuntu 22.04 (GitHub's `ubuntu-22.04` and
  `ubuntu-22.04-arm` runners), the oldest supported system. Supported: Ubuntu 22.04, 24.04,
  26.04 and Debian 12+ (spec FR-003).
- **Check (2026-12-07)**: the engine binary needs only `libc.so.6` and `libgcc_s.so.1`
  (`readelf -d`), and built on Debian 12 its newest glibc symbol is `GLIBC_2.34` (`objdump -T`).
  Ubuntu 22.04 has glibc 2.35, so a binary built there runs on every later system. zbus is
  pure Rust: no `libdbus`.
- **Rationale**: a program built against an older glibc runs on newer ones, not the reverse.
- **Alternatives**: build in a Debian 12 container (glibc 2.36: would exclude Ubuntu 22.04);
  link statically with musl (no glibc dependency at all, but another Rust target and toolchain
  to install and test in CI, for no gain on the supported systems).

## R3. Dependencies: computed, plus IBus

- **Decision**: `Depends:` is the output of `dpkg-shlibdeps` for the binary (today
  `libc6 (>= 2.34), libgcc-s1 (>= 4.2)` or similar), plus `ibus (>= 1.5.26)`.
- **Rationale**: `dpkg-shlibdeps` reads which library versions the binary actually uses, so the
  declared minimums can't drift from the build. IBus 1.5.26 is Ubuntu 22.04's, the oldest that
  the container test has run against (014). An older system (Ubuntu 20.04: glibc 2.31) is then
  refused by `apt` with its usual "unmet dependencies" message (spec edge case).
- **Alternatives**: hard-coding `libc6 (>= 2.35)`: works but drifts; no IBus dependency: the
  package would install where it can't work.

## R4. Where the files go

| File | Installed at | Why |
|---|---|---|
| the engine program | `/usr/libexec/ibus-engine-minuxkey` | where Debian/Ubuntu put IBus engines (`ibus-engine-simple` is there); not on `PATH` |
| IBus component | `/usr/share/ibus/component/minuxkey.xml` | the only place IBus reads its list of input methods from (014) |
| license and copyright | `/usr/share/doc/minuxkey/copyright` | Debian Policy: every package carries it; both licenses' texts |
| changelog | `/usr/share/doc/minuxkey/changelog.gz` | Debian Policy; a short entry per version pointing to the GitHub release |

- The component is 014's `data/minuxkey.xml.in` with `@EXEC@ = /usr/libexec/ibus-engine-minuxkey`.
- Package name `minuxkey`, `Section: utils`, `Priority: optional`, `Homepage:` the GitHub page,
  `Maintainer:` the maintainer's GitHub no-reply address (no personal email in a public file).
- File names follow Debian's convention: `minuxkey_<version>_<arch>.deb` with `amd64` / `arm64`.

## R5. No install scripts: IBus notices new input methods by itself

- **Decision**: the package has no `postinst`/`postrm` scripts.
- **Check (2026-12-07)**: Ubuntu 24.04's `ibus` package declares no dpkg trigger on
  `/usr/share/ibus/component`. But ibus-daemon's registry cache (default `--cache=auto`)
  records the component folder's modification time and rescans when it changed, so the next
  ibus-daemon start (log-in, or `ibus restart`) lists MinuxKey; the 014 device test saw exactly
  that after a reboot. A root-run script couldn't restart each user's IBus anyway.
- **verify**: CI starts a fresh ibus-daemon *with* its default cache after installing the
  package and checks that it offers `minuxkey` (R8).
- **Alternatives**: `postinst` running `ibus write-cache --system`: no system cache is used by
  GNOME's daemon by default, and the step can't reach users' running daemons.

## R6. Updates, removal and settings

- `apt install ./minuxkey_<new>.deb` over an older one replaces the two files; IBus keeps
  running the old process until it restarts (log-in or `ibus restart`): nothing typed is lost
  (spec edge case). Settings live in each user's `~/.config/minuxkey/settings` and are never
  touched by the package.
- `apt remove minuxkey` (or `purge`) deletes exactly the package's files. Users' settings stay;
  a root-run package must not delete files in home folders. The release notes give
  `rm -r ~/.config/minuxkey`.
- GNOME keeps a removed input method in the user's list of input sources; the notes say to
  remove it in Settings → Keyboard first.

## R7. The 014 developer install

- The developer install puts the program in `/usr/local/lib/minuxkey/` and the component at the
  same path the package uses. `dpkg` replaces a file that no package owns without complaint, so
  installing the package over a developer install leaves one working MinuxKey (the component
  now points to the packaged program); the old program in `/usr/local/lib/minuxkey/` is unused.
- `dev-install.sh` changes: (a) **install** refuses while the `minuxkey` package is installed
  ("remove the package first"), since it would overwrite a file dpkg owns; (b) **uninstall**
  removes only `/usr/local/lib/minuxkey/` when the component belongs to the package (checked
  with `dpkg -S`), so it never breaks the packaged MinuxKey. The docs say to run
  `dev-install.sh --uninstall` before or after installing the package.

## R8. Testing the package in CI

- **Decision**: a new CI job `linux (package)` on `ubuntu-22.04` and `ubuntu-22.04-arm`:
  1. `scripts/linux/package.sh` builds the `.deb`;
  2. `lintian` checks it (errors fail the job; a few documented overrides);
  3. `sudo apt-get install ./minuxkey_*.deb`;
  4. the 014 end-to-end test runs against the **installed** files: a new `--installed` mode of
     `scripts/linux/ibus-smoke-test.sh` points ibus-daemon at `/usr/share/ibus/component` and
     uses its default cache (verifies R5);
  5. `sudo apt-get remove minuxkey`, then checks that none of the package's files remain
     (`dpkg -L` listed before removal).
  On x86_64 it then installs the same `.deb` in `ubuntu:24.04`, `ubuntu:26.04` and `debian:12`
  containers and runs the same test there (spec FR-010, SC-002).
- **Rationale**: the package is tested the way users get it, on every supported release,
  before any tag.
- **Alternatives**: testing only the build output (misses wrong paths or a missing
  dependency); running containers for both architectures (ARM64 runners run containers too,
  but one release per architecture on the runner is enough: the binary is the same).

## R9. Releasing: a `linux` job, all-or-nothing

- **Decision**: `release.yml` gets a `linux` job (matrix: `ubuntu-22.04` → `amd64`,
  `ubuntu-22.04-arm` → `arm64`) that checks the tag against the version, runs the tests, builds
  the `.deb` and uploads it as an artifact. No secrets, no environment. The `macos` job's
  `needs:` becomes `[windows, linux]`, so a Linux failure publishes nothing (FR-002), as 013 did
  for Windows. That job downloads both `.deb` files, adds them to the attestation's subjects,
  writes their `.sha256` files and attaches them to the same `gh release create`.
- **Release notes**: `docs/linux/release-notes.md` (Linux section, FR-009) is appended after the
  macOS and Windows sections.
- **Alternatives**: a separate Linux release job publishing on its own (breaks all-or-nothing);
  building Linux in the macOS job (cross-compiling for Linux from macOS: needs a Linux
  sysroot; native runners are simpler).

## R10. Version 0.3.0

- The workspace version becomes `0.3.0` in the release-preparation task; `check-version.sh`
  already rejects a tag that doesn't match. The package's version is read from the same
  `Cargo.toml` line.

## R11. Nothing new for privacy

- The package installs the same program as 014: no network, no logging of typed text. The
  package itself downloads nothing and runs no scripts (R5). Logging to the journal and the
  opt-in trace are unchanged (014).
