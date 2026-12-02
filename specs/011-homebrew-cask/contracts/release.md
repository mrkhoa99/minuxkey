# Contract: release workflow additions (011)

This extends [010's release contract](../../010-macos-release/contracts/release.md). Everything
there still holds.

## Assets of release `vX.Y.Z`

| File | New? |
|---|---|
| `MinuxKey-X.Y.Z.dmg`, `.dmg.sha256` | no (010) |
| `MinuxKey-X.Y.Z.pkg`, `.pkg.sha256` | no (010) |
| `MinuxKey-X.Y.Z.zip`, `.zip.sha256` | **yes**. This is the Homebrew download, also usable by hand: unzip and move the app to `~/Library/Input Methods`. |

The build-provenance attestation covers all three files.

## `scripts/macos/package.sh`

- Output: three paths on the last three lines of stdout, in this order: `.pkg`, `.dmg`, `.zip`.
- Signed build: the app is stapled and checked (see the data model) before it is archived.
  If either check fails, the script exits non-zero.
- `--unsigned`: an ad hoc app is zipped and nothing is notarized.

## `scripts/release/render-cask.sh VERSION SHA256`

| Input | Exit | Output |
|---|---|---|
| valid version + 64-hex checksum | 0 | the cask on stdout, with no `@…@` placeholder left |
| a malformed argument, or the wrong number of arguments | 2 | usage on stderr, nothing on stdout |

## `scripts/release/update-tap.sh vX.Y.Z [TAP_DIR]`

1. Validates the tag (`vX.Y.Z`) and reads the checksum from the release asset
   `MinuxKey-X.Y.Z.zip.sha256` with `gh release download`. If the asset is missing, the script
   exits 1 with a message naming it.
2. Uses `TAP_DIR`, a checkout of the tap. Without it, the script clones `mrkhoa99/homebrew-tap`
   into a temp folder with `gh repo clone` (manual use).
3. Renders the cask into `TAP_DIR/Casks/minuxkey.rb`.
   - If the file is unchanged, it prints "tap already at X.Y.Z" and exits 0. Running it twice is
     safe.
4. Runs `brew style` and `brew audit --cask --online --strict` on the cask, after tapping
   `TAP_DIR` as `mrkhoa99/tap`. If either fails, it exits 1 before committing.
5. Commits as the current git identity (`github-actions[bot]` in CI) with the message
   `minuxkey X.Y.Z`, and pushes to the tap's default branch. If the push fails, it exits 1.

It never prints the token. The token reaches git only through the checkout's credentials, or
through `gh` when used by hand.

## `.github/workflows/release.yml`

Two changes:
- The publish step adds `.zip` and `.zip.sha256`, and the attestation `subject-path` adds the
  `.zip`.
- A new step runs **after** "publish the GitHub release" and before cleanup:
  1. If `secrets.HOMEBREW_TAP_TOKEN` is empty, it prints
     `::error::The release environment is missing a secret (HOMEBREW_TAP_TOKEN)…` and fails.
  2. Otherwise it checks out `mrkhoa99/homebrew-tap` with that token into `tap/`, using the
     pinned `actions/checkout`.
  3. It sets the git identity to `github-actions[bot]` and runs
     `scripts/release/update-tap.sh "$GITHUB_REF_NAME" tap`.
- If this step fails, the run shows failed, the release stays published, and the fix is
  `scripts/release/update-tap.sh vX.Y.Z` run by hand (CONTRIBUTING).

## `.github/workflows/ci.yml`

There is a new job, `cask`, on `ubuntu-latest`, and the `ci` gate adds it to its `needs`. It:
1. renders the template with the `Cargo.toml` version and a dummy checksum into
   `$RUNNER_TEMP/Casks/minuxkey.rb`;
2. runs `brew style` on that file.

The job has no secrets and is read-only.

## Secret

| Name | Where | What |
|---|---|---|
| `HOMEBREW_TAP_TOKEN` | `release` environment | A fine-grained PAT: repository `mrkhoa99/homebrew-tap` only, Contents read/write, expiry ≤ 1 year |
