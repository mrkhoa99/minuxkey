# Research: AppStream Description for the Linux Package

Sources: the App Center source (`ubuntu/app-center`, `packages/app_center/lib/deb/` and
`lib/appstream/`), PackageKit's apt backend (`PackageKit/PackageKit`, `backends/apt/`), the
AppStream specification (input method components, generic tags), and checks run in Ubuntu 26.04
(AppStream 1.1.2) and 22.04 (AppStream 0.15.2) containers on 2026-12-07 with a draft of the
file (below). Items marked **verify** are confirmed during implementation or on the device.

## R1. What App Center shows for a downloaded `.deb`, and why a package can't change it

- **Finding**: App Center's page for a local file (`lib/deb/local_deb_page.dart`,
  `local_deb_model.dart`) is built only from PackageKit's `GetDetailsLocal`; it never looks at
  AppStream. PackageKit's apt backend fills those details with the license hard-coded as
  `"unknown"` (`backends/apt/apt-job.cpp`, `emitPackageDetail`), the summary and description
  from the package's `Description` field and the link from `Homepage`. Its `.deb` reader
  (`deb-file.cpp`) reads only `Package`, `Version` and `Architecture` and the file list, not any
  file inside. So the download page keeps "License unknown", and most likely the lowercase name
  and generic icon, whatever the package contains (the title bar's source was not read).
- **Where AppStream is used**: App Center's pages for packages it knows from the system's
  AppStream catalog (`deb_details_backend.dart`: name, summary, description, developer,
  `project_license`, icon by component ID) and its search (`appstream_service.dart`, an
  AppStream pool loaded at start). Packages from a repository are described there through the
  repository's catalog (019); installed packages through their own metainfo files (R5).
- **Decision**: narrow the feature (spec Clarifications): ship the description and icon, prove
  the installed catalog entry, and say in the release notes that the download page's "License
  unknown" is a PackageKit limit. 015's manual-test note ("it reads AppStream metainfo, which the
  package doesn't ship") is corrected.
- **Alternatives**: merge into 019 (repository + catalog; fixes the download-to-install path for
  real, but a much bigger feature); drop it (loses 019's groundwork and the installed listing).

## R2. Component ID and file names

- **Decision**: ID `io.github.mrkhoa99.minuxkey`; file
  `/usr/share/metainfo/io.github.mrkhoa99.minuxkey.metainfo.xml`; icon
  `/usr/share/icons/hicolor/scalable/apps/io.github.mrkhoa99.minuxkey.svg`, referred to as a
  stock icon of the same name.
- **Rationale**: AppStream IDs are reverse-DNS names of a domain the project controls; the
  project lives at `github.com/mrkhoa99`, whose conventional domain is `mrkhoa99.github.io`.
  Naming the file and the icon after the ID is the AppStream and icon-theme convention and
  avoids clashing with any other "minuxkey" file. The ID is permanent: software centers and
  019's catalog key on it.
- **Alternatives**: `com.github.mrkhoa99.minuxkey` (older convention, discouraged since
  `github.com` isn't the project's domain); `org.freedesktop.IBus.MinuxKey` (IBus's component
  name, but not a domain the project controls).

## R3. What goes in the description

- **Decision** (validated, see R6): `type="inputmethod"`; `metadata_license` `MIT`;
  `project_license` `MIT OR Apache-2.0`; `name`; `summary` "Vietnamese input method: Telex and
  VNI"; a three-paragraph `description` (what it is and where it works; privacy; the step after
  installing); `developer` with an ID and name; stock `icon`; `url` homepage and bugtracker;
  `keywords` (Vietnamese, Telex, VNI, IBus, tiếng Việt); one `release` (version and date).
- **Rationale**: the input method kind requires ID, name, summary and metadata license, and
  recommends a homepage; the rest is what App Center reads from a catalog entry (R1). The
  metadata license must be one of AppStream's permissive licenses; `MIT` is one, and one of the
  project's own two. No screenshots (an input method has no window); no `<languages>` (that tag
  lists the program's translations, and MinuxKey's menus are English only); no `<provides>`
  (optional for input methods, nothing public to declare).
- **Alternatives**: `<developer_name>` (deprecated since AppStream 1.0, a warning there);
  `metadata_license` `FSFAP` (also fine, but a license the project doesn't otherwise use).

## R4. One source for the version and date

- **Decision**: a template `crates/minuxkey-linux/data/minuxkey.metainfo.xml.in` with
  `@VERSION@` and `@DATE@`, filled by `scripts/linux/package.sh`: the version it already reads
  from `Cargo.toml` and checks against the changelog, and the date of that changelog entry
  (its signature line), as `YYYY-MM-DD`.
- **Rationale**: 015 already makes the newest changelog entry name the workspace version, so
  the date that goes with it is always there; nothing new to keep in sync by hand (spec FR-004).
  This is the same approach as IBus's `minuxkey.xml.in`.
- **Alternatives**: a list of every release (more to maintain, nothing shown for an input
  method); the build date (changes on every build, so the same tag would give different files).

## R5. The installed catalog entry (the demo)

- **Check (2026-12-07)**: with the draft file and icon copied into place, `appstreamcli
  refresh-cache --force` then `appstreamcli get io.github.mrkhoa99.minuxkey` returns
  "MinuxKey [inputmethod]", the summary, homepage and icon on both Ubuntu 26.04 and 22.04;
  `--details` adds developer and license; `appstreamcli search Vietnamese` (and `Telex`) finds
  it. The entry's internal ID is `system/package/os/…`: AppStream loads installed metainfo
  files into the system catalog by default.
- **Decision**: CI installs the package in an Ubuntu 26.04 container with `appstream` and checks
  the entry with `appstreamcli dump` (name, summary, license, icon, homepage, release version
  equal to the package version).
- **verify** on the VM: App Center or GNOME Software, reopened after the install, finds the
  installed MinuxKey (spec SC-005, best effort). App Center's AppStream pool is loaded when it
  starts and not reloaded, so it must be reopened.

## R6. Validation in CI

- **Check (2026-12-07)**: `appstreamcli validate --strict --no-net` on the draft: AppStream
  1.1.2 (Ubuntu 26.04) reports no issue, also with `--pedantic`. AppStream 0.15.2 (Ubuntu
  22.04, where the package is built) has no `--strict` option and predates the `<developer>`
  tag. A file without a summary fails (`component-summary-missing`, exit 3); a file **without a
  license passes**, because the input method kind doesn't require one.
- **Decision**: validate with Ubuntu 26.04's `appstreamcli` (the system App Center runs on), in
  a container started from the 22.04 build runner, with `--strict --no-net` (warnings fail;
  `--no-net`: no network checks of the URLs, so CI doesn't depend on GitHub's pages). A small
  script also checks the fields the validator doesn't (license, version, icon), so the
  deliberately broken file of SC-003 is caught.
- **Alternatives**: validate on 22.04 (old rules; would need the deprecated tags); `--pedantic`
  as a failure (hints only, which may change with new AppStream releases and break CI for no
  user-visible reason); `--no-net` off (link checks are slow and flaky in CI).

## R7. Lintian and the package checks

- **Decision**: no change to `lintian-overrides` expected. lintian checks AppStream files in
  `/usr/share/metainfo` (well-formed XML) and icons in `hicolor`; **verify** in CI (`--fail-on
  error`, warnings displayed). The icon theme's cache is refreshed by `hicolor-icon-theme`'s
  dpkg trigger where that package is installed, so the package needs no install script and no
  new dependency (015's "no maintainer scripts" stays).
- 015's removal check compares the package's own file list with what is left, so the two new
  files are covered automatically.

## R8. Privacy and constitution

- The description and icon are static data. No code change in any crate; no network; nothing
  about typed text. `--no-net` keeps CI's validation offline as well.
- No Rust in this feature; the journey entry explains AppStream and how software centers find
  packages instead.
