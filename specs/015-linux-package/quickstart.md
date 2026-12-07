# Quickstart: validating the Linux package

## Automated (every pull request)

CI job `linux (package)` (research R8; contracts/package.md "Checks"): builds the `.deb` on
Ubuntu 22.04 x86_64 and ARM64, runs lintian, installs it, types into it through a real
ibus-daemon (`ibus-smoke-test.sh --installed`), removes it and checks nothing is left; on
x86_64 also in Ubuntu 24.04, 26.04 and Debian 12 containers.

Locally on a Mac (OrbStack/Docker), the same in a container:

```sh
docker run --rm -v "$PWD":/src -w /src ubuntu:22.04 bash -c '
  apt-get update && apt-get install -y curl build-essential dpkg-dev ibus python3-gi gir1.2-ibus-1.0 dbus
  curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal && . ~/.cargo/env
  scripts/linux/package.sh && apt-get install -y ./target/minuxkey_*.deb
  scripts/linux/ibus-smoke-test.sh --installed'
```

## By hand (device test)

On the Ubuntu 26.04 VM from 014 (ARM64) and, where available, an x86_64 machine:

| # | Do | Expect |
|---|---|---|
| Q1 | `scripts/linux/dev-install.sh --uninstall`, then download `minuxkey_<v>_arm64.deb` from a test release or CI artifact | no MinuxKey left from 014 |
| Q2 | open the `.deb` in the software installer (or `sudo apt install ./…deb`) | installs; asks only for the password |
| Q3 | log out and in; Settings → Keyboard → Add Input Source → Vietnamese | MinuxKey listed; add it |
| Q4 | type `Tieengs Vieetj␣` in Text Editor; Ctrl+Shift; the menu; About | as in 014; About shows the new version |
| Q5 | choose VNI and old style; install the next version's `.deb`; log out and in | settings kept; About shows the new version |
| Q6 | install the same `.deb` again | succeeds; one MinuxKey |
| Q7 | remove MinuxKey from input sources; `sudo apt remove minuxkey` | gone from Add Input Source after log-in; `~/.config/minuxkey` still there |
| Q8 | `dpkg -L minuxkey` before Q7, then `ls` each path after | none exists |
| Q9 | `scripts/linux/dev-install.sh` while the package is installed | refuses, changes nothing |
| Q10 | try the `amd64` package on the ARM64 VM | apt refuses (wrong architecture) |

## Release (US3)

After merging, tag the release (v0.3.0): the release page shows the macOS files, the Windows
installer and both `.deb` files, each with a `.sha256`; `sha256sum -c` and
`gh attestation verify` succeed for each `.deb`; the notes have a Linux section.
