#!/usr/bin/env bash
# Builds MinuxKey.app and installs it for the current user (no sudo).
# Contract: specs/005-macos-input-method/contracts/bundle.md
#
# Usage: scripts/macos/install.sh   (from anywhere inside the repository)
set -euo pipefail

if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "MinuxKey's input method can only be installed on macOS." >&2
    exit 1
fi

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo"

dest_dir="$HOME/Library/Input Methods"
dest="$dest_dir/MinuxKey.app"
# Where cargo puts build output: `target/` unless CARGO_TARGET_DIR or a cargo config says
# otherwise. `cargo metadata` reports the real directory.
target_dir="$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')"
app="$target_dir/MinuxKey.app"
bundle_src="crates/minuxkey-macos/bundle"

echo "Building…"
cargo build --release -p minuxkey-macos

# The version comes from the workspace Cargo.toml (`version = "x.y.z"` under [workspace.package]).
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"

echo "Assembling $app (version $version)…"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$target_dir/release/minuxkey-macos" "$app/Contents/MacOS/"
sed "s/@VERSION@/$version/g" "$bundle_src/Info.plist" > "$app/Contents/Info.plist"
cp -R "$bundle_src/Resources/." "$app/Contents/Resources/"

# Ad hoc signature ("-"): enough for a locally built app. A Developer ID signature and
# notarization belong to the "Packaging & installers" roadmap item.
codesign --force --sign - "$app"

updating=false
[[ -d "$dest" ]] && updating=true

# Stop a running copy so the new binary is used next time macOS starts the input method.
pkill -x minuxkey-macos || true

mkdir -p "$dest_dir"
# Update in place: deleting and recopying the bundle can make macOS drop MinuxKey from its saved
# list of enabled input sources (it then falls back to another source later). `rsync --delete`
# replaces the files inside the existing MinuxKey.app and removes ones that no longer exist.
rsync -a --delete "$app/" "$dest/"
echo "Installed $dest"

if $updating; then
    echo "Updated. Switch to another input source and back to MinuxKey to start the new version."
    echo "If the input menu shows old names, run: killall TextInputMenuAgent (it restarts by itself)."
else
    cat <<'EOF'

Next step (first install only):
  System Settings → Keyboard → Text Input → Input Sources → Edit… → +
  → Vietnamese → MinuxKey → Add.
Then pick "MinuxKey" in the input menu. Press Control+Shift to switch Vietnamese on/off.
If MinuxKey isn't listed yet, log out and in once.
EOF
fi
