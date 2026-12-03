# Contract: the `minuxkey` cask (what users get)

The tap is `mrkhoa99/tap` (repository `mrkhoa99/homebrew-tap`), and the cask token is
`minuxkey`. The stanzas are listed in [data-model.md](../data-model.md#cask--minuxkey).

| Command | Result | Spec |
|---|---|---|
| `brew install --cask mrkhoa99/tap/minuxkey` | Taps `mrkhoa99/tap` if needed, downloads `MinuxKey-<v>.zip` from the GitHub release, verifies its SHA-256 and moves `MinuxKey.app` to `~/Library/Input Methods`. Asks for no password. Then it shows the caveats. | US1, FR-002–FR-005 |
| same, on macOS 12 or older | Refuses: "This software does not run on macOS versions older than Ventura" (Homebrew's wording) | US1 #4 |
| same, with a `.pkg` install present | Fails: "It seems there is already an Input Method at '~/Library/Input Methods/MinuxKey.app'". Adding `--force` overwrites it, and settings are kept. | edge case, R2 |
| same, checksum mismatch | Refuses to install ("SHA256 mismatch"); nothing is moved | edge case, FR-004 |
| `brew upgrade` (after `brew update`, which it runs by default) | Replaces the app in place, then terminates the running `minuxkey-macos`. The new version starts the next time the input method is used. Settings and the Input Sources entry stay. | US2, FR-006 |
| `brew uninstall --cask minuxkey` | Sends TERM to MinuxKey and removes the app. Settings stay. | US3 #1–2, FR-007 |
| `brew uninstall --zap --cask minuxkey` | Same, and also deletes `~/Library/Preferences/io.github.mrkhoa99.inputmethod.MinuxKey.plist` | US3 #3 |
| `brew info --cask minuxkey` | Shows version, description and caveats | FR-005 |
| `brew livecheck --cask minuxkey` | Reports the latest GitHub release version | maintenance |

## Caveats text (exact wording may be polished; the content is fixed)

```text
To type Vietnamese, add MinuxKey once in:
  System Settings → Keyboard → Text Input → Input Sources → Edit… → + → Vietnamese → MinuxKey
If MinuxKey isn't listed there, log out and back in once.
After uninstalling, remove MinuxKey from that list too (select it, click −).
```

## Not provided

- Adding the Input Sources entry automatically (010 R15).
- Installing for all users (`/Library/Input Methods`).
- A formula that builds from source.
- Listing in the official `homebrew/cask` (out of scope).
