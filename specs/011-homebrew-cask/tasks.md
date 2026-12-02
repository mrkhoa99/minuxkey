---
description: "Task list for feature 011 — Homebrew cask"
---

# Tasks: Homebrew cask

**Input**: Design documents from `specs/011-homebrew-cask/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/cask.md](contracts/cask.md), [contracts/release.md](contracts/release.md), [quickstart.md](quickstart.md)

**Tests**:
- No Rust code changes, so no new Rust tests (constitution II applies to the engine).
- The cask is checked by `brew style` in CI (T006) and by `brew audit` before every tap push (T010).
- `render-cask.sh` exit codes are checked in quickstart Q1.
- Install, upgrade and uninstall are covered by the manual rows H1–H6 (`docs/macos/manual-test.md`) and quickstart Q3–Q6.
- All 001–010 tests keep passing.

**Organization**: Grouped by user story. Budget ≤ 15 tasks.

**Maintainer steps (not agent tasks)**:
- Create the public repository `mrkhoa99/homebrew-tap`.
- Create a fine-grained token limited to it and add it as `HOMEBREW_TAP_TOKEN` in the `release` environment.
- Agents may create the repository only after asking.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story from spec.md (US1–US4)

---

## Phase 1: Setup

- [X] T001 Renumber the roadmap ([research R11](research.md#r11--roadmap-renumbering-spec-fr-013), FR-013).
  - `ROADMAP.md`: add `| 011 | Homebrew cask (own tap) | brew install --cask mrkhoa99/tap/minuxkey | 🚧 |`; Windows becomes 012, Linux 013, more settings 014.
  - Update every `roadmap 011/012/013` reference found by `git grep -nE "(^|[^0-9T.-])01[123]([^0-9]|$)"`:
    - `crates/minuxkey-core/src/placement.rs`, `crates/minuxkey-macos/src/settings.rs`
    - `docs/journey/002-telex-tone-marks.md`, `docs/journey/010-macos-release.md`, `docs/journey/README.md`
    - `docs/macos/manual-test.md`
    - `specs/001-telex-letter-marks/{plan,research}.md`, `specs/002-telex-tone-marks/{data-model,plan,spec,tasks}.md`, `specs/004-restore-english-words/{research,spec}.md`, `specs/005-macos-input-method/{research,spec}.md`, `specs/007-free-mark-placement/{spec,tasks,checklists/requirements}.md`, `specs/008-vni-input-method/spec.md`, `specs/010-macos-release/{data-model,spec,tasks}.md`
  - Keep 010's quoted user input verbatim and add "(renumbered in 011: Windows 012, Linux 013, settings 014)" after it.
  - `cargo test --workspace` still passes (only comments change in `.rs` files).

---

## Phase 2: Foundational (blocks all stories)

- [ ] T002 [P] Create the cask template `packaging/homebrew/minuxkey.rb.in` with every stanza in [data-model.md](data-model.md#cask--minuxkey):
  - `version "@VERSION@"`, `sha256 "@SHA256@"`
  - `url` with `#{version}`; `name`, `desc`, `homepage`; `livecheck` with `strategy :github_latest`
  - `depends_on macos: :ventura`; `input_method "MinuxKey.app"`
  - `postflight_steps do terminate_process "minuxkey-macos" end`
  - `uninstall signal: [["TERM", "io.github.mrkhoa99.inputmethod.MinuxKey"]]`
  - `zap trash:` the settings plist
  - `caveats` with the [contracts/cask.md](contracts/cask.md) text
  - A header comment saying it is a template rendered by `scripts/release/render-cask.sh` and must not be edited in the tap.
- [ ] T003 [P] Create `scripts/release/render-cask.sh VERSION SHA256` ([contracts/release.md](contracts/release.md)):
  - Check `VERSION` against `^[0-9]+\.[0-9]+\.[0-9]+$` and `SHA256` against `^[0-9a-f]{64}$`; otherwise print usage to stderr and exit 2.
  - Fill in the template with `sed` and print it to stdout.
  - Fail if any `@…@` placeholder remains.
  - Pass `shellcheck`.
- [ ] T004 Add the `.zip` to `scripts/macos/package.sh` ([research R3](research.md#r3--the-zip-release-asset)):
  - New step after the `.pkg` is notarized (signed builds):
    1. `xcrun stapler staple "$app"`. If that fails, notarize a temporary zip of the app instead and staple again; give `notarize` a way to skip stapling a `.zip`.
    2. `stapler validate` and `spctl --assess --type execute -vv` on the app, else `fail`.
  - Both builds then run `ditto -c -k --keepParent "$app" "$target_dir/MinuxKey-$version.zip"`.
  - Remove the old `.zip` at the start, next to the `.pkg`/`.dmg`.
  - Print the `.zip` path as a third line, after `.pkg` and `.dmg`; update the header comment.
  - Check with `scripts/macos/package.sh --unsigned | tail -3` and `unzip -l` (quickstart Q2).

**Checkpoint**: The template renders, and the unsigned `.zip` exists.

---

## Phase 3: User Story 1 — Install MinuxKey with Homebrew (P1) 🎯 MVP

**Goal**: `brew install --cask mrkhoa99/tap/minuxkey` installs MinuxKey for the user, with no password, and shows the Input Sources step.

**Independent Test**: Quickstart Q3 (local test tap in a test account): app in `~/Library/Input Methods`, caveats shown, typing works after adding the input source.

- [ ] T005 [US1] Validate the install locally:
  - Run quickstart Q1 (render + `brew style` with no offenses; `render-cask.sh 1.0 abc` exits 2).
  - Run the dry part of Q3 on this Mac **without installing**: render a test-tap cask with a `file://` URL and run `brew style`/`brew audit --cask --strict` on it via `brew tap local/minuxkey <dir>`, then `brew untap`.
  - The real install (Q3) runs in the maintainer's test account and is listed in manual row H1. Don't install or uninstall in the maintainer's daily account (010 lesson).
- [ ] T006 [P] [US1] Add a CI job `cask` to `.github/workflows/ci.yml` ([research R9](research.md#r9--checking-the-cask-in-ci-spec-fr-011)):
  - Runs on `ubuntu-latest`, with a pinned `actions/checkout`.
  - Puts Homebrew on `PATH`: `eval "$(/home/linuxbrew/.linuxbrew/bin/brew shellenv)"`.
  - Renders the template with the `Cargo.toml` version and 64 zeros into `$RUNNER_TEMP/Casks/minuxkey.rb`, then runs `brew style` on it.
  - Env: `HOMEBREW_NO_AUTO_UPDATE=1`, `HOMEBREW_NO_ANALYTICS=1`.
  - Add `cask` to the `ci` job's `needs` and to its success check.
  - Comment the job for newcomers like the other jobs.
- [ ] T007 [P] [US1] Document the Homebrew install:
  - `README.md` "Use it on macOS": a **Homebrew** paragraph with the install command, the Input Sources step, the "pick one install route" rule and the `--force` switch from a `.pkg` install (R2). The `.dmg` stays the first option (R7).
  - `docs/macos/release-notes.md`: a "Homebrew" subsection and the `.zip` line ("the app alone, used by Homebrew").

**Checkpoint**: The cask installs from a local tap; CI checks it; users can find the command.

---

## Phase 4: User Story 2 — Update with `brew upgrade` (P1)

**Goal**: `brew upgrade` installs the new version in place, the new version runs without a log-out, and settings are kept.

**Independent Test**: Quickstart Q5 (two releases, test account).

- [ ] T008 [US2] Add manual rows to `docs/macos/manual-test.md` under a new "Homebrew" table:
  - H1: install (Q3/Q4: no password, caveats, no Gatekeeper prompt, version in the menu)
  - H2: `.pkg` present → error, `--force` works, settings kept
  - H3: upgrade N→N+1 (Q5: new version without log-out, settings and Input Sources kept)
  - H4: `brew uninstall` (stops, app gone, plist kept)
  - H5: `--zap` (plist gone)
  - H6: tap update fails safely and the manual rerun works (Q6)

  Add one results line per row, filled in later. Rows H4–H5 are US3's checks; they share the table to avoid two edits of one file.

---

## Phase 5: User Story 3 — Remove MinuxKey with Homebrew (P2)

**Goal**: `brew uninstall` stops MinuxKey and removes it; `--zap` also removes the settings; the user is reminded about Input Sources.

**Independent Test**: Quickstart Q3, second half (uninstall, reinstall, zap).

- [ ] T009 [P] [US3] Document uninstalling with Homebrew:
  - `README.md` "Uninstall" and the release notes "Uninstall": add `brew uninstall --cask minuxkey` (keeps settings) and `--zap` (removes them), plus the reminder to remove the Input Sources entry.
  - Add the same reminder to `crates/minuxkey-macos/pkg/dmg/Read Me.txt` "Uninstall".

---

## Phase 6: User Story 4 — The tap updates itself on each release (P2)

**Goal**: A version tag publishes the `.zip` and updates the tap with no manual step. A failure there never unpublishes the release.

**Independent Test**: Quickstart Q6, plus the first real release (Q4).

- [ ] T010 [US4] Create `scripts/release/update-tap.sh vX.Y.Z [TAP_DIR]` ([contracts/release.md](contracts/release.md), [research R10](research.md#r10--updating-the-tap-from-the-release-workflow-spec-fr-008fr-010)):
  1. Validate the tag.
  2. Get the checksum with `gh release download "$tag" --repo mrkhoa99/minuxkey --pattern "MinuxKey-$v.zip.sha256" --output -`. If the asset is missing, exit 1 naming it.
  3. Without `TAP_DIR`, `gh repo clone mrkhoa99/homebrew-tap` into a temp folder.
  4. Render into `TAP_DIR/Casks/minuxkey.rb`. If unchanged, print "tap already at X.Y.Z" and exit 0.
  5. `brew tap mrkhoa99/tap "$TAP_DIR"` (re-tapping as needed), then `brew style` + `brew audit --cask --online --strict mrkhoa99/tap/minuxkey`.
  6. `git commit -m "minuxkey X.Y.Z"` and `git push`.

  Never `set -x`; must pass `shellcheck`.
- [ ] T011 [US4] Update `.github/workflows/release.yml`:
  - The publish step adds the `.zip` checksum (`shasum`) and uploads `.zip` + `.zip.sha256`.
  - The attestation `subject-path` adds `target/MinuxKey-*.zip`.
  - Add a step **after** "publish the GitHub release", "update the Homebrew tap":
    1. Fail with `::error::` if `HOMEBREW_TAP_TOKEN` is empty.
    2. Pinned `actions/checkout` with `repository: mrkhoa99/homebrew-tap`, `token: ${{ secrets.HOMEBREW_TAP_TOKEN }}`, `path: tap`.
    3. Set the git identity to `github-actions[bot]` (`41898282+github-actions[bot]@users.noreply.github.com`).
    4. Run `scripts/release/update-tap.sh "$GITHUB_REF_NAME" tap` with `GH_TOKEN: ${{ github.token }}` for the read-only release download.
  - Update the header comment (assets, secret, "a tap failure leaves the release published").
  - Must pass `actionlint`.
- [ ] T012 [P] [US4] Update `CONTRIBUTING.md` "cut a macOS release":
  - **Once**: create the public repository `mrkhoa99/homebrew-tap` with the given `README.md` text (how to tap and install, "this repository is updated by MinuxKey's release workflow; edit `packaging/homebrew/minuxkey.rb.in` instead").
  - Create the fine-grained token (only that repository, Contents read/write, expiry ≤ 1 year, a calendar reminder to renew) and add it as `HOMEBREW_TAP_TOKEN` in the `release` environment. A deploy key is the alternative.
  - **Each release**: the workflow updates the tap. If that step fails: `scripts/release/update-tap.sh vX.Y.Z`.
  - Mention the new `cask` CI check.

---

## Phase 7: Polish & Cross-Cutting Concerns

- [ ] T013 [P] Journey and status:
  - `docs/journey/011-homebrew-cask.md`: the roadmap reorder, steps 1–4, decisions (R1 `input_method`, R3 stapling via the `.pkg` ticket, R4 restart after the move, R8 template + tap, R10 token) and the quarantine risk (R7).
  - Note that there is no new Rust concept, but explain *what a Homebrew tap and cask are* for newcomers.
  - `docs/journey/README.md`: an 011 row and a decision-log row.
  - `ROADMAP.md`: 011 🚧 "built; first tap update with the next release".
  - `specs/011-homebrew-cask/spec.md` status: Implemented.
- [ ] T014 Gates:
  - `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked`, `cargo deny check`
  - `shellcheck scripts/macos/*.sh scripts/release/*.sh`, `actionlint .github/workflows/*.yml`
  - Quickstart Q1–Q2
  - Mark tasks `[X]`.

---

## Dependencies & Execution Order

- **T001** (renumbering) is independent; do it first so later docs use the new numbers.
- **T002–T004** come before every story. T002 and T003 are parallel (different files); T004 is separate (`package.sh`).
- **US1** (T005–T007) needs T002–T004. T006 and T007 are parallel.
- **US2** (T008) needs T002 (the `postflight_steps`) and documents the checks; real verification needs two releases (H3).
- **US3** (T009) needs T002 (`uninstall`/`zap`); parallel with T008.
- **US4**: T010 needs T003; T011 needs T004 + T010; T012 is parallel with T010/T011.
- **Polish**: T013 and T014 last.

## Parallel Example

```text
After T001:  T002 (cask template)  ∥  T003 (render-cask.sh)  ∥  T004 (package.sh .zip)
After T002–T004:  T006 (CI job)  ∥  T007 (README/notes)  ∥  T009 (uninstall docs)  ∥  T012 (CONTRIBUTING)
Then:  T010 → T011
```

## Implementation Strategy

- **MVP = US1**: template + render + `.zip` + CI check + docs. With that, the maintainer can push a cask to the tap by hand after the next release.
- **Then US4**: automatic tap updates (`update-tap.sh` doubles as the manual path).
- **US2/US3** need no code beyond the template's stanzas: they add documentation and manual rows, verified on real releases.
- Total: **14 tasks** (setup 1, foundational 3, US1 3, US2 1, US3 1, US4 3, polish 2).
- Don't:
  - submit to official `homebrew/cask`,
  - add a source-building formula,
  - strip quarantine in the cask (R7),
  - change MinuxKey's Rust behavior,
  - install or uninstall MinuxKey in the maintainer's daily account.
