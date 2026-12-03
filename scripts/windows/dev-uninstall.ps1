<#
.SYNOPSIS
    Removes a MinuxKey developer install (the reverse of scripts\windows\dev-install.ps1).

.DESCRIPTION
    Run in an administrator PowerShell:

        scripts\windows\dev-uninstall.ps1

    Removes the MinuxKey keyboard from your Vietnamese language, unregisters the DLLs and deletes
    C:\Program Files\MinuxKey (files still in use by running apps are deleted at the next restart).
    Your settings stay in HKCU\Software\MinuxKey; to forget them too:

        reg delete HKCU\Software\MinuxKey /f
#>
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'

$InstallDir = Join-Path $env:ProgramFiles 'MinuxKey'

$principal = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run this from an administrator PowerShell.'
}

# The per-user steps first (user-setup.ps1, shared with the 013 installer): the default
# keyboard settings that -MakeDefault changed, and the keyboard in the language list, so Windows
# switches to another one before the DLLs go.
& (Join-Path $PSScriptRoot 'user-setup.ps1') -Uninstall
if ($LASTEXITCODE -ne 0) { Write-Warning 'user-setup.ps1 -Uninstall failed; continuing.' }

$registrations = @(
    @{ Folder = 'x64'; Regsvr = Join-Path $env:WINDIR 'System32\regsvr32.exe' },
    @{ Folder = 'arm64'; Regsvr = Join-Path $env:WINDIR 'System32\regsvr32.exe' },
    @{ Folder = 'x86'; Regsvr = Join-Path $env:WINDIR 'SysWOW64\regsvr32.exe' }
)
foreach ($registration in $registrations) {
    $dll = Join-Path $InstallDir "$($registration.Folder)\minuxkey.dll"
    if (Test-Path $dll) {
        $process = Start-Process $registration.Regsvr -ArgumentList "/u /s `"$dll`"" -Wait -PassThru
        if ($process.ExitCode -ne 0) {
            Write-Warning "Unregistering $dll failed (exit code $($process.ExitCode)); continuing."
        } else {
            Write-Host "Unregistered $dll"
        }
    }
}

if (Test-Path $InstallDir) {
    try {
        Remove-Item $InstallDir -Recurse -Force
        Write-Host "Deleted $InstallDir"
    } catch {
        Write-Warning "Some files in $InstallDir are still in use by running apps. Restart Windows, then delete the folder (or run this script again)."
    }
}
Write-Host 'MinuxKey is uninstalled. Settings are kept in HKCU\Software\MinuxKey (see above to remove them).'
