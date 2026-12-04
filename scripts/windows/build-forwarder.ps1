<#
.SYNOPSIS
    Builds MinuxKey's Arm64 folder: the Arm64X pure forwarder minuxkey.dll next to
    minuxkey_arm64.dll and minuxkey_x64.dll (specs/013-windows-installer, research R2).

.DESCRIPTION
    On an Arm64 PC, Arm64 apps and x64 apps (run through emulation) read the same registered
    path, but each must load a DLL built for itself. A *pure forwarder* is a DLL with no code:
    its exports point to minuxkey_arm64.dll when an Arm64 process loads it, and to
    minuxkey_x64.dll in an x64 process. The commands are Microsoft's
    (learn.microsoft.com/windows/arm/arm64x-build, "pure forwarder").

        scripts\windows\build-forwarder.ps1 -Arm64Dll <aarch64 minuxkey.dll> -X64Dll <x86_64 minuxkey.dll> -OutDir <folder>

    Needs Visual Studio 2022 with the MSVC Arm64 and Arm64EC build tools (GitHub's windows-2025
    runner has them). If `cl` isn't on PATH, the script opens the Arm64 developer environment
    itself.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)] [string]$Arm64Dll,
    [Parameter(Mandatory)] [string]$X64Dll,
    [Parameter(Mandatory)] [string]$OutDir
)
$ErrorActionPreference = 'Stop'

$forwarderSrc = Join-Path $PSScriptRoot '..\..\packaging\windows\forwarder' | Resolve-Path

function Invoke-Tool([string]$Exe, [string[]]$Arguments) {
    & $Exe @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Exe $($Arguments -join ' ') failed with exit code $LASTEXITCODE" }
}

function Enter-Arm64DevShell {
    # vswhere is installed with Visual Studio at a fixed place; it finds the newest install that
    # has the Arm64 tools, and Launch-VsDevShell.ps1 sets PATH, INCLUDE and LIB for building on an
    # x64 PC for Arm64 (cl then also accepts /arm64EC).
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path $vswhere)) { throw 'Visual Studio not found (no vswhere.exe). Install VS 2022 with the MSVC Arm64 and Arm64EC build tools.' }
    $vs = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.ARM64 Microsoft.VisualStudio.Component.VC.Tools.ARM64EC -property installationPath
    if (-not $vs) { throw 'Visual Studio has no MSVC Arm64 and Arm64EC build tools. Add them in the Visual Studio Installer.' }
    $hostArch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'arm64' } else { 'amd64' }
    & (Join-Path $vs 'Common7\Tools\Launch-VsDevShell.ps1') -Arch arm64 -HostArch $hostArch -SkipAutomaticLocation | Out-Null
}

if (-not (Get-Command cl.exe -ErrorAction SilentlyContinue)) { Enter-Arm64DevShell }

New-Item -ItemType Directory -Force $OutDir | Out-Null
$OutDir = (Resolve-Path $OutDir).Path
$work = Join-Path ([IO.Path]::GetTempPath()) "minuxkey-forwarder-$PID"
New-Item -ItemType Directory -Force $work | Out-Null
try {
    Copy-Item (Join-Path $forwarderSrc '*') $work
    Push-Location $work
    try {
        # The forwarder has no code, but the linker wants one (empty) object file per half.
        Invoke-Tool cl.exe @('/nologo', '/c', '/Foempty_arm64.obj', 'empty.cpp')
        Invoke-Tool cl.exe @('/nologo', '/c', '/arm64EC', '/Foempty_x64.obj', 'empty.cpp')
        # Import libraries for the two DLLs the exports forward to. (`/lib` must be link's first
        # argument, or link ignores it and tries to build a DLL.)
        Invoke-Tool link.exe @('/lib', '/nologo', '/machine:x64', '/def:minuxkey_x64.def', '/out:minuxkey_x64.lib')
        Invoke-Tool link.exe @('/lib', '/nologo', '/machine:arm64', '/def:minuxkey_arm64.def', '/out:minuxkey_arm64.lib')
        # The forwarder: Arm64 exports from one .def, x64 exports from the other.
        Invoke-Tool link.exe @('/nologo', '/dll', '/noentry', '/machine:arm64x',
            '/defArm64Native:minuxkey_arm64.def', '/def:minuxkey_x64.def',
            'empty_arm64.obj', 'empty_x64.obj', '/out:minuxkey.dll',
            'minuxkey_arm64.lib', 'minuxkey_x64.lib')
    } finally {
        Pop-Location
    }
    Copy-Item (Join-Path $work 'minuxkey.dll') (Join-Path $OutDir 'minuxkey.dll') -Force
    Copy-Item $Arm64Dll (Join-Path $OutDir 'minuxkey_arm64.dll') -Force
    Copy-Item $X64Dll (Join-Path $OutDir 'minuxkey_x64.dll') -Force
    Write-Host "Arm64 folder ready: $OutDir (minuxkey.dll forwarder, minuxkey_arm64.dll, minuxkey_x64.dll)"
} finally {
    Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
}
