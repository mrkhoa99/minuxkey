# Contract: AppStream description, package changes and checks

## `crates/minuxkey-linux/data/minuxkey.metainfo.xml.in` (new)

The fields of data-model.md, with `@VERSION@` and `@DATE@` as the only placeholders. A comment
at the top says what the file is, who fills it in and that the ID must never change.

## `scripts/linux/package.sh` (changed)

1. Read the newest changelog entry's date from its signature line (`" -- Name <addr>  <RFC 2822
   date>"`) and convert it to `YYYY-MM-DD` (`date -d … +%F`); fail with a clear message if it
   can't be read.
2. Install the template, with `@VERSION@` and `@DATE@` filled in, as
   `/usr/share/metainfo/io.github.mrkhoa99.minuxkey.metainfo.xml` (mode 0644).
3. Install `docs/images/minuxkey-leaf.svg` as
   `/usr/share/icons/hicolor/scalable/apps/io.github.mrkhoa99.minuxkey.svg` (mode 0644).
4. Everything else as in 015 (both files land in `md5sums` and `Installed-Size` automatically).

## `scripts/linux/check-metainfo.sh` (new)

```text
scripts/linux/check-metainfo.sh <version>
```

Runs where the package is **installed** and `appstream` ≥ 1.0 is present (CI: an Ubuntu 26.04
container). Exit 0 when all checks pass; otherwise prints each failure and exits 1.

1. The description file and the icon file exist at their installed paths.
2. `appstreamcli validate --strict --no-net` on the description passes.
3. `appstreamcli refresh-cache --force`, then `appstreamcli dump io.github.mrkhoa99.minuxkey`
   shows: `type="inputmethod"`, name `MinuxKey`, the summary, `project_license` `MIT OR
   Apache-2.0`, the stock icon name, the homepage, and `release` `version="<version>"`.
4. `appstreamcli search Vietnamese` lists the ID.

## CI: `.github/workflows/ci.yml`, job `linux (package, …)` (changed)

- After "build the package": check that `dpkg-deb --contents` lists both new files (both
  architectures).
- New step "AppStream description": run the package in an `ubuntu:26.04` container: install
  the `.deb` and `appstream`, then `scripts/linux/check-metainfo.sh <version>` (both
  architectures; the ARM64 runner runs ARM64 containers).
- lintian, install/type/reinstall/remove and the 24.04/26.04/Debian 12 loop: unchanged.

## Release: `.github/workflows/release.yml`, job `linux` (changed)

Same "AppStream description" step after "build the package", before the upload: a package whose
description fails isn't published (015's all-or-nothing holds).

## Docs (changed)

- `docs/linux/release-notes.md`: next to "Potentially unsafe", say App Center also shows
  "License unknown" for a downloaded package (a limit of how it reads downloaded files); the
  license is MIT OR Apache-2.0.
- `docs/linux/manual-test.md`: correct the 015 Q2 note; add rows M1–M3 (quickstart).
- `ROADMAP.md`: 018's row says what it does and doesn't fix; 019 mentions the catalog.
- `docs/journey/018-appstream-metainfo.md`: new entry.
