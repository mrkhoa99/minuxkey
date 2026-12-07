#!/usr/bin/env bash
# Builds MinuxKey's Debian package for this machine (specs/015-linux-package/contracts/package.md).
#
#   scripts/linux/package.sh        build target/minuxkey_<version>_<arch>.deb and print its path
#
# Runs on Debian/Ubuntu (x86_64 or ARM64). Needs cargo, dpkg-deb, dpkg-shlibdeps (package
# dpkg-dev) and gzip. Build it on the oldest supported system (Ubuntu 22.04): a program built
# against an older glibc runs on newer ones, not the reverse (research R2).
#
# A .deb is an archive of the files exactly as they will sit under / plus a DEBIAN/control file
# describing the package: the program, IBus's component file, the AppStream description and its
# icon (spec 018), copyright and changelog. This script lays those files out in a temporary folder ("staging
# root") and lets dpkg-deb pack it. No install scripts: IBus finds the new input method by
# itself at the next log-in (research R5).
set -euo pipefail

# Files and folders created below get the usual modes (0644 / 0755) whatever the caller's umask.
umask 022

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
readonly data="$repo_root/crates/minuxkey-linux/data"
readonly program_path=/usr/libexec/ibus-engine-minuxkey

die() {
  echo "error: $*" >&2
  exit 1
}

need() {
  command -v "$1" >/dev/null 2>&1 || die "$1 not found. $2"
}

need cargo "Install Rust from https://rustup.rs"
need dpkg-deb "Run this on Debian or Ubuntu."
need dpkg-shlibdeps "Install it with: sudo apt install dpkg-dev"
need gzip "Install it with: sudo apt install gzip"
need strip "Install it with: sudo apt install binutils"
need md5sum "Install it with: sudo apt install coreutils"

# The version: the first `version = "…"` line of Cargo.toml (as scripts/release/check-version.sh
# reads it). The newest changelog entry must name the same version, so every package's changelog
# mentions its own release.
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$repo_root/Cargo.toml" | head -1)"
[[ -n $version ]] || die "could not read the version from Cargo.toml"
changelog_version="$(sed -n '1s/^minuxkey (\([^)]*\)).*/\1/p' "$data/changelog")"
[[ $changelog_version == "$version" ]] ||
  die "the newest entry of $data/changelog is ${changelog_version:-missing}, Cargo.toml says $version: add an entry for $version"
# The maintainer, from the changelog's signature line (" -- Name <address>  date").
maintainer="$(sed -n 's/^ -- \(.*>\)  .*/\1/p' "$data/changelog" | head -1)"
[[ -n $maintainer ]] || die "could not read the maintainer from $data/changelog"
# The release date for the AppStream description (spec 018, research R4): the date on that same
# signature line, as YYYY-MM-DD. From the changelog, not today's date, so building the same tag
# twice gives the same file. Only the day as written ("Mon, 07 Dec 2026 13:57:55 +0700" →
# "07 Dec 2026"): converting the whole time would shift it by the build machine's time zone.
changelog_day="$(sed -n 's/^ -- .*>  [A-Za-z]*, *\([0-9]* [A-Za-z]* [0-9]*\) .*/\1/p' "$data/changelog" | head -1)"
# (Checked for empty first: `date -d ""` happily prints today.)
[[ -n $changelog_day ]] || die "could not read the date of the newest entry in $data/changelog"
release_date="$(date -d "$changelog_day" +%F 2>/dev/null)" ||
  die "could not read the date of the newest entry in $data/changelog (got '${changelog_day}')"
# Debian's name for this machine's architecture: amd64 (x86_64) or arm64.
arch="$(dpkg --print-architecture)"

echo "Building MinuxKey $version (release)..." >&2
cargo build --release --locked -p minuxkey-linux --manifest-path "$repo_root/Cargo.toml" >&2
built="${CARGO_TARGET_DIR:-$repo_root/target}/release/ibus-engine-minuxkey"
[[ -x $built ]] || die "build output not found at $built"

# Global, not `local`: the EXIT trap runs after the script's last line (as in dev-install.sh).
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
# debian/minuxkey: where Debian's own tools expect a package's staging root (dpkg-shlibdeps
# below warns otherwise).
root="$work/debian/minuxkey"

# 1. The files, at their installed paths (data-model.md).
# The program, stripped of symbols and of the compiler's notes, as Debian's own packages are:
# smaller, and what lintian expects.
install -D -m 0755 "$built" "$root$program_path"
strip --strip-unneeded --remove-section=.comment --remove-section=.note "$root$program_path"
# IBus's component file: 014's template, pointing at the installed program.
install -d "$root/usr/share/ibus/component"
sed -e "s|@EXEC@|$program_path|" -e "s|@VERSION@|$version|" \
  "$data/minuxkey.xml.in" >"$root/usr/share/ibus/component/minuxkey.xml"
# The AppStream description (spec 018): one XML file, named after MinuxKey's permanent ID, that
# software catalogs collect so App Center, GNOME Software and appstreamcli know the installed
# MinuxKey by its name, summary, license and icon. Filled the same way as IBus's component.
install -d "$root/usr/share/metainfo"
sed -e "s|@VERSION@|$version|" -e "s|@DATE@|$release_date|" \
  "$data/minuxkey.metainfo.xml.in" >"$root/usr/share/metainfo/io.github.mrkhoa99.minuxkey.metainfo.xml"
# Its icon: the leaf from docs/images, in the system icon theme under the name the description
# gives. No install script needed: the icon theme's own package refreshes its cache by itself
# when files appear in this folder (a dpkg "trigger", research R7).
install -D -m 0644 "$repo_root/docs/images/minuxkey-leaf.svg" \
  "$root/usr/share/icons/hicolor/scalable/apps/io.github.mrkhoa99.minuxkey.svg"
# Debian Policy: every package carries its copyright file and a compressed changelog
# (`-n`: no timestamp or name inside the .gz, so the same input gives the same bytes).
install -D -m 0644 "$data/copyright" "$root/usr/share/doc/minuxkey/copyright"
gzip -9n <"$data/changelog" >"$root/usr/share/doc/minuxkey/changelog.gz"
# The lintian tags this package accepts on purpose, where lintian looks for them.
install -D -m 0644 "$data/lintian-overrides" "$root/usr/share/lintian/overrides/minuxkey"

# Installed-Size (KiB) counts the files only, so measure before DEBIAN/ exists.
installed_size="$(du -sk "$root" | cut -f1)"
mkdir -m 0755 "$root/DEBIAN"

# 2. Dependencies (research R3). dpkg-shlibdeps reads which shared libraries the program uses and
# the oldest versions that provide every symbol it needs. It insists on running next to a
# debian/control file, so give it a minimal one; it finds the staging root by its DEBIAN/ folder.
printf 'Source: minuxkey\n\nPackage: minuxkey\nArchitecture: any\n' >"$work/debian/control"
lib_depends="$(cd "$work" && dpkg-shlibdeps -O "debian/minuxkey$program_path" |
  sed -n 's/^shlibs:Depends=//p')"
[[ -n $lib_depends ]] || die "dpkg-shlibdeps found no library dependencies"
# IBus 1.5.26: Ubuntu 22.04's, the oldest MinuxKey is tested with.
depends="$lib_depends, ibus (>= 1.5.26)"

# 3. The control files. md5sums lists each file's checksum, so `dpkg --verify minuxkey` can tell
# whether an installed file was changed. In control, the Description's first line is the short
# summary; the indented lines below it are the long one.
(cd "$root" && find usr -type f -print0 | sort -z | xargs -0 md5sum) >"$root/DEBIAN/md5sums"
cat >"$root/DEBIAN/control" <<EOF
Package: minuxkey
Version: $version
Architecture: $arch
Maintainer: $maintainer
Installed-Size: $installed_size
Depends: $depends
Section: utils
Priority: optional
Homepage: https://github.com/mrkhoa99/minuxkey
Description: Vietnamese input method (Telex and VNI) for IBus
 MinuxKey lets you type Vietnamese with the Telex or VNI method in any
 application that uses IBus, such as on the GNOME desktop. Ctrl+Shift
 switches between Vietnamese and English. It never logs, stores or sends
 what you type, and never connects to the network.
EOF

# 4. Pack it. `--root-owner-group`: every file owned by root, without needing fakeroot.
# `-Zxz`: Ubuntu's dpkg-deb compresses with zstd by default, which older dpkg versions can't
# read; xz works everywhere.
mkdir -p "$repo_root/target"
deb="$repo_root/target/minuxkey_${version}_${arch}.deb"
dpkg-deb -Zxz --build --root-owner-group "$root" "$deb" >&2
echo "$deb"
