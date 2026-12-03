# 011 — Homebrew cask

Spec: [specs/011-homebrew-cask](../../specs/011-homebrew-cask/spec.md)

## Before the spec: why Homebrew, and not the App Store (2026-12-02)

While finishing 010's follow-ups (a `.dmg`, build attestations), the maintainer asked how to
distribute MinuxKey safely and whether the Mac App Store was an option. The App Store doesn't fit
an input method. Store apps run in a sandbox from `/Applications`, while an input method lives in
`Input Methods` and is loaded by macOS's text-input system. Developer ID signing and
notarization (010) is Apple's path for this kind of software. The maintainer then chose
**Homebrew**, in three decisions:

- **Where**: an own tap, `mrkhoa99/homebrew-tap`. The official `homebrew/cask` list wants
  established projects and an existing release.
- **How**: a new small spec 011, which renumbers Windows to 012, Linux to 013 and settings to 014.
- **Updates**: automatic, from the release workflow, using a token that can write to the tap only.

**For newcomers: tap, cask.** Homebrew installs software from *taps*, which are git
repositories of package descriptions. `homebrew/cask` is the big official one. Anyone can publish
their own as `github.com/USER/homebrew-NAME`, and users reach it as `USER/NAME`. A *cask*
describes a ready-made macOS app: where to download it, its checksum, and where to put it. (A
*formula*, by contrast, builds from source.) A cask is a small Ruby file, but you write it as
configuration, not as a program.

## Step 1: `/speckit-specify`

The spec has four stories:
- install (P1)
- `brew upgrade` (P1)
- uninstall and `--zap` (P2)
- the tap updating itself on each release (P2)

The maintainer had decided everything that could have been an open question beforehand, so the
spec had no clarifications.

## Step 2: `/speckit-plan`: reading Homebrew's own source

Most decisions came from Homebrew's source code (version 7.0.18) and its Cask Cookbook, not from
memory:

- **`input_method "MinuxKey.app"`**: Homebrew moves the app into `~/Library/Input Methods`, with no
  password (R1). Our `.pkg` can't be used: Homebrew installs packages system-wide with `sudo`.
- **A new `.zip` asset** holding the app alone. It is stapled with the ticket that the `.pkg`
  notarization already earned, because Apple issues tickets per code signature (R3).
- **Restart after the move, not before** (R4). `postflight_steps { terminate_process }` stops the
  old MinuxKey once the new app is in place, so macOS starts the new one. `uninstall signal:`
  stops it on uninstall; Homebrew skips it during upgrades, which is what we want.
- **Homebrew 7's structured steps**: `brew style` rejected a Ruby `postflight do … end` block and
  `">= :ventura"`. The official forms are `postflight_steps` and `depends_on macos: :ventura`.
- **Template here, rendered copy in the tap** (R8): changes to the cask are reviewed in this
  repository's pull requests; the tap holds no logic.
- **Risk noted** (R7): Homebrew marks downloads as quarantined, which the `.pkg` route never did.
  A notarized app should pass, but this is only checked on the first signed release.

## Steps 3–4: `/speckit-tasks`, `/speckit-implement`

There are 14 tasks.

**A surprise during implementation: tap trust.** Since Homebrew 6, Homebrew refuses to load
casks from a tap you haven't *trusted* ("Refusing to load cask … from untrusted tap"). Users
aren't affected: installing with the full name, `brew install --cask mrkhoa99/tap/minuxkey`,
trusts that one cask. Our scripts are: they now run `brew trust --cask` on their temporary
check tap, and undo it afterwards.

A second, smaller lesson: in a quick test, `brew audit … | tail` printed a failure but exited 0,
because a pipe reports the last command's status. The scripts never pipe a check whose exit
status matters.

**What was checked without a release:**
- The cask renders and passes `brew style` and `brew audit --strict` (offline).
- `package.sh --unsigned` produces the `.zip`, and its code signature survives unzipping.
- `update-tap.sh` was run against a local fake tap: the first run commits and pushes, the second
  run says "tap already at 0.1.0".

The real install, upgrade and uninstall (manual rows H1–H6) run in a separate macOS user account
with the first signed release.

**Rust concepts**: none new. This feature is packaging around the existing app. The one Rust
link is `Cargo.toml`'s `version`, which `render-cask.sh`'s CI check reads, so the version in the
menu, the installer, the `.zip` and the cask all come from one place.

## The first release: v0.1.0 (2026-12-03)

Setting up signing and cutting the first tag surfaced four things that no test could have:

- **Only the Account Holder can create a Developer ID Installer certificate.** Xcode showed the
  role as Admin and refused. The way around it keeps the private key on the Mac: make a
  *certificate signing request* in Certificate Assistant, upload it on developer.apple.com,
  and double-click the `.cer` that comes back. A Developer ID certificate's key and certificate
  must sit in the **same** keychain (here, login) for Keychain Access to export them as a `.p12`.
- **A wrong secret only shows up when the step runs.** GitHub never shows a secret's value, so a
  mis-pasted Issuer ID surfaced as `notarytool`'s "must be a valid UUID". Rerunning just the
  failed job was enough; the tag stayed the same.
- **Anonymous GitHub API calls from CI run out.** `brew audit --online` failed with "API rate
  limit exceeded" because a shared runner had used up the 60 anonymous requests an hour. The
  release stayed published (as designed), the tap was updated by hand with `update-tap.sh`, and
  the workflow now gives Homebrew the job's read-only token (research R14).
- **Crates can be yanked under you.** A day after merging, `cargo deny` failed because
  `pin-project-lite 0.2.18` had been withdrawn from crates.io. `cargo update -p <crate>` moves
  just that one crate in `Cargo.lock` to a version that isn't yanked.

Then the open risk (R7) was checked on an Intel Mac new to MinuxKey. The Homebrew install worked,
but the first run showed macOS's "downloaded from the Internet" confirmation. Notarization
stops macOS from *blocking* an app; it doesn't skip that one-time question for a quarantined
download. Homebrew quarantines on purpose: the mark makes macOS check the app on first launch.

The fix keeps that check but runs it in the cask, before installing: `codesign` confirms the app
is signed by *this* developer's Developer ID and unmodified, and `stapler` confirms Apple's
notarization ticket. Only if both pass does the cask remove the mark, and then there's nothing
left for macOS to ask. Homebrew runs cask steps in a sandbox, which taught two things: `spctl`
(the usual Gatekeeper check) can't run there at all, and a step that needs the network must say
so (`network_access: true`), or it fails with a confusing "host unknown" (exit 68). Research R15
has the details.
