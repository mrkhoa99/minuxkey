---
description: "Task list for feature 015 — Linux package and release (.deb)"
---

# Tasks: Linux Package and Release (`.deb`)

**Input**: Design documents from `specs/015-linux-package/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/package.md](contracts/package.md),
[contracts/release.md](contracts/release.md), [quickstart.md](quickstart.md)

**Tests**: no engine behavior changes, so no new Rust tests (constitution II applies to
`minuxkey-core`, which is untouched). The package is tested end to end: CI builds it, runs
lintian, installs it, types into it through a real ibus-daemon (`ibus-smoke-test.sh
--installed`) and removes it, on every supported release (contracts/package.md "Checks").
Every script stays shellcheck-clean. All earlier tests keep passing.

**Organization**: grouped by user story. Budget ≤ 15 tasks (this list: 13).

**Checking locally**: OrbStack/Docker on the Mac: `ubuntu:22.04`, `ubuntu:24.04`,
`ubuntu:26.04`, `debian:12` containers (quickstart "Automated").

**Maintainer steps (not agent tasks)**: quickstart Q1–Q10 on the Ubuntu 26.04 VM (T012); tag
v0.3.0 after merging (US3 independent test).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: US1 install and type, US2 update and uninstall, US3 release

---

## Phase 1: Setup

- [X] T001 [P] Add the Debian data files in `crates/minuxkey-linux/data/`:
  - `copyright`: Debian machine-readable format (`Format:` URL of copyright-format 1.0,
    `Upstream-Name: MinuxKey`, `Source:` GitHub page; `Files: *`,
    `Copyright: 2026 Khoa Dinh Truong`, `License: MIT or Apache-2.0`), then a `License: MIT`
    paragraph and a `License: Apache-2.0` paragraph with the texts from `LICENSE-MIT` /
    `LICENSE-APACHE` (check the repository's actual license file names), indented as the format
    requires (a lone `.` for blank lines);
  - `changelog`: Debian changelog format, one entry
    `minuxkey (0.2.0) unstable; urgency=medium` / `  * See the GitHub release v0.2.0.` /
    ` -- Khoa Dinh Truong <6185767+mrkhoa99@users.noreply.github.com>  <RFC 2822 date>`
    (version matches `Cargo.toml` now; T013 adds 0.3.0);
  - `lintian-overrides`: start empty with a header comment ("each line: a tag accepted on
    purpose, and why"); filled in T004.

---

## Phase 2: Foundational

- [X] T002 Write `scripts/linux/package.sh` (contracts/package.md, research R1–R4):
  - header comment (what it builds, usage, needs), `set -euo pipefail`, a `need` helper naming
    missing tools (`cargo`, `dpkg-deb`, `dpkg-shlibdeps`, `gzip`), `die` helper;
  - version from the first `version = "…"` line of `Cargo.toml` (same `sed` as
    `scripts/release/check-version.sh`); fail if the newest `data/changelog` entry's version
    differs; arch from `dpkg --print-architecture`;
  - `cargo build --release --locked -p minuxkey-linux`; temporary staging root (removed by an
    `EXIT` trap, global variable as in `dev-install.sh`); `install -D -m 0755` the stripped
    binary to `usr/libexec/ibus-engine-minuxkey` (`strip --strip-unneeded`, or
    `install -s`); render `data/minuxkey.xml.in` with `@EXEC@=/usr/libexec/ibus-engine-minuxkey`
    and `@VERSION@` to `usr/share/ibus/component/minuxkey.xml` (0644); `copyright` (0644) and
    `gzip -9n` of `changelog` to `usr/share/doc/minuxkey/`; the overrides to
    `usr/share/lintian/overrides/minuxkey` (0644);
  - `Depends`: run `dpkg-shlibdeps -O -e <staged binary>` from a temporary folder holding a
    minimal `debian/control` (`Source: minuxkey` + `Package: minuxkey`), take the
    `shlibs:Depends=` value, append `, ibus (>= 1.5.26)`;
  - write `DEBIAN/control` with the fields of data-model.md (`Installed-Size` from
    `du -sk` of the root minus `DEBIAN`; `Description:` one line + an indented paragraph);
  - `dpkg-deb --build --root-owner-group "$root" "target/minuxkey_${version}_${arch}.deb"`;
    print the path. shellcheck-clean.
  - Check locally in an `ubuntu:22.04` container: `dpkg-deb --info` and `--contents` show the
    fields and the four files with their modes.

**Checkpoint**: a `.deb` can be built; nothing tests or publishes it yet.

---

## Phase 3: User Story 1 — Install from a download and type (P1) 🎯 MVP

**Goal**: the `.deb` installs on every supported system and MinuxKey types through IBus.

**Independent Test**: CI `linux (package)` green; in an `ubuntu:24.04` container,
`apt-get install ./target/minuxkey_*.deb` then `scripts/linux/ibus-smoke-test.sh --installed`
passes.

- [X] T003 [US1] Add `--installed` to `scripts/linux/ibus-smoke-test.sh` (contracts/package.md):
  with it, skip rendering the component, set `IBUS_COMPONENT_PATH=/usr/share/ibus/component`,
  and start `ibus-daemon` without `--cache=none` (default cache, research R5 **verify**); keep
  `--verbose` and every check. Update the usage comment. Run it in a container against a package
  from T002 (Ubuntu 22.04 and 24.04); shellcheck-clean.
- [X] T004 [US1] Add the CI job `linux-package` (name `linux (package)`) to
  `.github/workflows/ci.yml` and to the `ci` gate's `needs` (research R8):
  - matrix `ubuntu-22.04` and `ubuntu-22.04-arm`; checkout and rust-cache pinned as the other
    jobs; `apt-get install` `dpkg-dev lintian ibus python3-gi gir1.2-ibus-1.0 dbus`;
  - `scripts/linux/package.sh`; `lintian --fail-on error target/minuxkey_*.deb` (fill
    `data/lintian-overrides` with only what must be accepted, each with its reason);
  - `dpkg-deb --contents` saved, `sudo apt-get install -y ./target/minuxkey_*.deb`,
    `scripts/linux/ibus-smoke-test.sh --installed`, `sudo apt-get remove -y minuxkey`, then
    fail if any listed file still exists;
  - on `ubuntu-22.04` only: for `ubuntu:24.04`, `ubuntu:26.04`, `debian:12`, `docker run` the
    container with the checkout mounted, `apt-get install -y ./target/minuxkey_*.deb python3-gi
    gir1.2-ibus-1.0 dbus`, and run `scripts/linux/ibus-smoke-test.sh --installed`.
  - Comment the job like the others (what, why).
- [X] T005 [P] [US1] Write the Linux part of the release notes, `docs/linux/release-notes.md`
  (contracts/release.md): `## MinuxKey @VERSION@ for Linux`; which file (amd64/arm64,
  `dpkg --print-architecture`); install (`sudo apt install ./minuxkey_@VERSION@_amd64.deb` or
  the software installer), log out and in, add the input source, Super+Space; supported
  systems, other distributions (build from source, link), desktops without IBus; use (as in
  014: Ctrl+Shift, menu, underline and search boxes); privacy. Same style and headings as
  `docs/windows/release-notes.md`.

**Checkpoint**: MVP: a package that installs and types on Ubuntu 22.04/24.04/26.04 and Debian
12, checked on every pull request.

---

## Phase 4: User Story 2 — Update and uninstall (P2)

**Goal**: updates keep settings; removal leaves nothing but users' settings; the 014 developer
install and the package don't break each other.

**Independent Test**: in a container: install, write a settings file, install again (same
version; and a rebuilt one with a bumped version), check the file is kept; remove, check the
package's files are gone and the settings file stays; `dev-install.sh` refuses while the
package is installed.

- [X] T006 [US2] Change `scripts/linux/dev-install.sh` (contracts/package.md, research R7):
  install refuses while `dpkg-query -W -f='${Status}' minuxkey` reports `install ok
  installed` ("MinuxKey's package is installed; remove it first: sudo apt remove minuxkey"),
  before building; `--uninstall` removes only `/usr/local/lib/minuxkey` (and, with `--purge`,
  the settings) when `dpkg -S /usr/share/ibus/component/minuxkey.xml` names `minuxkey`, saying
  the packaged MinuxKey stays. Update the header comment and
  `specs/014-linux-input-method/contracts/dev-install.md` (one paragraph). Test both cases in a
  container; shellcheck-clean.
- [X] T007 [US2] Extend the CI job from T004 (`.github/workflows/ci.yml`, `ubuntu-22.04` entry):
  before removing, write a settings file in the runner user's `~/.config/minuxkey/`, reinstall
  the same `.deb` (`apt-get install --reinstall`), check the file is unchanged and the smoke
  test still passes; after removing, check the settings file is still there.
- [X] T008 [P] [US2] Add update, uninstall and verify sections to `docs/linux/release-notes.md`:
  update (install the new `.deb`; log out and in; settings kept); uninstall (remove the input
  source in Settings → Keyboard first, then `sudo apt remove minuxkey`;
  `rm -r ~/.config/minuxkey` for the settings); coming from the 014 developer install
  (`scripts/linux/dev-install.sh --uninstall`); verify (`sha256sum -c`, `gh attestation
  verify … --repo mrkhoa99/minuxkey`).

**Checkpoint**: install, update and removal are clean and checked in CI.

---

## Phase 5: User Story 3 — Publish Linux with Mac and Windows (P2)

**Goal**: a version tag publishes both `.deb` files on the same release, all-or-nothing.

**Independent Test**: contracts/release.md "Users can verify" on the v0.3.0 release.

- [X] T009 [US3] Change `.github/workflows/release.yml` (contracts/release.md, research R9):
  - new job `linux` (name `Linux packages`), matrix `ubuntu-22.04`→`amd64`,
    `ubuntu-22.04-arm`→`arm64`; no secrets, no environment; steps: checkout,
    `scripts/release/check-version.sh "$GITHUB_REF_NAME"`, install `dpkg-dev ibus python3-gi
    gir1.2-ibus-1.0 dbus`, `cargo test --workspace --locked`, `scripts/linux/package.sh`,
    install it and `scripts/linux/ibus-smoke-test.sh --installed`, upload
    `target/minuxkey_*.deb` as `linux-deb-${{ matrix.arch }}` (`if-no-files-found: error`);
  - `macos`: `needs: [windows, linux]`; download both artifacts into `target/`; add
    `target/minuxkey_*.deb` to the attestation subjects; in the publish step, `shasum -a 256`
    each `.deb`, append `docs/linux/release-notes.md` to the notes, attach both `.deb` files and
    their `.sha256` files;
  - update the header comment (files published, order, all-or-nothing now covers Linux).

**Checkpoint**: a tag would publish all three systems or nothing.

---

## Phase 6: Polish & Cross-Cutting

- [X] T010 [P] Docs:
  - `docs/linux/README.md`: install from the release's `.deb` first (link to the release
    page; which file; log out and in), build from source second (developers, other
    distributions); uninstall for both; developers: `scripts/linux/package.sh`;
  - `README.md` and `README.en.md` "Dùng trên Linux" / "Use it on Linux": download the `.deb`
    from the release; source install as the alternative;
  - `CONTRIBUTING.md` release section: the Linux job, the changelog entry per version
    (`crates/minuxkey-linux/data/changelog`), the files published.
- [X] T011 [P] Add package rows to `docs/linux/manual-test.md` (quickstart Q1–Q10) in a new
  "Package (015)" table, and a Results line format for them.
- [ ] T012 Device test (maintainer runs; agent records results): quickstart Q1–Q10 on the
  Ubuntu 26.04 VM (ARM64) with the `arm64` package from CI's artifact, and on x86_64 if
  available; fill in `docs/linux/manual-test.md`; fix anything found.
- [X] T013 Release preparation and records:
  - `Cargo.toml` version `0.3.0` (and `Cargo.lock` via `cargo check`); add the
    `minuxkey (0.3.0)` entry to `crates/minuxkey-linux/data/changelog`;
  - `ROADMAP.md` 015 → ✅ (after T012) with the result; spec status → Implemented;
  - `docs/journey/015-linux-package.md`: implement steps, decisions, what was found; Debian
    packaging concepts for newcomers (a `.deb` is an archive of files plus a `control` file;
    dependencies; why no install scripts; `dpkg-shlibdeps`; lintian); index row in
    `docs/journey/README.md`.

---

## Dependencies & Execution Order

- **T001** → **T002** (the script uses the data files).
- **T002** → T003, T004, T006, T009 (they need a package).
- **T003** → T004 (CI runs `--installed`), T009.
- **T004** → T007 (extends the job).
- T005, T008, T010, T011: docs, any time after T002 ([P]).
- **T012** after T004–T009 (CI artifact to test); **T013** last.

```text
T001 ─ T002 ─┬─ T003 ─┬─ T004 ─ T007
             │        └─ T009
             ├─ T006
             └─ (T005, T008, T010, T011 in parallel)
                                   T012 ─ T013
```

## Parallel Example

```text
After T002: T005 (release notes, US1), T006 (dev-install, US2), T010 and T011 (docs).
After T003: T004 (CI) and T009 (release workflow) touch different files.
```

## Implementation Strategy

1. **MVP (US1)**: T001–T005: a package that installs and types on every supported release,
   checked on each pull request.
2. **US2**: T006–T008: updates, removal and the developer install are safe.
3. **US3**: T009: one tag publishes all three systems.
4. **Finish**: T010–T013, then the maintainer tags v0.3.0.
