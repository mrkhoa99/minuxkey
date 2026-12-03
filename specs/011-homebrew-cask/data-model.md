# Data Model: Homebrew cask (011)

There's no runtime data: MinuxKey's settings are unchanged from 010. These are the artifacts
this feature produces and how they relate.

## App archive — `MinuxKey-<version>.zip`

| Attribute | Value / rule |
|---|---|
| Contents | `MinuxKey.app` only, at the archive root (`ditto -c -k --keepParent`) |
| App | The same universal app as in the `.pkg`. Signed with Developer ID Application and the hardened runtime, notarization ticket **stapled** (signed builds) |
| Version | Equals `version` in `Cargo.toml`, the tag without `v`, and the app's `CFBundleShortVersionString` |
| Checksum | `MinuxKey-<version>.zip.sha256`, one line `<hex>  MinuxKey-<version>.zip` |
| Attestation | Included in the release's build-provenance attestation (010 R17) |
| Built by | `scripts/macos/package.sh`, printed as the third path (after `.pkg`, `.dmg`) |

**Validation**: Signed builds must pass these checks before the archive is written. If any
fails, `package.sh` fails, and the release publishes nothing:
- `stapler validate MinuxKey.app`
- `spctl --assess --type execute -vv MinuxKey.app` shows `source=Notarized Developer ID`

## Cask — `minuxkey`

The template is `packaging/homebrew/minuxkey.rb.in`. The rendered copy is the tap's
`Casks/minuxkey.rb`.

| Stanza | Value |
|---|---|
| `version` | `@VERSION@` → e.g. `0.1.0` |
| `sha256` | `@SHA256@` → the archive's SHA-256 (64 lowercase hex) |
| `url` | `https://github.com/mrkhoa99/minuxkey/releases/download/v#{version}/MinuxKey-#{version}.zip` |
| `name` / `desc` / `homepage` | `MinuxKey` / "Vietnamese input method (Telex and VNI)" / the repository |
| `livecheck` | GitHub latest release |
| `depends_on` | `macos: :ventura` (13 or later) |
| `input_method` | `"MinuxKey.app"` → `~/Library/Input Methods/MinuxKey.app` |
| `preflight_steps` | on the staged app: `codesign` (Developer ID of team `X4QPH78765`, unmodified), `xcrun stapler validate` (network allowed), then `xattr -dr com.apple.quarantine`; any failure stops the install (research R15) |
| `postflight_steps` | `terminate_process "minuxkey-macos"` (the new version starts at next use) |
| `uninstall` | `signal: [["TERM", "io.github.mrkhoa99.inputmethod.MinuxKey"]]` |
| `zap` | `trash: "~/Library/Preferences/io.github.mrkhoa99.inputmethod.MinuxKey.plist"` |
| `caveats` | The Input Sources step, the log-out hint, and the reminder to remove the entry after uninstall |

**Rendering rule** (`render-cask.sh`):
- `VERSION` must match `^[0-9]+\.[0-9]+\.[0-9]+$` and `SHA256` must match `^[0-9a-f]{64}$`.
- Otherwise the script exits 2 and prints nothing.
- No placeholder may remain in the output.

## Tap — `mrkhoa99/homebrew-tap`

- A public GitHub repository holding `Casks/minuxkey.rb` and `README.md`.
- Users reach it as `mrkhoa99/tap`: Homebrew drops the `homebrew-` prefix.
- History: one commit per release, `minuxkey X.Y.Z`, by `github-actions[bot]` (or by the
  maintainer, when the update is done by hand).

## Tap token — `HOMEBREW_TAP_TOKEN`

- A fine-grained personal access token that only works on `mrkhoa99/homebrew-tap`, with
  **Contents: Read and write**.
- Stored only in the `release` environment, next to 010's six secrets.
- Expires within one year. When it expires, the tap step fails and the release stays
  published (spec US4 scenario 2).

## Relationships and lifecycle

```text
tag vX.Y.Z
  → package.sh: app (signed, stapled) → .pkg, .dmg, .zip
  → attest (.pkg, .dmg, .zip) → gh release create (… + .zip + .zip.sha256)
  → update-tap.sh: .zip.sha256 → render cask → brew audit → commit + push to the tap
user: brew update → sees cask X.Y.Z → brew upgrade → downloads .zip, verifies sha256
      → moves app into ~/Library/Input Methods → terminate_process → new version on next use
```
