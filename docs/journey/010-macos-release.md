# 010 — macOS release

**Branch:** `010-macos-release` · **Spec:** [specs/010-macos-release/spec.md](../../specs/010-macos-release/spec.md)

## Before the spec — reordering the roadmap (2026-12-02)

After 009 the next item was the Windows frontend. The maintainer chose to finish the Mac first:
a downloadable release, then Windows (now 011) and Linux (012). Asked what the Mac release
needs, they chose **one combined item**: the Settings window (so VNI and old style, until now
CLI-only, reach real apps) and a signed, notarized installer published from a tag. The other
settings (shortcut, restore switch, strict/free placement, underline, split-vowel tone target)
moved to 013. As agreed in 003, the reorder renumbered every reference in one commit (28 files).

## Step 1 — `/speckit-specify` (2026-12-02)

Looking at the 005 code first showed that MinuxKey **already has its own menu-bar icon** (the
VI/EN `NSStatusItem` added when macOS refused a second input mode), so the spec only adds a
"Settings…" item to it.

What Spec Kit produced: 4 stories (Settings window; download and install; update and uninstall;
publish from a tag), 16 requirements, 6 success criteria, **no clarifications** (scope and the
Apple Developer account were settled before the spec).

One constraint from the constitution shaped it: principle IV forbids network requests, so there
is **no automatic update check**; users update by downloading a newer release.

## Step 2 — `/speckit-plan` (2026-12-02)

Key decisions ([research.md](../../specs/010-macos-release/research.md)):
1. **No engine change.** The session keeps the `Config` its engine was built with and builds a
   new engine only when no word is in progress, so a change applies from the next word.
2. **Settings are two strings in `NSUserDefaults`** (`inputMethod` = `telex|vni`, `toneStyle` =
   `new|old`), next to 005's on/off mode, with the same names as the CLI options. Parsing lives
   in a pure `settings.rs` tested on every OS; a bad value falls back to the default.
3. **The installer goes into the user's own `~/Library/Input Methods`**, where the source build
   already lives: no admin password, and installing over the source build replaces it in place
   (005 found that replacing in place keeps MinuxKey enabled).
4. **Signing only happens in a tag-triggered workflow** whose secrets sit in a GitHub
   environment that only `v*` tags can use; pull requests never see them. Notarization uses an
   App Store Connect API key rather than an Apple ID password.
5. **One universal binary** (Apple silicon + Intel) joined with `lipo`.
6. **No new crates**; the window is built in code with `objc2-app-kit`.

What you need before tagging v0.1.0: a "Developer ID Application" and a "Developer ID Installer"
certificate (exported as .p12) and an App Store Connect API key, stored as six secrets in a
`release` environment (list in research R8).

## Step 3 — `/speckit-tasks` (2026-12-02)

[tasks.md](../../specs/010-macos-release/tasks.md): **13 tasks** (US1: 4, US2: 4, US3: 1, US4: 2,
polish: 2), within the 15-task budget, so the combined item didn't need splitting. Only the pure
Rust (`settings.rs`, the session's config switch) gets red-first unit tests; the window and the
installer are checked with new rows in the manual checklist and an unsigned package built
locally. Tagging v0.1.0 is the maintainer's step after merge.

## Step 4 — `/speckit-implement` (2026-12-02)

All 13 tasks done in five commits (settings; installer and uninstall; release workflow; docs).

**What implementation found:**
1. **VNI couldn't have worked on the Mac.** 005's key classifier sent only *letters* to the
   engine; digits ended the word. The session now sends letters and digits (`KeyInput::Char`)
   and lets the engine decide: in VNI a digit is a tone key, in Telex the engine ends the word
   and the session commits it, exactly as before. The test for this was written before the fix.
2. **The home-folder installer works as planned**: `installer -target CurrentUserHomeDirectory`
   needed no password, replaced the source build in place, kept the settings and stopped the
   running copy. Its receipt goes to `~/Library/Receipts`, so uninstalling needs
   `pkgutil --volume "$HOME" --forget …`, not plain `--forget`.
3. **A Unicode ellipsis broke a bash script**: in `"Building for $target…"` bash read `…` as part
   of the variable name (`target�: unbound variable`). Writing `${target}…` fixed it.
4. **`actionlint`** (which runs `shellcheck` on `run:` blocks) caught an unquoted `$( … )` in
   the keychain step; the list is now read into an array.
5. **Running the uninstall test removed the maintainer's working copy**, so MinuxKey was
   reinstalled from the package right after. Removing the bundle can drop MinuxKey from the
   enabled input sources (the 005 lesson), so it may need adding again once.

Not verified yet: the signed path (needs the certificates and API key) and the GUI Installer.
Both get checked on the first real tag, with the "Installer" rows of the manual checklist.

Rust concepts used:
- **`Cell<T>` for `Copy` values**: `get` returns a copy, `set` replaces the value; no reference
  into the cell ever exists, so it needs neither `RefCell`'s runtime borrow checks nor `unsafe`.
  Combined with `thread_local!` it holds the current settings for the main thread.
- **`match` on `Option<&str>` with string literals**: `Some("vni") => …, _ => …` parses a saved
  value and makes every unknown value fall back to the default; no error type is needed.
- **Struct update syntax on `Copy` structs**: `Settings { method, ..current.get() }` changes one
  field and copies the rest.
- **`define_class!` targets and `tag`**: one Objective-C action method serves both radio
  buttons of a group; each button's integer `tag` says which one was clicked.
- **`MainThreadOnly::mtm()`**: an object that can only exist on the main thread can hand out
  the `MainThreadMarker` proving it, so the menu action can open a window without `unsafe`.
- **`#[allow(deprecated, reason = …)]`**: `activateIgnoringOtherApps` is deprecated on macOS 14
  but its replacement doesn't exist on 13, our minimum.

macOS release concepts:
- **Developer ID + hardened runtime + secure timestamp** are what notarization requires;
  **stapling** attaches Apple's ticket to the file so Gatekeeper accepts it offline.
- **`pkgbuild` + `productbuild`**: the first makes a component package (files, install location,
  scripts), the second wraps it with the installer window, OS check and install domain.
- **GitHub environments**: secrets scoped to an environment whose rules allow only `v*` tags,
  so pull requests can't reach them.

## Review on the Mac (2026-12-02)

Trying the build turned up three things:
1. **iTerm draws its cursor at the start of the underlined word.** MinuxKey asks for the caret
   after the word (TextEdit and Terminal show it there), so it's iTerm's choice. Recorded under
   "Known macOS behavior"; a per-app "insert directly" option went into roadmap 013.
2. **MinuxKey's icon stayed in the menu bar with other input sources selected** (a 005 bug).
   The first fix followed `activateServer:`/`deactivateServer:`, and the maintainer found the
   icon then vanished whenever no text field had focus: those calls follow *focus*, not the
   input menu. The working fix asks macOS which source is selected, on start and whenever macOS
   announces a change (a distributed notification every process can observe). Lesson: pick the
   signal that means exactly what the UI shows.
3. **An installer can't add MinuxKey to Input Sources.** The maintainer removed MinuxKey, a
   small Swift script called `TISRegisterInputSource` + `TISEnableInputSource`: every call
   returned "success" and nothing changed. Even the "is enabled" property kept saying yes while
   it was removed, so macOS has to be checked on screen, not through that API. Lesson: a spike
   in a 20-line script answered in minutes what would have been a day of Rust FFI. Another: the
   spike toggled the real input sources of the maintainer's account and left MinuxKey listed
   but not enabled until a log out; such experiments belong in a separate user account.

More Rust concepts from the review:
- **FFI with `unsafe extern "C"`**: declaring C functions and constants (`TISCopyCurrentKeyboardInputSource`,
  `kTISPropertyBundleID`) with `#[link(name = "Carbon", kind = "framework")]`. Edition 2024
  requires the block itself to be marked `unsafe`, because Rust can't check the signatures.
- **Ownership across the C boundary**: Core Foundation's "Copy" rule (the caller owns the
  result and must `CFRelease` it) versus the "Get" rule (borrowed, don't release). In Rust the
  owned pointer is released exactly once, after the last borrow of its property.
- **Toll-free bridging**: a `CFStringRef` can be read as `&NSString`, because they are the same
  object in memory.

## After merge — a `.dmg` too (2026-12-02)

#12 was merged; the maintainer then asked for a `.dmg`. A drag-to-Applications image doesn't fit
an input method (it must go into each user's `~/Library/Input Methods`), so the disk image holds
the installer and a read-me, the pattern several input methods use. `package.sh` now
notarizes both files with one shell function, `notarize file`, instead of a copied block. Disk
images are signed with the *Application* certificate, packages with the *Installer* one. The
release offers both downloads. Because #12 was squash-merged, the branch was first reset to
`main` (its files were identical) so the follow-up PR shows only the new work.

## After merge — distributing safely (2026-12-02)

The maintainer asked how to distribute MinuxKey safely (research R17). Signing and notarization
answer "who made this, and did Apple scan it?". They don't answer "was it built from the public
source?". A GitHub **build attestation** does: the release workflow asks GitHub to sign a
statement linking each file's SHA-256 to the workflow and commit that built it, and anyone can
check it with `gh attestation verify`. Every action in the workflows is now pinned to a commit
SHA, because a tag like `@v4` can be moved to different code. A release job holding signing keys
should run only code that was reviewed.

The maintainer also asked about the Mac App Store. It doesn't fit an input method: store apps
must be sandboxed and installed in `/Applications`, while an input method lives in
`Input Methods` and is loaded by macOS's text-input system. Developer ID + notarization is
Apple's path for this kind of software.

**Rust concept: `Cargo.lock` and `--locked`.** `Cargo.toml` states which dependency versions
are *acceptable* (`objc2 = "0.6"` means any compatible 0.6.x). `Cargo.lock` records the exact
versions that were *chosen*, with a checksum of each. For an application (unlike a library) the
lock file is committed, so everyone builds the same code. `cargo build --locked` uses
`Cargo.lock` as it is and fails if it would need changing, instead of quietly picking newer
versions. Release builds then contain exactly the dependencies `cargo deny` checked.
