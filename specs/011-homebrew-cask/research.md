# Research: Homebrew cask (011)

Checked against Homebrew 7.0.18 on macOS 27.2: its own source
(`Library/Homebrew/cask/artifact/*.rb`) and `docs/Cask-Cookbook.md`, plus a draft cask run
through `brew style` (2026-12-02).

## R1 — How the cask installs an input method

- **Decision**: Use the cask's `input_method "MinuxKey.app"` artifact.
- **Rationale**: Homebrew's `input_methoddir` defaults to `~/Library/Input Methods`
  (`cask/config.rb`), the same per-user location as the 010 `.pkg`. Homebrew *moves* the app
  there from its download folder. It needs no `sudo` because the folder belongs to the user
  (spec FR-003).
- **Alternatives considered**:
  - The `pkg` stanza with our `.pkg`: Homebrew runs `sudo installer -target /`, but our package
    only allows the home-folder domain (010 R5). That would fail, or need a password.
  - `artifact "MinuxKey.app", target: "~/Library/Input Methods/MinuxKey.app"`: works, but
    `input_method` says what it is and is the documented way.
- **Consequence**: The cask needs the bare app, not the `.pkg` or `.dmg`. That is the reason for the
  new `.zip` (R3).

## R2 — An app already in `~/Library/Input Methods` (installed from the `.pkg`)

- **Finding** (`cask/artifact/moved.rb`): if the target exists, Homebrew stops with "It seems
  there is already an Input Method at '…'", unless `--force` is given, which overwrites it.
- **Decision**: Keep Homebrew's behavior. README: "pick one install route". To switch from
  the `.pkg`, run `brew install --cask --force mrkhoa99/tap/minuxkey`, or uninstall first. Either way
  the settings are kept: they live in `~/Library/Preferences`, not inside the app.

## R3 — The `.zip` release asset

- **Decision**:
  - `package.sh` gains a step after the `.pkg` is notarized: staple the notarization ticket
    to `MinuxKey.app` itself, check it (`stapler validate`,
    `spctl --assess --type execute`), then archive it with
    `ditto -c -k --keepParent MinuxKey.app MinuxKey-<version>.zip`.
  - `ditto` keeps the code signature, extended attributes and symlinks that `zip` can lose.
  - Unsigned builds zip the ad hoc app.
- **Notarization**:
  - Notarizing the `.pkg` already submits the app inside it, and Apple issues tickets by code
    hash. So stapling the app normally works without a third submission.
  - If `stapler staple` on the app fails, the script notarizes the `.zip` itself (the existing
    `notarize` function can't staple a zip, so it gets a flag to skip that), then staples the app
    and zips it again.
- **Rationale**: A stapled app passes Gatekeeper offline. The extra cost is one `ditto` and,
  rarely, a few minutes.
- **Release**:
  - The `.zip` gets a `.sha256`.
  - It joins the attestation `subject-path` (010 R17).
  - The release notes say it is meant for Homebrew.

## R4 — Restart on upgrade, stop on uninstall

- **Findings**:
  - In `launchctl list`, MinuxKey's process is labelled
    `application.io.github.mrkhoa99.inputmethod.MinuxKey.<n>.<n>`. Homebrew's `signal:` matches
    exactly that pattern by bundle ID (`running_processes`).
  - `signal:` is skipped during `brew upgrade`, unless `on_upgrade: :signal` is set.
  - `quit:` goes through System Events and needs Automation permission, which suits an input
    method poorly.
- **Decisions**:
  - `uninstall signal: [["TERM", "io.github.mrkhoa99.inputmethod.MinuxKey"]]` stops MinuxKey on
    uninstall (spec US3).
  - `postflight_steps do terminate_process "minuxkey-macos" end` runs *after* the new app is in
    place. macOS then starts the new version the next time it needs the input method. This is
    the same idea as the 010 `postinstall` script's `pkill` (spec FR-006).
  - We don't use `on_upgrade: :signal`. It would stop MinuxKey *before* the new app is moved in,
    and the system could restart the old app in between.
- **Style**:
  - Homebrew 7 requires structured `*_steps` blocks in official taps; Ruby `postflight do`
    blocks are only tolerated in third-party taps.
  - `brew style` flagged `postflight do` and `">= :ventura"`. The draft passes with
    `postflight_steps` and `depends_on macos: :ventura` (macOS 13 or later, spec FR-003).
  - Writing it the official way keeps a future move to homebrew-cask open.

## R5 — `--zap` and settings

- **Decision**: `zap trash: "~/Library/Preferences/io.github.mrkhoa99.inputmethod.MinuxKey.plist"`.
  This is MinuxKey's only saved state (on/off, method, tone style; constitution IV: no typed
  text). A plain uninstall keeps it (spec US3).

## R6 — The Input Sources step and caveats

- **Decision**: Use a `caveats` block with the System Settings path and the "log out and back in if
  it isn't listed" hint (same text as the 010 conclusion page). Homebrew shows caveats after
  install and in `brew info`.
- **Uninstall reminder**: There is no structured "uninstall caveats". The README and release notes
  carry the reminder to remove the Input Sources entry. The install caveat also says it, so
  users see it once (spec US3 scenario 4, met through the documentation).

## R7 — Gatekeeper and quarantine (risk; checked on the first signed release)

- **Finding**: Homebrew sets `com.apple.quarantine` on downloads and carries it onto the
  extracted app (`cask/download.rb`, `cask/quarantine.rb`). The `.pkg` route never had this,
  because files installed by Installer are not quarantined.
- **Expectation**: A Developer ID–signed, notarized and stapled app passes Gatekeeper with the
  quarantine flag. That is the point of notarization, and it is how every notarized cask
  works. Whether macOS shows a one-time "downloaded from the Internet" prompt when the
  *system* launches an input method can only be seen with a real notarized build.
- **Decision**:
  - Quickstart step Q4 checks this on the first signed release, in a separate macOS user
    account (lesson from 010).
  - If macOS blocks the launch, we fix it in the app's signing, not by stripping quarantine in
    the cask. Homebrew no longer offers `--no-quarantine` for that reason.
  - Until checked, README presents Homebrew next to the `.dmg`, not instead of it.
- **Result (v0.1.0, 2026-12-03)**: on an Intel Mac that had never had MinuxKey,
  `brew install --cask mrkhoa99/tap/minuxkey` installed it. When MinuxKey first ran, macOS showed
  its one-time **"downloaded from the Internet" confirmation**; after Open, Telex typing worked.
  Nothing was *blocked*: that is what notarization prevents. The confirmation itself is what
  macOS shows for every quarantined app on first launch, notarized or not, and the `.pkg` route
  avoids it only because Installer doesn't quarantine what it installs.
- **Decision after the result**: the maintainer asked to remove the prompt. The cask now runs the
  check itself and clears the mark only when it passes (R15). This replaces R7's original "don't
  strip quarantine": the original worry was skipping the check, and R15 doesn't skip it.
  README keeps the `.dmg`/`.pkg` first until a fresh Mac confirms no prompt with the next release.

## R8 — Keeping the cask in the main repository, rendering it into the tap

- **Decision**:
  - The cask source lives in this repository as `packaging/homebrew/minuxkey.rb.in`, with
    `@VERSION@` and `@SHA256@` placeholders. It is reviewed in pull requests like everything
    else.
  - `scripts/release/render-cask.sh VERSION SHA256` prints the filled-in cask.
  - The tap `mrkhoa99/homebrew-tap` holds only the rendered `Casks/minuxkey.rb` and a short
    README.
- **Rationale**:
  - There is one place to review changes.
  - The tap holds no logic.
  - CI can check the cask on every PR by rendering it with the current `Cargo.toml` version and
    a dummy checksum.
- **Alternatives considered**:
  - Editing the cask directly in the tap: changes there skip this repo's review.
  - `brew bump-cask-pr`: built for opening PRs against official taps, and needs a fork.

## R9 — Checking the cask in CI (spec FR-011)

- **Findings**:
  - `brew style <path>` applies the cask cops when the file is in a `Casks/` folder. No tap is
    needed: a `Casks/minuxkey.rb` path in a temp directory works.
  - `brew audit` refuses paths ("Use `brew audit [name …]`") and needs a tap.
- **Decisions**:
  - **Pull requests**: a new `cask` job in `ci.yml` renders the cask into a temp `Casks/` folder
    and runs `brew style`. It runs on `ubuntu-latest`, which has Homebrew pre-installed; the
    cops are plain RuboCop and need no macOS. It is added to the `ci` gate's `needs`. If the
    Linux runner can't run the cask cops, the job moves to `macos-latest` (non-blocking, like
    010's macOS jobs).
  - **Releases**: before pushing, the tap-update step taps the checked-out tap folder locally
    and runs `brew audit --cask --online --strict mrkhoa99/tap/minuxkey`. This checks the real
    URL and checksum on the published release, so a broken cask never lands in the tap.

## R10 — Updating the tap from the release workflow (spec FR-008–FR-010)

- **Decision**:
  - A step *after* `gh release create`, so a failure there can't unpublish anything. It
    checks out `mrkhoa99/homebrew-tap` with `secrets.HOMEBREW_TAP_TOKEN` into `tap/` (pinned
    `actions/checkout`), then runs `scripts/release/update-tap.sh vX.Y.Z tap`. The script:
    1. reads the checksum from the published `MinuxKey-X.Y.Z.zip.sha256` (`gh release download`);
    2. renders the cask into `tap/Casks/minuxkey.rb`;
    3. audits it (R9), commits as `github-actions[bot]` with message `minuxkey X.Y.Z`, and pushes;
    4. does nothing if the cask is already at that version and checksum (safe to rerun).
  - If the secret is missing, the step fails with `::error::` naming `HOMEBREW_TAP_TOKEN`, and
    the job shows red. The release stays published.
  - **Manual fallback** (FR-010): `scripts/release/update-tap.sh vX.Y.Z` with no folder. It
    clones the tap to a temp folder with the maintainer's own `gh` login and does the same.
- **Token**:
  - A fine-grained personal access token: resource owner `mrkhoa99`, repository access *only*
    `mrkhoa99/homebrew-tap`, permission **Contents: Read and write**, expiry ≤ 1 year (renewal
    noted in CONTRIBUTING).
  - It is stored in the `release` environment only (tag-restricted, required reviewer from
    010 R17), so pull-request runs can't read it (FR-009).
- **Alternatives considered**:
  - A deploy key (SSH) on the tap: also one-repository and it never expires, but the maintainer
    chose a token. Recorded as an option in CONTRIBUTING.
  - The default `GITHUB_TOKEN`: it can't write to another repository.

## R11 — Roadmap renumbering (spec FR-013)

- **Decision**: In one commit, 011 becomes Homebrew cask, Windows 011→012, Linux 012→013, and
  settings 013→014. This updates the references in `ROADMAP.md`, the specs (001, 002, 004,
  005, 007, 008, 010), `docs/journey/`, `docs/macos/manual-test.md`, and two code comments
  (`placement.rs`, `settings.rs`). That is about 30 lines, the same practice as the 010 reorder.
  The user-input quote in 010's spec is a historical record and keeps its original numbers,
  followed by a "(renumbered in 011)" note.

## R12 — Dependencies

- **New tools**: none in the build (Homebrew is used only in CI, the release workflow and by
  users).
- **New crates**: none, so `cargo deny` is unaffected.
- **New action**: none. The tap checkout reuses the pinned `actions/checkout`.

## R13 — Found during implementation: tap trust (Homebrew 6+)

- **Finding**: `brew audit` on a cask in a locally tapped folder failed with "Refusing to load
  cask … from untrusted tap". Since Homebrew 6.0, Homebrew loads formulae and casks from
  non-official taps only once they are trusted (`brew trust`; Homebrew's `docs/Tap-Trust.md`).
- **Users**: not affected. `brew install --cask mrkhoa99/tap/minuxkey`, with the full name, trusts
  exactly that cask, and later `brew upgrade`/`uninstall` by short name works. The README keeps
  the fully qualified command; it never tells users to trust the whole tap.
- **Scripts**: `update-tap.sh` runs `brew trust --cask minuxkey/release-check/minuxkey` for its
  temporary check tap and runs `brew untrust` + `brew untap` on exit.
- **Also**: `brew audit … | tail` exits 0 even when the audit fails (a pipe reports its last
  command). The scripts don't pipe checks.

## R14 — Found in the first release (v0.1.0): the audit needs a GitHub token

- **Finding**: the v0.1.0 run published the release, then the tap step failed: `brew audit
  --online` calls the GitHub API, and without a token it uses the anonymous limit of 60
  requests an hour per IP address, which a shared CI runner had already used up ("API rate
  limit exceeded"). The release stayed published, as designed (FR-010).
- **Decision**: the workflow step sets `HOMEBREW_GITHUB_API_TOKEN` to the job's read-only
  `github.token`; `update-tap.sh` falls back to `gh auth token` when it isn't set, so the manual
  fallback gets the same, higher limit.

## R15 — Check the app in the cask, then clear the quarantine mark (after v0.1.0)

- **Problem**: R7's result: Homebrew quarantines its downloads, so macOS asks "downloaded from the
  Internet, open?" when the system first runs MinuxKey, typically at a moment the user didn't
  open anything. The `.pkg` route never asks (Installer doesn't quarantine).
- **What the quarantine mark is for**: on first launch macOS checks the app (a valid Developer ID
  signature, notarized by Apple) and asks the user to confirm. Removing the mark *without* that
  check would let anything through; removing it *after* the same checks keeps the protection
  and only drops the question.
- **Decision**: `preflight_steps` in the cask, on the staged copy, before Homebrew moves it into
  `~/Library/Input Methods`. Each step must succeed or the install stops:
  1. `codesign --verify --deep --strict` with the requirement "Apple-issued Developer ID
     Application certificate (`1.2.840.113635.100.6.1.13`) of team `X4QPH78765`". This is
     stricter than Gatekeeper, which accepts any Developer ID: only this developer's apps pass.
  2. `xcrun stapler validate`: Apple's notarization ticket is attached and still valid. It asks
     Apple about revocation, so this one step has `network_access: true` (Homebrew's step
     sandbox blocks the network by default; without it, stapler exits 68, "host unknown").
  3. `xattr -dr com.apple.quarantine` on the app.
  Homebrew has already checked the download's SHA-256 against the cask, so the file is the one
  the release workflow published.
- **Found while testing** (Homebrew 7.0.19, real v0.1.0 app, installed with `--input-methoddir`
  into a scratch folder):
  - `spctl --assess` can't run inside the step sandbox ("internal error in Code Signing
    subsystem"); `codesign -R=notarized` fails there too. Hence codesign plus stapler.
  - The checks reject a modified app (exit 1), another team's signature (3), and an ad hoc
    re-signed copy (3; stapler 65).
  - `brew style` accepts the structured `run` steps (no Ruby `preflight do` block, R4).
- **Upgrades**: Homebrew stages each new version the same way, so `brew upgrade` runs the same
  checks.
- **Users already on 0.1.0**: they have answered the prompt once; nothing changes for them.
- **Still to confirm**: on a fresh Mac or account with the next release, no prompt (manual row H1).
