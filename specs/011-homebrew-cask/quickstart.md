# Quickstart: validating the Homebrew cask (011)

**Prerequisites**:
- A Mac with Homebrew, the Xcode Command Line Tools and Rust.
- For Q3–Q6: a **separate macOS user account** for testing (010 lesson: installing and
  uninstalling an input method in your daily account can confuse its Input Sources list).

## Q1: The cask template is valid (no Mac-specific tools needed)

```bash
v="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
mkdir -p /tmp/cask-check/Casks
scripts/release/render-cask.sh "$v" "$(printf '0%.0s' {1..64})" > /tmp/cask-check/Casks/minuxkey.rb
brew style /tmp/cask-check/Casks/minuxkey.rb          # → no offenses
scripts/release/render-cask.sh 1.0 abc; echo $?       # → 2, nothing on stdout
```

This is the same check as the CI job `cask` ([contracts/release.md](contracts/release.md)).

## Q2: The release builds the `.zip`

```bash
scripts/macos/package.sh --unsigned | tail -3        # .pkg, .dmg, .zip paths
unzip -l target/MinuxKey-*.zip | head                # MinuxKey.app/… at the root
```

With signing credentials (no `--unsigned`), the `.zip`'s app passes
`spctl --assess --type execute -vv` with `source=Notarized Developer ID`.

## Q3: Local install from a test tap (test account; unsigned build)

```bash
zip="$PWD/target/MinuxKey-$v.zip"
git init -q /tmp/test-tap && mkdir -p /tmp/test-tap/Casks
scripts/release/render-cask.sh "$v" "$(shasum -a 256 "$zip" | cut -d' ' -f1)" \
  | sed "s|url \".*\"|url \"file://$zip\"|" > /tmp/test-tap/Casks/minuxkey.rb
git -C /tmp/test-tap add -A && git -C /tmp/test-tap commit -qm test
brew tap local/minuxkey /tmp/test-tap
brew install --cask local/minuxkey/minuxkey
```

Expected:
- No password is asked.
- Caveats show the Input Sources step.
- `~/Library/Input Methods/MinuxKey.app` exists.

The unsigned app carries Homebrew's quarantine flag, so macOS may refuse to run it. For this
local run only, `xattr -dr com.apple.quarantine ~/Library/Input\ Methods/MinuxKey.app`. Q4
checks the real, notarized path.

After adding MinuxKey in Input Sources, typing works (manual rows S1–S3 of 010).

Then:
- Run `brew uninstall --cask local/minuxkey/minuxkey`. MinuxKey stops, the app is gone and the
  settings plist stays.
- Reinstall, then run `brew uninstall --zap …`. The plist is gone.
- Clean up with `brew untap local/minuxkey`.

## Q4: First signed release, end to end (test account)

After `vX.Y.Z` is released, in the test account:
- `brew install --cask mrkhoa99/tap/minuxkey`, then add MinuxKey in Input Sources. **No
  Gatekeeper prompt** when MinuxKey first runs (research R7). MinuxKey's menu shows X.Y.Z.
- `gh attestation verify ~/Library/Caches/Homebrew/downloads/*MinuxKey-X.Y.Z.zip --repo mrkhoa99/minuxkey`
  succeeds.

## Q5: Upgrade keeps settings

In the test account, with release N installed through Homebrew and VNI + old style chosen:
1. Release N+1.
2. Run `brew upgrade`.

Expected:
- Without logging out, the menu shows N+1.
- Settings still show VNI + old style.
- MinuxKey is still in Input Sources.

## Q6: The tap update fails safely

In a release run without `HOMEBREW_TAP_TOKEN` (for example, before the secret is added):
- The tap step fails with the missing-secret error.
- The GitHub release and all six files are published.
- `scripts/release/update-tap.sh vX.Y.Z` run by hand updates the tap.
- Running it again prints "tap already at X.Y.Z".
