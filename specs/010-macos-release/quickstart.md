# Quickstart: validating 010 (macOS release)

Run from the repository root on a Mac (macOS 13+) with Rust and Xcode Command Line Tools.

## 1. Gates (every change)

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # includes settings.rs and session.rs tests on every OS
cargo deny check
scripts/release/check-version.sh v0.1.0   # → exit 0
scripts/release/check-version.sh v0.2.0   # → exit 1, "tag v0.2.0 does not match version 0.1.0"
```

## 2. Settings (US1) — source build

```bash
scripts/macos/install.sh
```

Then [docs/macos/manual-test.md](../../docs/macos/manual-test.md), new rows for Settings:
menu shows "Settings…"; each row of the spec's US1 table in TextEdit, Safari and Terminal;
change the method in the middle of `tiee` (the word finishes as Telex, the next one is VNI);
log out/in ×3 and restart once with VNI + old style (SC-003);
`defaults read io.github.mrkhoa99.inputmethod.MinuxKey` shows only `vietnameseEnabled`,
`inputMethod`, `toneStyle`; `defaults write io.github.mrkhoa99.inputmethod.MinuxKey inputMethod foo`
then restart MinuxKey → Settings shows Telex.

## 3. Package without credentials (layout)

```bash
scripts/macos/package.sh --unsigned           # → target/MinuxKey-0.1.0.pkg
lipo -archs "target/MinuxKey.app/Contents/MacOS/minuxkey-macos"   # → x86_64 arm64
pkgutil --payload-files target/MinuxKey-0.1.0.pkg   # → ./MinuxKey.app/…
```

Install it (right-click → Open past the expected warning, or `installer -pkg … -target
CurrentUserHomeDirectory`); it must land in `~/Library/Input Methods/MinuxKey.app`, replace the
source build in place (Input Sources still lists one MinuxKey, still enabled), and keep the
Settings choices (US3).

## 4. Signed package (once the certificates are in the login keychain)

```bash
APPLE_API_KEY_PATH=~/keys/AuthKey_XXXX.p8 APPLE_API_KEY_ID=… APPLE_API_ISSUER_ID=… \
  scripts/macos/package.sh
pkgutil --check-signature target/MinuxKey-0.1.0.pkg     # Developer ID Installer, trusted
spctl --assess --type install -vv target/MinuxKey-0.1.0.pkg   # accepted, source=Notarized Developer ID
xcrun stapler validate target/MinuxKey-0.1.0.pkg        # The validate action worked!
```

## 5. Release (after the PR is merged; maintainer)

1. In GitHub → Settings → Environments, create `release` (deployment tags: `v*`) and add the six
   secrets of [research.md R8](research.md#r8--the-release-pipeline-and-its-secrets).
2. Finish 005's dogfooding; then `git tag v0.1.0 && git push origin v0.1.0`.
3. The `release` workflow publishes v0.1.0 with `MinuxKey-0.1.0.pkg` and its `.sha256`.
4. SC-002: on another Mac or a fresh user account, download from the release page, check
   `shasum -a 256 -c MinuxKey-0.1.0.pkg.sha256`, open it (no warning), enable, type
   `Tieengs Vieetj ` → `Tiếng Việt `, in under 5 minutes.
5. SC-006: follow the uninstall steps in the release notes; nothing left in Input Sources or
   `~/Library/Input Methods`.

A pull request or a push to `main` must not start the `release` workflow (US4-4).
