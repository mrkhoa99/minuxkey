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
