# Contract: release workflow and CI (013)

Extends 010's `contracts/release.md` and 011's tap update (research R6, R7).

## `scripts/windows/package.ps1`

```powershell
scripts\windows\package.ps1            # on windows-2025, from the repository root
```

- Builds `minuxkey.dll` for `x86_64`, `i686` and `aarch64-pc-windows-msvc` (`--release --locked`),
  the Arm64X forwarder (`scripts/windows/build-forwarder.ps1`), and runs
  `ISCC /DAppVersion=<Cargo version> packaging\windows\minuxkey.iss`.
- Output: `target\MinuxKey-<version>-setup.exe`. Exit code non-zero on any failure.
- Needs: Rust targets (installed by the script with `rustup target add`), the MSVC Arm64 and
  Arm64EC tools, Inno Setup 6 (`ISCC.exe` from `PATH` or `${env:ProgramFiles(x86)}\Inno Setup 6`).

## CI (`ci.yml`, every pull request)

| Job | Runner | Does | Fails when |
|---|---|---|---|
| `windows` (existing, extended) | `windows-2025` | clippy (x86, Arm64), registration test (012), `package.ps1`, silent install, checks, silent uninstall, checks; uploads the installer and the `load-tip` examples as artifacts | any check fails |
| `windows-arm64` (new) | `windows-11-arm` | silent install of the artifact; `load-tip` from Arm64, x64 (emulated) and x86 processes; silent uninstall | MinuxKey can't be created in any of the three |

Checks after install: `check-profile` exits 0; `InprocServer32` = the installed `minuxkey.dll`;
the runner user's `vi` language has MinuxKey's tip; `load-tip` succeeds (x64 and x86 on x64).
After uninstall: `check-profile` exits 1; the folder and the tip are gone.

`load-tip` (`crates/minuxkey-windows/examples/load-tip.rs`): creates MinuxKey's COM class in
process (`CoCreateInstance(CLSID_MINUXKEY)`), exit 0 if it worked, 1 if not. It proves Windows
can find and load the right DLL for that process's architecture.

Both jobs join `ci`'s `needs`.

## Release (`release.yml`, version tags)

```
windows (windows-2025, no environment, contents: read)
  check-version → cargo test → package.ps1 → upload artifact "windows-installer"
macos (needs: windows; environment: release; as today)
  … build, sign, notarize → download "windows-installer" into target/
  → attest (pkg, dmg, zip, setup.exe) → checksums → gh release create (all 8 files)
  → tap update (unchanged)
```

- Release notes: `docs/macos/release-notes.md` followed by `docs/windows/release-notes.md`, both
  with `@VERSION@` replaced.
- If `windows` fails, `macos` never starts (no approval needed, nothing published).
