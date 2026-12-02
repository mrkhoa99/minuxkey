#!/usr/bin/env bash
# Builds MinuxKey.app (not signed, not installed) and prints its path on the last line.
# Shared by install.sh (developers) and package.sh (releases), so both make the same app.
# Contract: specs/005-macos-input-method/contracts/bundle.md, specs/010-macos-release/contracts/release.md
#
# Usage: scripts/macos/build-app.sh [--universal]
#   --universal  one binary for Apple silicon and Intel (releases); default: this Mac only
# Progress goes to stderr, so `app="$(scripts/macos/build-app.sh | tail -1)"` gets the path.
set -euo pipefail

if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "MinuxKey's input method can only be built on macOS." >&2
    exit 1
fi

universal=false
case "${1:-}" in
    "") ;;
    --universal) universal=true ;;
    *) echo "usage: $0 [--universal]" >&2; exit 2 ;;
esac

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo"

# Where cargo puts build output: `target/` unless CARGO_TARGET_DIR or a cargo config says
# otherwise. `cargo metadata` reports the real directory.
target_dir="$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')"
app="$target_dir/MinuxKey.app"
bundle_src="crates/minuxkey-macos/bundle"
binary="$target_dir/release/minuxkey-macos"

if $universal; then
    targets=(aarch64-apple-darwin x86_64-apple-darwin)
    # `rustup target add` downloads the standard library for a target; a no-op when present.
    rustup target add "${targets[@]}" >&2
    for target in "${targets[@]}"; do
        echo "Building for ${target}…" >&2
        cargo build --release --locked -p minuxkey-macos --target "$target" >&2
    done
    # `lipo` joins the two single-architecture binaries into one "universal" binary.
    binary="$target_dir/universal/minuxkey-macos"
    mkdir -p "$(dirname "$binary")"
    lipo -create -output "$binary" \
        "$target_dir/aarch64-apple-darwin/release/minuxkey-macos" \
        "$target_dir/x86_64-apple-darwin/release/minuxkey-macos"
else
    echo "Building…" >&2
    cargo build --release --locked -p minuxkey-macos >&2
fi

# The version comes from the workspace Cargo.toml (`version = "x.y.z"` under [workspace.package]).
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"

echo "Assembling ${app} (version ${version})…" >&2
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$binary" "$app/Contents/MacOS/minuxkey-macos"
sed "s/@VERSION@/$version/g" "$bundle_src/Info.plist" > "$app/Contents/Info.plist"
cp -R "$bundle_src/Resources/." "$app/Contents/Resources/"

echo "$app"
