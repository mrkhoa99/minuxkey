#!/usr/bin/env bash
# Updates the MinuxKey cask in the Homebrew tap (https://github.com/mrkhoa99/homebrew-tap) to a
# published release: fills in the version and the .zip checksum, checks the cask with Homebrew,
# commits and pushes (spec: specs/011-homebrew-cask, contracts/release.md, research R10).
#
# Usage: scripts/release/update-tap.sh vX.Y.Z [TAP_DIR] [--sha256 HEX] [--no-online]
#   vX.Y.Z      a release that is already published, with MinuxKey-X.Y.Z.zip.sha256
#   TAP_DIR     a git checkout of the tap that can push (the release workflow checks it out with
#               HOMEBREW_TAP_TOKEN). Without it, the tap is cloned into a temporary folder with
#               your own `gh` login: the manual fallback when the workflow's tap step failed.
#   --sha256    use this checksum instead of downloading it (testing)
#   --no-online skip the checks that download the release (testing before a release exists)
# Running it again for the same release changes nothing ("tap already at X.Y.Z").
#
# Never run this with `set -x`.
set -euo pipefail

repo="mrkhoa99/minuxkey"
tap_repo="mrkhoa99/homebrew-tap"
# A temporary local tap used only for Homebrew's checks, removed at the end.
check_tap="minuxkey/release-check"

fail() {
    echo "update-tap.sh: $*" >&2
    exit 1
}
usage() {
    echo "usage: $0 vX.Y.Z [TAP_DIR] [--sha256 HEX] [--no-online]" >&2
    exit 2
}

tag="" tap_dir="" sha256="" online=true
while [[ $# -gt 0 ]]; do
    case "$1" in
        --sha256) [[ $# -ge 2 ]] || usage; sha256="$2"; shift 2 ;;
        --no-online) online=false; shift ;;
        -*) usage ;;
        *)
            if [[ -z "$tag" ]]; then tag="$1"
            elif [[ -z "$tap_dir" ]]; then tap_dir="$1"
            else usage
            fi
            shift ;;
    esac
done
[[ "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || usage
version="${tag#v}"
zip="MinuxKey-$version.zip"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# 1. The checksum of the published .zip: the first word of its .sha256 file.
if [[ -z "$sha256" ]]; then
    sha_line="$(gh release download "$tag" --repo "$repo" --pattern "$zip.sha256" --output -)" \
        || fail "release $tag has no $zip.sha256 (is the release published, with the .zip?)"
    sha256="${sha_line%% *}"
fi
[[ "$sha256" =~ ^[0-9a-f]{64}$ ]] || fail "not a SHA-256 checksum: $sha256"

# 2. The tap checkout: given, or cloned now with your `gh` login.
export HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_ANALYTICS=1
# `brew audit --online` calls the GitHub API, which allows only 60 anonymous requests an hour
# per IP address (shared by everyone on a CI runner). Give it your `gh` login when none is set.
if [[ -z "${HOMEBREW_GITHUB_API_TOKEN:-}" ]] && command -v gh > /dev/null; then
    HOMEBREW_GITHUB_API_TOKEN="$(gh auth token 2> /dev/null || true)"
    export HOMEBREW_GITHUB_API_TOKEN
fi
cleanup() {
    brew untrust --cask "$check_tap/minuxkey" > /dev/null 2>&1 || true
    brew untap "$check_tap" > /dev/null 2>&1 || true
    if [[ -n "${temp_dir:-}" ]]; then rm -rf "$temp_dir"; fi
}
trap cleanup EXIT
if [[ -z "$tap_dir" ]]; then
    temp_dir="$(mktemp -d)"
    tap_dir="$temp_dir/homebrew-tap"
    gh repo clone "$tap_repo" "$tap_dir" -- --quiet || fail "could not clone $tap_repo"
fi
git -C "$tap_dir" rev-parse --git-dir > /dev/null 2>&1 || fail "$tap_dir is not a git checkout"

# 3. Render the cask. Nothing to do if the tap already has exactly this cask.
cask="$tap_dir/Casks/minuxkey.rb"
mkdir -p "$tap_dir/Casks"
new_cask="$("$here/render-cask.sh" "$version" "$sha256")"
if [[ -f "$cask" ]] && [[ "$(cat "$cask")" == "$new_cask" ]]; then
    echo "tap already at $version"
    exit 0
fi
printf '%s\n' "$new_cask" > "$cask"

# 4. Commit locally, then let Homebrew check the cask as a user would get it. Homebrew taps a
#    local folder by cloning it, so the check needs the commit; nothing is pushed until it passes.
git -C "$tap_dir" add Casks/minuxkey.rb
git -C "$tap_dir" commit --quiet -m "minuxkey $version"
brew style "$cask" || fail "brew style found problems in the cask"
brew untap "$check_tap" > /dev/null 2>&1 || true
brew tap "$check_tap" "$tap_dir" > /dev/null || fail "could not tap $tap_dir for checking"
# Homebrew loads casks only from taps you trust (Homebrew 6+); trust just this one, for the check.
brew trust --cask "$check_tap/minuxkey" > /dev/null
audit_args=(--cask --strict)
if $online; then
    # `--online` adds the checks that need the network, such as whether the .zip URL works.
    audit_args+=(--online)
fi
brew audit "${audit_args[@]}" "$check_tap/minuxkey" || fail "brew audit found problems in the cask"

# 5. Publish.
git -C "$tap_dir" push --quiet origin HEAD || fail "git push to the tap failed"
echo "tap updated to $version"
