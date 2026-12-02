#!/usr/bin/env bash
# Builds the MinuxKey installer: target/MinuxKey-<version>.pkg, and prints its path last.
# Contract: specs/010-macos-release/contracts/release.md · Decisions: research.md R5–R7
#
# Usage:
#   scripts/macos/package.sh --unsigned   layout test: ad hoc app, unsigned package, no notarization
#   scripts/macos/package.sh              release: Developer ID signatures, notarized, stapled
#
# The signed build needs, in a keychain on the search list, a "Developer ID Application" and a
# "Developer ID Installer" identity, and in the environment:
#   APPLE_API_KEY_PATH   path to the App Store Connect API key (AuthKey_XXXX.p8)
#   APPLE_API_KEY_ID     its key ID
#   APPLE_API_ISSUER_ID  its issuer ID
# Optional: APP_IDENTITY / INSTALLER_IDENTITY (default "Developer ID Application" /
# "Developer ID Installer"), SIGNING_KEYCHAIN (a keychain path, used by CI).
#
# Never run this with `set -x`: the environment holds credentials.
set -euo pipefail

if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "The MinuxKey installer can only be built on macOS." >&2
    exit 1
fi

signed=true
case "${1:-}" in
    "") ;;
    --unsigned) signed=false ;;
    *) echo "usage: $0 [--unsigned]" >&2; exit 2 ;;
esac

# Stops with a message naming the step that failed.
fail() {
    echo "package.sh: $*" >&2
    exit 1
}

if $signed; then
    # `${!name:-}` reads the variable whose *name* is in `name` (bash indirection).
    for name in APPLE_API_KEY_PATH APPLE_API_KEY_ID APPLE_API_ISSUER_ID; do
        [[ -n "${!name:-}" ]] || fail "missing $name (needed for notarization; see the header)"
    done
    [[ -f "$APPLE_API_KEY_PATH" ]] || fail "APPLE_API_KEY_PATH is not a file"
fi
app_identity="${APP_IDENTITY:-Developer ID Application}"
installer_identity="${INSTALLER_IDENTITY:-Developer ID Installer}"
keychain_args=()
if [[ -n "${SIGNING_KEYCHAIN:-}" ]]; then
    keychain_args=(--keychain "$SIGNING_KEYCHAIN")
fi

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo"
pkg_src="crates/minuxkey-macos/pkg"
identifier="io.github.mrkhoa99.inputmethod.MinuxKey"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"

# 1. The universal app (Apple silicon + Intel).
app="$(scripts/macos/build-app.sh --universal | tail -1)"
target_dir="$(dirname "$app")"
output="$target_dir/MinuxKey-$version.pkg"
work="$target_dir/pkg-work"
rm -rf "$work" "$output"
mkdir -p "$work/root"

# 2. Sign the app. Notarization needs the hardened runtime (`--options runtime`) and a secure
#    timestamp; the input method needs no entitlements.
echo "Signing the app…" >&2
if $signed; then
    codesign --force --options runtime --timestamp --sign "$app_identity" \
        ${keychain_args[@]+"${keychain_args[@]}"} "$app" || fail "codesign of the app failed"
else
    codesign --force --sign - "$app" || fail "ad hoc codesign failed"
fi
codesign --verify --strict --deep "$app" || fail "the app's signature does not verify"

# 3. The component package: MinuxKey.app with its install location and postinstall script.
ditto "$app" "$work/root/MinuxKey.app"
pkgbuild --analyze --root "$work/root" "$work/component.plist" >&2
# Not relocatable: otherwise Installer may "update" a copy of MinuxKey.app it finds elsewhere
# (such as target/MinuxKey.app on a developer's Mac) instead of installing to Input Methods.
plutil -replace 0.BundleIsRelocatable -bool NO "$work/component.plist"
# With the home-folder domain (distribution.xml), "/Library/Input Methods" is placed under the
# user's home: ~/Library/Input Methods.
pkgbuild --root "$work/root" \
    --component-plist "$work/component.plist" \
    --install-location "/Library/Input Methods" \
    --scripts "$pkg_src/scripts" \
    --identifier "$identifier" \
    --version "$version" \
    "$work/MinuxKey-component.pkg" >&2 || fail "pkgbuild failed"

# 4. The product package: the installer window (welcome, conclusion), OS and domain rules.
sed "s/@VERSION@/$version/g" "$pkg_src/distribution.xml" > "$work/distribution.xml"
product_args=(--distribution "$work/distribution.xml"
    --resources "$pkg_src/resources"
    --package-path "$work")
if $signed; then
    product_args+=(--sign "$installer_identity" ${keychain_args[@]+"${keychain_args[@]}"})
fi
productbuild "${product_args[@]}" "$output" >&2 || fail "productbuild failed"

# 5. Notarize, staple, verify (signed builds only).
if $signed; then
    echo "Notarizing (this usually takes a few minutes)…" >&2
    result="$work/notary.json"
    xcrun notarytool submit "$output" \
        --key "$APPLE_API_KEY_PATH" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER_ID" \
        --wait --output-format json > "$result" || fail "notarytool submit failed"
    status="$(plutil -extract status raw -o - "$result")"
    if [[ "$status" != "Accepted" ]]; then
        submission="$(plutil -extract id raw -o - "$result")"
        echo "Notarization status: $status. Apple's log:" >&2
        xcrun notarytool log "$submission" \
            --key "$APPLE_API_KEY_PATH" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER_ID" >&2 || true
        fail "notarization was not accepted"
    fi
    # Stapling attaches Apple's ticket to the file, so Gatekeeper accepts it offline.
    xcrun stapler staple "$output" >&2 || fail "stapler staple failed"
    pkgutil --check-signature "$output" >&2 || fail "the package signature does not verify"
    spctl --assess --type install -vv "$output" >&2 || fail "Gatekeeper rejects the package"
    xcrun stapler validate "$output" >&2 || fail "the notarization ticket is not stapled"
fi

rm -rf "$work"
echo "$output"
