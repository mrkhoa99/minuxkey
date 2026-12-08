## MinuxKey @VERSION@ for Linux

Vietnamese typing for Ubuntu, Debian and Linux Mint (x86_64 and ARM64), with **Telex** or
**VNI**: the same engine as on macOS and Windows, as an **IBus** input method, in X11 and Wayland
sessions.

### Which file

- **minuxkey_@VERSION@_amd64.deb**: most PCs (Intel or AMD, x86_64).
- **minuxkey_@VERSION@_arm64.deb**: ARM64 computers, including a Linux VM on an Apple Silicon Mac.

Not sure? `dpkg --print-architecture` prints `amd64` or `arm64`. The other file is refused by the
system ("wrong architecture").

Supported: **Ubuntu 22.04, 24.04 and 26.04**, **Debian 12** or later, and systems based on them
(Linux Mint 21 and later, Pop!_OS, …), with IBus (Ubuntu's and Debian's GNOME desktops use it).
Other distributions (Fedora, Arch, …): build from source, see
[docs/linux/README.md](https://github.com/mrkhoa99/minuxkey/blob/main/docs/linux/README.md).

### Install

1. Download the `.deb` for your computer below.
2. Open it in the software installer (double-click it, or right-click → *Open With App
   Center*), or in a terminal, in the folder you downloaded it to:
   `sudo apt install ./minuxkey_@VERSION@_amd64.deb` (`…_arm64.deb` on ARM64). It asks only for
   your password and installs IBus too if it is missing.
   - Ubuntu's App Center says **"Potentially unsafe … Unknown publisher"** for every package
     downloaded from outside its store; that's expected. To check the file first, see **Verify
     your download** below.
   - It also says **"License unknown"** and shows the package name, `minuxkey`, for every
     downloaded package: App Center reads a downloaded file only through PackageKit, which
     doesn't report licenses. MinuxKey's license is MIT OR Apache-2.0; once installed, the
     system's software catalog lists it as **MinuxKey** with its icon and license.
   - `apt` may print `Notice: Download is performed unsandboxed as root …`: it only means apt
     read the file from your home folder as root. Harmless.
3. **Log out and back in** (IBus looks for new input methods when it starts), or run
   `ibus restart` in a terminal.
4. **Settings → Keyboard → Add Input Source → Vietnamese → MinuxKey**.
5. Pick it with **Super+Space** or the input indicator in the top bar, and type.

On a desktop that uses another input framework (KDE Plasma often uses Fcitx5), MinuxKey installs
but isn't offered: it works only where IBus is the input method framework (`im-config` on Ubuntu
→ IBus).

Coming from the developer install of 0.2.0 (`scripts/linux/dev-install.sh`)? The package takes
its place; then remove the old copy with `scripts/linux/dev-install.sh --uninstall` (it leaves the
package alone).

### Verify your download (optional)

- **Built from this repository's public source by its release workflow** (needs the GitHub CLI,
  `gh`): `gh attestation verify minuxkey_@VERSION@_amd64.deb --repo mrkhoa99/minuxkey` must end
  with a ✓ "Verification succeeded". This is the check that proves where the file came from.
- **Not damaged in transit:** `sha256sum -c minuxkey_@VERSION@_amd64.deb.sha256` (in the folder
  holding both files) must print `OK`.
- `dpkg-deb --info minuxkey_@VERSION@_amd64.deb` shows the version and what it depends on.

### Use

- Type Telex (`tieesng vieetj` → `tiếng việt`) or VNI (`tie6ng1 vie65t` → `tiếng việt`). The word
  you're typing is underlined until it's finished; search boxes and suggestion lists may update
  only then.
- Press and release **Ctrl+Shift** (no other key), or use the indicator's menu, to switch
  Vietnamese on and off. The top bar shows **VI** or **EN**.
- The indicator's menu has **Telex** / **VNI**, the tone style (new `hoà` or old `hòa`),
  **Restore English words** (on: `text` stays `text`), **Marks: free / strict** and where the tone
  goes when a word's vowels are split. They apply in every app and are remembered.

### Update

Install the newer `.deb` the same way. Your settings are kept. The version you were using keeps
working until you log out and back in; then the new one is used.

### Uninstall

1. Remove MinuxKey from **Settings → Keyboard** first (otherwise GNOME keeps an entry that no
   longer works).
2. `sudo apt remove minuxkey` (or remove it in the software installer). This removes every file
   the package installed.
3. Your settings stay in your home folder; to remove them too: `rm -r ~/.config/minuxkey`.

### Privacy

The same as on macOS and Windows: MinuxKey never logs, stores or sends what you type and never
connects to the network. In fields that apps mark as password or PIN, it passes every key through
unchanged. The package runs no scripts when it installs or uninstalls and downloads nothing
itself.
