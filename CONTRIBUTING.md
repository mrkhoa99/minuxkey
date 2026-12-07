# Contributing to MinuxKey

Thanks for helping. MinuxKey is built in the open with [GitHub Spec Kit](https://github.com/github/spec-kit),
and the rules every change follows are in the [constitution](.specify/memory/constitution.md).

## How a change is made

1. Every feature goes through the Spec Kit flow: `/speckit-specify` → (`/speckit-clarify`) →
   `/speckit-plan` → `/speckit-tasks` → (`/speckit-analyze`) → `/speckit-implement`. Artifacts
   live in `specs/NNN-feature-name/`; the order of work is in [ROADMAP.md](ROADMAP.md).
2. Work on a branch named after the feature (`NNN-feature-name`) and open a pull request to `main`.
3. Commits follow [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`,
   `docs:`, `test:`, `refactor:`, `ci:`, `chore:`).
4. Add what you learned to the feature's entry in [docs/journey/](docs/journey/).

## The checks (what CI runs)

CI runs exactly these commands, so running them locally reproduces any CI failure.
Prerequisites: Rust via `rustup` (the toolchain is pinned in `rust-toolchain.toml`) and
`cargo install cargo-deny`.

| Check | Command | Runs in CI on |
|---|---|---|
| `format` | `cargo fmt --all --check` | Linux |
| `dependencies` | `cargo deny check` | Linux |
| `lint (…)` | `cargo clippy --workspace --all-targets -- -D warnings` | macOS, Linux, Windows |
| `test (…)` | `cargo test --workspace` | macOS, Linux, Windows |
| `test (…)`, second step | `PROPTEST_CASES=10000 cargo test -p minuxkey-core --test properties` | macOS, Linux, Windows |
| `windows (32-bit, ARM64, installer)` | Parses every `scripts/windows/*.ps1`; `rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc`, `cargo clippy -p minuxkey-windows --all-targets --target <t> -- -D warnings` for both, `cargo build -p minuxkey-windows --release --locked` for all three targets; `regsvr32` the 64- and 32-bit DLLs, `cargo run -p minuxkey-windows --release --example check-profile` (registered), unregister, check again (not registered); then `scripts\windows\package.ps1` (the installer) and `scripts\windows\ci-installer-test.ps1` (silent install, checks, repair, uninstall, checks) | Windows (`windows-2025`) |
| `windows (ARM64 installer)` | `scripts\windows\ci-installer-test.ps1` with the installer and `load-tip` tools built above: MinuxKey must load in Arm64, x64 and x86 processes | Windows 11 on Arm64 |
| `linux (package, amd64/arm64)` | On Ubuntu 22.04 (x86_64 and ARM64): `scripts/linux/package.sh`, `lintian --fail-on error` on the `.deb`, `sudo apt-get install` it, `scripts/linux/ibus-smoke-test.sh --installed`, reinstall and test again, `sudo apt-get remove minuxkey`, check none of its files is left and a user's settings file is untouched; on x86_64 also install and test it in `ubuntu:24.04`, `ubuntu:26.04` and `debian:12` containers | Linux |
| `msrv (Rust 1.85)` | `rustup toolchain install 1.85 --profile minimal` then `cargo +1.85 test --workspace --locked` | Linux |
| `ci` | passes only when all of the above passed, **except** `lint (macOS)` and `test (macOS)` | — |

The workflow is [.github/workflows/ci.yml](.github/workflows/ci.yml). A pull request shows one
check per gate and system, e.g. `test (Windows)`: the name tells you what failed and where.
Click it for the log.

The macOS checks (`lint (macOS)`, `test (macOS)`) still run on every pull request but don't
block merging: GitHub's hosted macOS runners are often unavailable. Run the commands above on a
Mac before pushing changes to the macOS frontend.

**The Windows and Linux code from any machine**: `rustup target add x86_64-pc-windows-msvc
i686-pc-windows-msvc aarch64-pc-windows-msvc x86_64-unknown-linux-gnu`, then

```sh
for t in x86_64-pc-windows-msvc aarch64-pc-windows-msvc i686-pc-windows-msvc x86_64-unknown-linux-gnu; do
  cargo clippy --workspace --all-targets --target "$t" -- -D warnings
done
```

This type-checks the platform code without a Windows or Linux linker. Run it for **every change
to shared code** (`minuxkey-core`, `minuxkey-frontend`), not only to the Windows or Linux crates:
code under `#[cfg(windows)]` or `#[cfg(target_os = "linux")]` is invisible to a Mac build, and
016's new settings fields broke the Windows build that way (fixed before merging). Building and
running needs the OS itself: see the next section.

## Windows: develop and build the installer

On Windows, with Rust (`rustup`) and Visual Studio 2022 or its Build Tools (**Desktop development
with C++**; for the installer also the **MSVC Arm64** and **MSVC Arm64EC** build tools):

- **Developer install** (build from source and install, administrator PowerShell, repository
  root): `scripts\windows\dev-install.ps1` (add `-MakeDefault` for the installer's
  default-keyboard settings); remove it with `scripts\windows\dev-uninstall.ps1`. Both use
  `scripts\windows\user-setup.ps1` for the per-user steps, like the installer. If PowerShell
  refuses to run scripts, first run `Set-ExecutionPolicy -Scope Process Bypass -Force` (this
  window only).
- **The installer** (also needs [Inno Setup 6](https://jrsoftware.org/isinfo.php)):
  `scripts\windows\package.ps1` builds `target\MinuxKey-<version>-setup.exe` (DLLs for x64, x86 and
  Arm64, the Arm64X forwarder, then `ISCC packaging\windows\minuxkey.iss`). The developer
  install and the installer use the same folder and registration, so either replaces the other.
- **Test** with [docs/windows/manual-test.md](docs/windows/manual-test.md) (the installer rows are
  quickstart Q3 of specs/013-windows-installer).
- **Diagnose keyboard switching**: `scripts\windows\watch-keyboard.ps1` logs which keyboard the
  front window uses (never what is typed).

Not run in CI: the benchmark (`cargo bench -p minuxkey-core`; shared machines are too noisy to
gate on) and the input methods' manual checklists ([docs/macos/manual-test.md](docs/macos/manual-test.md),
[docs/windows/manual-test.md](docs/windows/manual-test.md)).

## For the maintainer: make `ci` required

Once, after the CI workflow is on `main`: GitHub → **Settings** → **Rules** (or **Branches**) →
add a rule for `main` → **Require status checks to pass** → select **`ci`**. Require only `ci`:
it already depends on every other check, and individual check names may change.

## For the maintainer: cut a release (macOS, Windows and Linux)

Releases are built, signed, notarized and published by `.github/workflows/release.yml` when a
version tag is pushed (specs: [010-macos-release](specs/010-macos-release/spec.md),
[013-windows-installer](specs/013-windows-installer/spec.md),
[015-linux-package](specs/015-linux-package/spec.md)). Its `windows` job builds the Windows
installer and its `linux` job the two `.deb` packages (amd64 and arm64, each on Ubuntu 22.04,
installed and typed into before it's kept), with no secrets; the `macos` job runs only if both
succeeded, and publishes all three platforms' files together.

**Once**: GitHub → **Settings** → **Environments** → **New environment** `release` →
deployment branches and tags: **Selected** → add the tag rule `v*`. Add these secrets to it:

| Secret | What to put there |
|---|---|
| `MACOS_APP_CERT_P12` | `base64 -i app.p12`: your "Developer ID Application" certificate and private key, exported from Keychain Access as .p12 |
| `MACOS_INSTALLER_CERT_P12` | `base64 -i installer.p12`: the "Developer ID Installer" certificate and key |
| `MACOS_CERT_PASSWORD` | the password you gave both .p12 exports |
| `APPLE_API_KEY_P8` | `base64 -i AuthKey_XXXX.p8`: an App Store Connect API key (Users and Access → Integrations → Team Keys, role Developer) |
| `APPLE_API_KEY_ID` | that key's ID |
| `APPLE_API_ISSUER_ID` | the issuer ID shown above the keys list |

Never commit these files (`.gitignore` excludes `*.p12`, `*.p8`, `*.cer`).

**Once, to protect releases** (research R17; nothing in the repository can do these for you):
- `release` environment → **Required reviewers** → add yourself (and tick **Prevent
  self-review** only if someone else can approve). Every tag then waits for your approval in
  the Actions tab before the signing secrets are used, so a pushed tag alone can't publish.
- **Settings → Rules → Rulesets → New tag ruleset**: target `v*`, restrict creations, updates
  and deletions, and bypass for repository admins only. Only you can then create, move or
  delete release tags.
- Two-factor authentication on your GitHub account and your Apple Account (Apple requires it
  for developer accounts). Keep the .p12 and .p8 files offline, or delete them once they're in
  the secrets; you can download new ones from Apple if needed.
- If a signing key ever leaks: revoke the certificate at developer.apple.com (Certificates)
  and the API key in App Store Connect, then replace the secrets.

**Once, for Homebrew** (spec: [specs/011-homebrew-cask](specs/011-homebrew-cask/spec.md)):
1. Create a **public** repository `mrkhoa99/homebrew-tap` (the `homebrew-` prefix lets users
   write `mrkhoa99/tap`) with a `README.md` such as:

   ```markdown
   # MinuxKey Homebrew tap

       brew install --cask mrkhoa99/tap/minuxkey

   MinuxKey's release workflow updates this repository. To change the cask, edit
   `packaging/homebrew/minuxkey.rb.in` in https://github.com/mrkhoa99/minuxkey instead.
   ```
2. Create a **fine-grained personal access token** (GitHub → Settings → Developer settings →
   Fine-grained tokens): resource owner `mrkhoa99`, **Only select repositories** →
   `mrkhoa99/homebrew-tap`, permission **Contents: Read and write**, expiry one year at most
   (put the renewal in your calendar). Add it to the `release` environment as
   `HOMEBREW_TAP_TOKEN`. (Alternative: a deploy key with write access on the tap; it never
   expires, but the workflow would need an SSH checkout.)

**Each release**:
1. Set `version` in `[workspace.package]` of `Cargo.toml` (it shows in the menu and installer),
   add a matching entry at the top of `crates/minuxkey-linux/data/changelog` (Debian changelog
   format; `scripts/linux/package.sh` refuses to build when the two differ), and merge.
2. Optional, on a Mac with the identities in the login keychain: `scripts/macos/package.sh`
   with the three `APPLE_API_*` variables (see the script header) to try signing locally.
3. `git tag vX.Y.Z && git push origin vX.Y.Z`. The tag must equal `v` + the version, or the
   workflow stops before building (`scripts/release/check-version.sh`).
4. The workflow publishes release `vX.Y.Z` with `MinuxKey-X.Y.Z.dmg`, `MinuxKey-X.Y.Z.pkg`,
   a `.sha256` for each, and notes
   from [docs/macos/release-notes.md](docs/macos/release-notes.md), plus a build attestation for
   the downloads. Run the "Installer" rows of
   the [manual checklist](docs/macos/manual-test.md) on the downloaded file.
   The same release has `MinuxKey-X.Y.Z-setup.exe` and its `.sha256`, attested too, and the
   Windows section of the notes from [docs/windows/release-notes.md](docs/windows/release-notes.md);
   run the installer rows of [docs/windows/manual-test.md](docs/windows/manual-test.md) on it.
   It also has `minuxkey_X.Y.Z_amd64.deb` and `minuxkey_X.Y.Z_arm64.deb`, each with a `.sha256`
   and attested, and the Linux section of the notes from
   [docs/linux/release-notes.md](docs/linux/release-notes.md); run the "Package (015)" rows of
   [docs/linux/manual-test.md](docs/linux/manual-test.md) on one.
5. It also publishes `MinuxKey-X.Y.Z.zip` (the app alone) and then commits `minuxkey X.Y.Z` to
   the tap. If that last step fails (token missing or expired, `brew audit` problem), the
   release is already published and stays so; fix the cause, then run
   `scripts/release/update-tap.sh vX.Y.Z` (it clones the tap with your `gh` login, checks the
   cask with `brew style` and `brew audit`, commits and pushes; running it twice is harmless).
   Run the "Homebrew" rows of the manual checklist in a test user account.

The cask itself is `packaging/homebrew/minuxkey.rb.in`; the `cask` CI check runs `brew style`
on it in every pull request.

Pinned actions: every `uses:` in `.github/workflows/` names a commit SHA, with the version in a
comment. To update one, find the new tag's commit (`git ls-remote --tags
https://github.com/OWNER/ACTION refs/tags/vX.Y.Z`; for annotated tags use the `^{}` line) and
replace both.

Without credentials, `scripts/macos/package.sh --unsigned` builds the same installer and disk image for
testing (macOS warns about it, as expected).

## Privacy

MinuxKey never logs, stores or sends typed text (constitution IV). That applies to tests,
debugging aids and CI too: no telemetry, and no artifacts containing user data.
