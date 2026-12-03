# Contract: `MinuxKey-<version>-setup.exe`

Supersedes 012's `contracts/installer.md` (which recorded the plan for this feature). Built from
`packaging/windows/minuxkey.iss` by `scripts/windows/package.ps1` (research R1).

## Identity

| Item | Value |
|---|---|
| File | `MinuxKey-<version>-setup.exe` (version from Cargo.toml) |
| AppId | a fixed GUID, generated once in 013; never changes |
| Program entry | Settings → Apps: "MinuxKey", publisher "Khoa Dinh Truong", the version |
| Install folder | `C:\Program Files\MinuxKey` (not choosable) |
| Supported | Windows 10 and 11, x64 and Arm64 (`x64compatible or arm64`) |

## Behavior

| Case | Result |
|---|---|
| Fresh install, x64 | One UAC prompt. Installs `x64\` and `x86\` (data-model.md), registers both DLLs, runs `user-setup.ps1 -Install` as the signed-in user. |
| Fresh install, Arm64 | Same, with `arm64\` (forwarder + two DLLs) instead of `x64\`; the forwarder is registered. |
| 32-bit Windows, or older than 10 | Inno's "not supported" message; nothing changes. |
| Last page: **"Use MinuxKey as my default keyboard (each window keeps its own keyboard; Windows' Ctrl+Shift keyboard switch is turned off)"**, ticked | Runs `user-setup.ps1 -Install -MakeDefault` as the signed-in user (contracts/user-setup.md). |
| Same, unticked | Nothing more runs. |
| `/SILENT` or `/VERYSILENT` | Installs with the box ticked; `/NODEFAULTKEYBOARD` leaves it off. `/SUPPRESSMSGBOXES /NORESTART` work as in any Inno installer. |
| Newer version over older (apps have MinuxKey loaded) | Old DLLs renamed to `*.old` (deleted at the next restart), new ones copied and registered; no "close apps" prompt; settings kept. New apps use the new version at once, running apps after they restart or the user signs in again. |
| Same version again | Repairs: files and registration rewritten, settings kept. |
| Older version over newer | Refused with a message; nothing changes. |
| Over a developer install (`dev-install.ps1`) | Replaces it in place (same folders and registration). |
| Uninstall (Settings → Apps, or `unins000.exe /SILENT`) | Runs `user-setup.ps1 -Uninstall` (as the uninstalling account), then `DllUnregisterServer` for each registered DLL, deletes the files (in-use ones at the next restart) and the program entry. Settings stay. |

## Not done

- No download, no network access, no telemetry (FR-012).
- No code signing (FR-011): SmartScreen's "Windows protected your PC" is expected, documented in
  the release notes.
- No change to other user accounts on the PC (per-user steps apply to the signed-in user).
