# 018 — AppStream description for the Linux package

Spec: [specs/018-appstream-metainfo](../../specs/018-appstream-metainfo/spec.md)

## Step 1: specify (2026-12-07)

- **`/speckit-specify`** from the roadmap row written after 015's device test: App Center opened
  the downloaded `.deb` as "minuxkey", "License unknown", with a generic icon. Two stories: App
  Center shows MinuxKey properly (P1), CI catches a broken description (P2). No questions.

## Step 2: plan, and a finding that narrowed the feature (2026-12-07)

- **Checked first how App Center reads a downloaded `.deb`**, in its source
  (`ubuntu/app-center`, `lib/deb/local_deb_model.dart`, `local_deb_page.dart`) and PackageKit's
  (`backends/apt/apt-job.cpp`). The page for a downloaded file is built only from PackageKit's
  details of that file, and PackageKit's apt backend writes the license as the literal
  `"unknown"` for every package. It never opens a file inside the package. So **the roadmap's
  demo was impossible**: no description file can change that page. 015's manual-test note ("it
  reads AppStream metainfo, which the package doesn't ship") was wrong, and is corrected.
- AppStream *is* what App Center uses for packages it knows from the system's catalog: installed
  ones, and ones from a repository. The options were narrowing 018 to that, merging it into 019
  (APT repository), or dropping it. The maintainer chose **narrow 018**: ship the description
  and icon now (visible once installed, and the input 019's repository catalog will be built
  from), and say in the release notes that the download page keeps "License unknown".
- **Tried a draft in containers before planning** (Ubuntu 26.04, AppStream 1.1.2, and 22.04,
  AppStream 0.15.2):
  - `appstreamcli validate --strict --no-net` on 26.04: no issue, even with `--pedantic`;
  - with the file and icon copied in place, `appstreamcli refresh-cache --force` and
    `appstreamcli get io.github.mrkhoa99.minuxkey` returned MinuxKey on both systems, and
    `appstreamcli search Vietnamese` found it;
  - 22.04's `appstreamcli` has no `--strict` and predates the `<developer>` tag, so CI validates
    in a 26.04 container (what App Center runs on);
  - **a file without a license still validates**: the input-method kind doesn't require one. So
    a small script checks the fields that matter (license, version, icon) in the catalog entry
    itself; a missing summary does fail the validator.
- **`/speckit-tasks`**: 9 tasks.

## Step 3: implement (2026-12-07)

- **T001** the template `crates/minuxkey-linux/data/minuxkey.metainfo.xml.in`, next to IBus's
  `minuxkey.xml.in` and filled the same way. One trap: an XML comment may not contain two
  hyphens in a row, so the comment says "validate strict mode" rather than the option's name.
- **T002 `package.sh`** installs the filled description and the icon. The release date comes
  from the newest changelog entry (015 already ties that entry to the workspace version), and
  only its day is used: converting "13:57:55 +0700" with `date` would give the previous day on a
  build machine in UTC for an entry signed early in the morning. `date -d ""` prints *today*
  without complaint, so an unreadable date is caught before it gets there.
- **T003 `scripts/linux/check-metainfo.sh`**: validate, rebuild the catalog, compare its entry
  line by line, search for "Vietnamese".
- **T004** release notes ("License unknown" explained next to "Potentially unsafe") and the
  manual test (015's note corrected; rows M1–M3).
- **T005/T006** CI and release: the package must list both files; then, in an Ubuntu 26.04
  container, install it with `appstream` and run the check script. In the release workflow the
  step runs before the upload, so a release can't ship a broken description.
- **Checked locally** (OrbStack, ARM64): the package built in Ubuntu 22.04 lists both files
  (0644), the filled description says `version="0.3.0" date="2026-12-07"`, and lintian reports
  no error or warning (only the `hardening-no-fortify-functions` note 015 already had). In
  Ubuntu 26.04, `check-metainfo.sh 0.3.0` passes. shellcheck and actionlint are clean.
- **T007, broken on purpose** (then restored, byte-for-byte):
  - without `<project_license>`: the validator says "Validation was successful", and the script
    fails with `error: the catalog entry lacks: <project_license>MIT OR Apache-2.0</project_license>`,
    which is why the script compares the catalog entry and doesn't trust the validator alone;
  - without `<summary>`: the validator fails (`E: … component-summary-missing`), and so does the
    catalog comparison: 2 checks failed.

## Step 4: device test (2026-12-08)

- On the Ubuntu 26.04 VM, with a package built from the 020 branch: `appstreamcli get --details`
  shows the full description (M1), and opening the `.deb` in App Center shows the expected
  "Potentially unsafe" and "License unknown" (M3).
- App Center's search doesn't find the installed MinuxKey (M2, best effort), with the Snap or
  the Debian packages filter: it searches the repositories' catalogs, not descriptions installed
  from a file. Added to 019's roadmap row: the APT repository's catalog is what makes it
  searchable.

## Concepts: AppStream, for newcomers

- **AppStream** is the freedesktop.org standard software centers use to describe software: one
  small XML file per component (an app, a font, an input method, …), installed in
  `/usr/share/metainfo/`. Its tags give the name, a one-line summary, a description, licenses,
  the developer, links, keywords, an icon and releases.
- **The catalog.** Software centers don't read those files one by one: AppStream collects them
  into a catalog (a cache), along with catalogs that package repositories publish (Debian calls
  that format DEP-11). `appstreamcli refresh-cache` rebuilds it; `get`, `search` and `dump` query
  it, the same data App Center and GNOME Software search.
- **Component IDs** are reverse domain names the project controls (`io.github.mrkhoa99.minuxkey`
  for a project at github.com/mrkhoa99) and never change: catalogs, software centers and later
  versions all key on them. The file and the icon are named after it.
- **Installed vs. repository.** An installed package's description reaches the catalog from
  `/usr/share/metainfo`. A package *not yet installed* can only be described by a repository's
  catalog, which is why a downloaded `.deb` gets PackageKit's bare details and 019 (an APT
  repository with a catalog) is the real fix for the download page.
- **Stock icons** are looked up by name in the icon theme (`/usr/share/icons/hicolor/…`). The
  theme's cache is refreshed by a dpkg *trigger* of the icon theme package whenever a package
  adds files there, so ours needs no install script.

No new Rust in this feature: the engine and the Linux crate's code are unchanged.
