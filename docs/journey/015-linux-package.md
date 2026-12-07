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
