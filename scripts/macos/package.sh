#!/usr/bin/env bash
# Builds the MinuxKey installer, target/MinuxKey-<version>.pkg, and a disk image holding it,
# target/MinuxKey-<version>.dmg (research R16). Prints the two paths last (.pkg, then .dmg).
# Contract: specs/010-macos-release/contracts/release.md · Decisions: research.md R5–R7
#
# Usage:
#   scripts/macos/package.sh --unsigned   layout test: ad hoc app, unsigned package, no notarization
#   scripts/macos/package.sh              release: Developer ID signatures, both files notarized
#                                         and stapled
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
dmg="$target_dir/MinuxKey-$version.dmg"
work="$target_dir/pkg-work"
rm -rf "$work" "$output" "$dmg"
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

# Sends `$1` to Apple's notary service, waits, and staples the ticket to it. Stapling attaches
# Apple's ticket to the file, so Gatekeeper accepts it offline.
notarize() {
    local file="$1" result="$work/notary.json"
    echo "Notarizing $(basename "$file") (this usually takes a few minutes)…" >&2
    xcrun notarytool submit "$file" \
        --key "$APPLE_API_KEY_PATH" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER_ID" \
        --wait --output-format json > "$result" || fail "notarytool submit failed for $file"
    local status
    status="$(plutil -extract status raw -o - "$result")"
    if [[ "$status" != "Accepted" ]]; then
        local submission
        submission="$(plutil -extract id raw -o - "$result")"
        echo "Notarization status: $status. Apple's log:" >&2
        xcrun notarytool log "$submission" \
            --key "$APPLE_API_KEY_PATH" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER_ID" >&2 || true
        fail "notarization of $file was not accepted"
    fi
    xcrun stapler staple "$file" >&2 || fail "stapler staple failed for $file"
    xcrun stapler validate "$file" >&2 || fail "the notarization ticket is not stapled to $file"
}

# 5. Notarize the package and verify it (signed builds only).
if $signed; then
    notarize "$output"
    pkgutil --check-signature "$output" >&2 || fail "the package signature does not verify"
    spctl --assess --type install -vv "$output" >&2 || fail "Gatekeeper rejects the package"
fi

# 6. The disk image: the (already notarized) package and a read-me, for people who expect to
#    download a .dmg. A drag-to-folder image can't work for an input method: it must go into
#    each user's own ~/Library/Input Methods (research R16).
echo "Building the disk image…" >&2
mkdir -p "$work/dmg"
cp "$output" "$work/dmg/Install MinuxKey.pkg"
sed "s/@VERSION@/$version/g" "$pkg_src/dmg/Read Me.txt" > "$work/dmg/Read Me.txt"
# UDZO: a compressed, read-only image, the usual format for downloads.
hdiutil create -volname "MinuxKey $version" -srcfolder "$work/dmg" \
    -fs HFS+ -format UDZO -ov "$dmg" >&2 || fail "hdiutil create failed"
if $signed; then
    # A disk image is signed with the *Application* identity (not the Installer one).
    codesign --force --timestamp --sign "$app_identity" \
        ${keychain_args[@]+"${keychain_args[@]}"} "$dmg" || fail "codesign of the disk image failed"
    notarize "$dmg"
    spctl --assess --type open --context context:primary-signature -vv "$dmg" >&2 \
        || fail "Gatekeeper rejects the disk image"
fi
hdiutil verify "$dmg" >&2 || fail "the disk image does not verify"

rm -rf "$work"
echo "$output"
echo "$dmg"
