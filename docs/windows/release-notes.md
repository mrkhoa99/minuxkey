
## MinuxKey @VERSION@ for Windows

Vietnamese typing for Windows 10 and 11 (x64 and Arm64 PCs, 64-bit and 32-bit apps), with
**Telex** or **VNI**: the same engine as on macOS.

### Install

1. Download **MinuxKey-@VERSION@-setup.exe** below and open it.
2. Windows may show **"Windows protected your PC"** (SmartScreen). The installer isn't
   code-signed yet, and SmartScreen warns about new unsigned downloads until they're widely
   used. Click **More info → Run anyway**. To check the file first, see **Verify your download**
   below.
3. Approve the administrator prompt. A Windows keyboard is registered for every user of the PC,
   so it needs one approval.
4. On the last page, **"Use MinuxKey as my default keyboard"** is ticked. Keep it ticked to stay
   on MinuxKey after a restart, after unlocking and after administrator prompts. It changes three
   Windows settings, and uninstalling puts back the ones it changed:
   - MinuxKey becomes the *default input method*;
   - **each app window keeps its own keyboard** (*Let me use a different input method for each
     app window*). Without it, Windows switches every app to English at the sign-in screen, the
     lock screen and administrator prompts. Choosing a keyboard (Win+Space) then changes only the
     current window; MinuxKey's own VI/EN mode still applies everywhere;
   - Windows' own **Ctrl+Shift keyboard switch is turned off**, so Ctrl+Shift switches
     MinuxKey's VI/EN instead.
5. Pick **MinuxKey** in the taskbar's input indicator (or press Win+Space) if it isn't already
   selected, and type.

If MinuxKey isn't listed: **Settings → Time & language → Language & region → Vietnamese → … →
Language options → Add a keyboard → MinuxKey**.

For IT and scripts: `MinuxKey-@VERSION@-setup.exe /VERYSILENT` installs without questions, with
the default-keyboard option on; add `/NODEFAULTKEYBOARD` to leave those Windows settings alone.

### Verify your download (optional)

- **Built from this repository's public source by its release workflow** (needs the GitHub CLI,
  `gh`): `gh attestation verify MinuxKey-@VERSION@-setup.exe --repo mrkhoa99/minuxkey` must end
  with a ✓ "Verification succeeded". This is the check that proves where the file came from.
- **Not damaged in transit:** in PowerShell, `(Get-FileHash MinuxKey-@VERSION@-setup.exe).Hash`
  must equal the first word of **MinuxKey-@VERSION@-setup.exe.sha256** (the comparison ignores
  upper and lower case).

### Use

- Type Telex (`tieesng vieetj` → `tiếng việt`) or VNI (`tie6ng1 vie65t` → `tiếng việt`). The word
  you're typing is underlined until it's finished; search boxes and suggestion lists may update
  only then.
- Press and release **Ctrl+Shift** (no other key), or left-click the **VI**/**EN** icon in the
  taskbar, to switch Vietnamese on and off.
- Right-click the icon to choose **Telex** or **VNI**, the tone style (new `hoà` or old `hòa`),
  **Restore English words** (on: `text` stays `text`), **Marks: free / strict** and where the
  tone goes when a word's vowels are split. They apply in every app and are remembered.
- If you unticked the default-keyboard option and Ctrl+Shift switches keyboards instead, turn off
  Windows' shortcut: Settings → Time & language → Typing → Advanced keyboard settings → Input
  language hot keys → *Between input languages* → Change Key Sequence → *Switch Keyboard Layout*:
  **Not Assigned**.

### Update

Run the newer installer. It replaces MinuxKey in place without asking you to close apps, and
keeps your settings. Apps you open afterwards use the new version; apps already open switch
after you restart them or sign in again.

### Uninstall

**Settings → Apps → Installed apps → MinuxKey → Uninstall**. It removes MinuxKey's files, its
keyboard, and the Windows settings the installer changed. A file still in use by an open app is
removed at the next restart. Your MinuxKey settings stay; to remove them too, in PowerShell:
`reg delete HKCU\Software\MinuxKey /f`.

### Privacy

The same as on macOS: MinuxKey never logs, stores or sends what you type and never connects to
the network. Windows turns input methods off in password fields, including the sign-in screen.
