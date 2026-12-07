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
