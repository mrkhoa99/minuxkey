# Contract: Installer and release pipeline

## Scripts

| Script | Does | Needs |
|---|---|---|
| `scripts/macos/build-app.sh [--universal]` | builds and assembles `MinuxKey.app` (005 bundle contract), prints its path | Rust; `--universal`: both macOS targets |
| `scripts/macos/install.sh` | unchanged for developers: build-app, ad hoc sign, copy in place | — |
| `scripts/macos/package.sh [--unsigned]` | build-app `--universal`; sign app (hardened runtime); `pkgbuild` + `productbuild`; sign pkg; notarize; staple; verify; then the disk image (`hdiutil`, UDZO) holding the pkg and a read-me, signed with the Application identity, notarized, stapled; prints the `.pkg` path, then the `.dmg` path | signed: the two identities in the keychain and `APPLE_API_KEY_PATH`, `APPLE_API_KEY_ID`, `APPLE_API_ISSUER_ID` in the environment |
| `scripts/macos/uninstall.sh` | stops MinuxKey, deletes `~/Library/Input Methods/MinuxKey.app`, forgets the package receipt | — |
| `scripts/release/check-version.sh vX.Y.Z` | exit 0 if the tag equals `v` + workspace version, else 1 with a message | — |

Exit codes: 0 success; non-zero with a one-line reason on stderr naming the failed step. No
script prints secret values or runs with `set -x`.

## Installer (`MinuxKey-X.Y.Z.pkg`)

| Property | Value |
|---|---|
| Signature | Developer ID Installer; notarized and stapled |
| App inside | Developer ID Application, hardened runtime, secure timestamp, universal (arm64 + x86_64) |
| Domain | current user's home only, no admin password |
| Installs | `~/Library/Input Methods/MinuxKey.app`, replacing an older one in place |
| Minimum OS | macOS 13.0 (refused below, with a message) |
| postinstall | stops a running `minuxkey-macos`; nothing else |
| Pages | Welcome (what MinuxKey is, privacy), Conclusion (enable in Input Sources; log out once if it isn't listed) |
| Never asks | Accessibility, Input Monitoring, Full Disk Access, network |

## Workflow `.github/workflows/release.yml`

| Item | Value |
|---|---|
| Trigger | `push` of a tag `v*` only |
| Environment | `release` (secrets; deployment rule: tags `v*`) |
| Permissions | `contents: write` (create the release); nothing else |
| Steps | check version → tests → import certificates (temporary keychain) → package.sh → checksum → `gh release create` with notes |
| Outputs | release `vX.Y.Z`: `MinuxKey-X.Y.Z.dmg`, `MinuxKey-X.Y.Z.pkg`, a `.sha256` for each, notes |
| On failure | no release created; temporary keychain and key file deleted (`if: always()`) |

Secrets: see [research.md R8](../research.md#r8--the-release-pipeline-and-its-secrets).
