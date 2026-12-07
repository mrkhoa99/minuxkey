# Contract: the release with Linux

## `.github/workflows/release.yml`

```text
tag vX.Y.Z pushed
  ├─ windows   (013)  windows-2025         → artifact windows-installer
  ├─ linux     (015)  ubuntu-22.04         → artifact linux-deb-amd64
  │                   ubuntu-22.04-arm     → artifact linux-deb-arm64
  └─ macos     needs: [windows, linux]     → signs, notarizes, attests, publishes everything
```

`linux` job, per matrix entry, no secrets and no environment:

1. checkout; `scripts/release/check-version.sh "$GITHUB_REF_NAME"`;
2. `cargo test --workspace --locked`;
3. `scripts/linux/package.sh`;
4. install the `.deb` on the runner and run `scripts/linux/ibus-smoke-test.sh --installed`
   (the release ships only a package that types);
5. upload `target/minuxkey_*.deb` as `linux-deb-<arch>` (`if-no-files-found: error`).

`macos` job changes:

- `needs: [windows, linux]`: if either fails, the job doesn't start and nothing is published
  (FR-002).
- downloads `linux-deb-amd64` and `linux-deb-arm64` into `target/`;
- `attest build provenance` adds `target/minuxkey_*.deb` to its subjects;
- the publish step writes `minuxkey_<v>_amd64.deb.sha256` and `…_arm64.deb.sha256` (same
  `shasum -a 256` format), appends `docs/linux/release-notes.md` to the notes, and attaches both
  packages and their checksums to the same `gh release create`.

The Homebrew tap step is unchanged.

## `docs/linux/release-notes.md`

A `## MinuxKey @VERSION@ for Linux` section (FR-009):

- which file: `…_amd64.deb` for most PCs, `…_arm64.deb` for ARM64 (e.g. a VM on an Apple
  Silicon Mac); `dpkg --print-architecture` tells;
- install: `sudo apt install ./minuxkey_@VERSION@_amd64.deb` (or open it in the software
  installer); log out and in; Settings → Keyboard → Add Input Source → Vietnamese → MinuxKey;
  Super+Space;
- supported systems; other distributions: build from source (link to `docs/linux/README.md`);
  desktops that don't use IBus;
- verify: `sha256sum -c …deb.sha256`, `gh attestation verify …deb --repo mrkhoa99/minuxkey`;
- use (as 014), update (install the new file; log out and in), uninstall (remove the input
  source first, then `sudo apt remove minuxkey`; `rm -r ~/.config/minuxkey` for the settings);
- privacy (as macOS and Windows).

## Users can verify

```sh
sha256sum -c minuxkey_0.3.0_amd64.deb.sha256
gh attestation verify minuxkey_0.3.0_amd64.deb --repo mrkhoa99/minuxkey
dpkg-deb --info minuxkey_0.3.0_amd64.deb      # version, dependencies
```
