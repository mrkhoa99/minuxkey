# 015 — Linux package and release (`.deb`)

Spec: [specs/015-linux-package](../../specs/015-linux-package/spec.md)

## Step 1: specify (2026-12-07)

- **`/speckit-specify 015 Linux package and release`**: three stories, as in 013 for Windows:
  install from a download and type (P1), update and uninstall (P2), publish Linux together with
  macOS and Windows from one version tag (P2), with CI installing the package and typing into it.
- **One question, about formats.** The roadmap had said "`.deb`, Flatpak". Flatpak (and Snap)
  can't work for an input method: IBus only finds input methods among the system's own installed
  files, which a sandboxed app can't provide. The choice was `.deb` only, `.deb` plus `.rpm`
  (Fedora), or `.deb` plus a tarball. The maintainer chose **`.deb` only**, for x86_64 and ARM64:
  Ubuntu, Debian, Mint and their derivatives. `.rpm` and an APT repository are possible later.
- First release with all three systems: v0.3.0.
- **`/speckit-plan`**: checked three facts in containers first. The engine needs only the C
  library and `libgcc`, and its newest glibc symbol is 2.34, so building on Ubuntu 22.04 gives
  one binary for 22.04, 24.04, 26.04 and Debian 12. Ubuntu's IBus package has no install
  trigger, but IBus rescans its input methods when their folder changed, so the package needs
  no install scripts; logging out and in is enough (as in 014). Decisions: a readable script
  around `dpkg-deb` rather than `cargo-deb` or a full Debian source package; the program in
  `/usr/libexec`; dependencies computed by `dpkg-shlibdeps`; CI installs the package, types into
  it through IBus and removes it on every supported release; the release's publishing job waits
  for the Linux job, so a release is still all-or-nothing.
- **`/speckit-tasks`**: 13 tasks (budget 15). No new Rust tests: the engine is unchanged; the package itself is tested end to end in CI (lintian, install, type through IBus, remove) on every supported release.

## Step 2: implement (2026-12-07)

Built and checked locally in Ubuntu 22.04, 24.04, 26.04 and Debian 12 containers (OrbStack on
the Mac, ARM64), the same checks CI runs on x86_64 and ARM64.

- **T001 data files**: `copyright`, `changelog`, `lintian-overrides` in
  `crates/minuxkey-linux/data/`. The copyright file first held both license texts in full;
  lintian rejected that with two **errors**: Debian systems already ship the Apache 2.0 text in
  `/usr/share/common-licenses/Apache-2.0`, so a package must point there instead of copying it
  (MIT isn't in that folder, so its text stays). The overrides file ended up empty: lintian
  reports no error or warning.
- **T002 `scripts/linux/package.sh`**: about 120 lines, every step commented. Things found on
  the way:
  - `dpkg-shlibdeps` warned "binaries to analyze should already be installed in their package's
    directory" until three things were true: the staging root is `debian/minuxkey` (where
    Debian's tools expect it), its `DEBIAN/` folder already exists (that's how it finds the
    root), and the program is given as a plain argument: `-e` followed by a space made it
    analyze an empty path. The result: `libc6 (>= 2.34), libgcc-s1 (>= 4.2)`, as research R2
    predicted, plus `ibus (>= 1.5.26)`.
  - lintian's informational notes led to an `md5sums` control file (so `dpkg --verify minuxkey`
    can tell whether an installed file changed) and to removing the compiler's `.comment` and
    `.note` sections from the program, as Debian's own packages do.
  - `-Zxz`: Ubuntu's `dpkg-deb` compresses with zstd by default, which older `dpkg` versions
    can't unpack; xz works everywhere.
  - The changelog's newest version must equal `Cargo.toml`'s, or the script stops: each package
    then carries its own changelog entry.
- **T003 `ibus-smoke-test.sh --installed`**: the daemon reads `/usr/share/ibus/component` with
  its **default cache**, and the test passed on 22.04, 24.04 and Debian 12: R5 confirmed, IBus
  finds a newly installed input method at its next start without any install script.
  **Ubuntu 26.04 failed, in 014's mode too.** IBus 1.5.34 refuses an input context's own
  `SetEngine` ("Cannot set engines when use-global-engine is enabled"), which 014's test client
  used; 014's CI only ran 24.04, so nobody had seen it. The client now picks the engine with
  `SetGlobalEngine`, as the desktop's panel does; all 16 checks pass on all four systems.
- **T004/T007 CI `linux (package, amd64/arm64)`**: build, lintian, install, type, reinstall,
  type, remove, check no file is left and a user's settings file is byte-for-byte unchanged; on
  x86_64 also the three containers. Added to the `ci` gate.
- **T006 `dev-install.sh`**: refuses to install over the package (before building), and its
  `--uninstall` removes only its own program when the component belongs to the package. Tested
  in a container as a normal user with a stub `cargo`, which proves the refusal comes before any
  build.
- **T009 release**: a `linux` job per architecture (tests, package, install and type, upload);
  `macos` now `needs: [windows, linux]` and attests and publishes the two `.deb` files and their
  `.sha256` with everything else.
- **T013**: version 0.3.0 in `Cargo.toml` and a `minuxkey (0.3.0)` changelog entry.
- PR #21 merged; CI's `linux (package, …)` passed on x86_64 and ARM64 the first time.

## Step 3: device test (2026-12-07)

On the Ubuntu 26.04 VM (ARM64), with a package built there by `scripts/linux/package.sh`:
Q1–Q9 passed. Q10 (the wrong architecture) waits for the release's `amd64` file. What the
maintainer saw, and what changed because of it:

- **App Center** opened the `.deb` with "Potentially unsafe … Unknown publisher" (true of any
  downloaded package), "License unknown" and the package name in lowercase. App Center reads an
  **AppStream metainfo** file for those, not Debian's copyright file. The warning went into the
  release notes; the metainfo file is a possible follow-up.
- **IBus needed a restart** (the maintainer rebooted) before MinuxKey appeared, as designed;
  the notes now also offer `ibus restart`.
- `apt install ./…deb` from the home folder prints a harmless `Notice: Download is performed
  unsandboxed as root`; noted in the release notes.
- **The update test (Q5)** needed a pretend 0.3.1: changing `Cargo.toml`'s version also changes
  `Cargo.lock`, and `package.sh` builds with `--locked` (on purpose), so
  `cargo update --workspace --offline` first. VNI and old style survived the update.
- **After `apt remove`**, GNOME still listed a lowercase "minuxkey" input source until it was
  removed in Settings: GNOME keeps its own list. The release notes already said "remove it
  there first"; the Linux README's troubleshooting now says how to clean it up afterwards.
  Nothing else was left (Q8), and the settings file stayed.

## Concepts: Debian packages, for newcomers

- **A `.deb` is just an archive.** Inside: the files exactly as they'll sit under `/`
  (`usr/libexec/…`, `usr/share/…`) plus a `DEBIAN/` folder with `control` (name, version,
  architecture, dependencies, description) and optionally `md5sums` and scripts.
  `dpkg-deb --build <folder> <file>.deb` packs one; `dpkg-deb --contents` / `--info` show what's
  inside. `apt install ./file.deb` installs it *and* fetches its dependencies; `dpkg -i` alone
  wouldn't.
- **dpkg owns files.** Once installed, `dpkg -S <path>` names the package a file belongs to and
  `dpkg -L minuxkey` lists the package's files. `apt remove` deletes exactly those, which is why
  removal is clean, and why a package never deletes files in users' home folders (settings stay).
- **Dependencies.** `Depends: libc6 (>= 2.34)` means "this needs the C library, version 2.34 or
  newer". `dpkg-shlibdeps` works those minimums out by reading which library functions the
  program actually calls. A program built against an older C library runs on newer systems, not
  the other way round, so we build on the oldest supported one (Ubuntu 22.04).
- **No install scripts.** Packages may run `postinst`/`postrm` scripts as root when installed or
  removed. Ours has none: there's nothing to do (IBus notices the new component by itself), and a
  package without scripts can't do anything surprising to the system.
- **Native package version.** `0.3.0` without a `-1` suffix means "this upstream project
  packages itself", so the changelog is `changelog.gz` (not `changelog.Debian.gz`).
- **lintian** checks a `.deb` against Debian Policy: errors are real problems (we had two, both
  in the copyright file), warnings usually are, "I:" notes are advice. Tags a package breaks on
  purpose go in an overrides file, each with a reason.
- **`--root-owner-group`**: files in the archive belong to root, as they must once installed,
  without running the build as root or with `fakeroot`.
