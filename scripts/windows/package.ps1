<#
.SYNOPSIS
    Builds MinuxKey's Windows installer, target\MinuxKey-<version>-setup.exe
    (specs/013-windows-installer, contracts/release.md).

.DESCRIPTION
    Run from the repository root on Windows, with Rust, Visual Studio 2022 (MSVC x64, Arm64 and
    Arm64EC tools) and Inno Setup 6. GitHub's windows-2025 runner has all three.

        scripts\windows\package.ps1

    Steps:
    1. reads the version from Cargo.toml (the same rule as scripts/release/check-version.sh);
    2. builds minuxkey.dll for x64, 32-bit x86 and Arm64 (--release --locked);
    3. stages them in target\windows-package\{x64,x86,arm64}; the arm64 folder gets the Arm64X
       forwarder (build-forwarder.ps1);
    4. compiles packaging\windows\minuxkey.iss with Inno Setup's ISCC.
#>
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'

$repo = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
Set-Location $repo

function Invoke-Tool([string]$Exe, [string[]]$Arguments) {
    & $Exe @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Exe $($Arguments -join ' ') failed with exit code $LASTEXITCODE" }
}

# 1. The first `version = "…"` line is the one under [workspace.package].
$versionLine = Select-String -Path 'Cargo.toml' -Pattern '^version = "(.+)"' | Select-Object -First 1
if (-not $versionLine) { throw 'Could not read the version from Cargo.toml.' }
$version = $versionLine.Matches[0].Groups[1].Value
Write-Host "MinuxKey $version"

# 2. One build per architecture an app process can have.
$targets = @{
    x64   = 'x86_64-pc-windows-msvc'
    x86   = 'i686-pc-windows-msvc'
    arm64 = 'aarch64-pc-windows-msvc'
}
foreach ($target in $targets.Values) {
    Invoke-Tool rustup @('target', 'add', $target)
    Invoke-Tool cargo @('build', '-p', 'minuxkey-windows', '--release', '--locked', '--target', $target)
}
function Get-Dll([string]$Arch) { Join-Path $repo "target\$($targets[$Arch])\release\minuxkey.dll" }

# 3. Stage the files the installer takes (data-model.md "Installed files").
$stage = Join-Path $repo 'target\windows-package'
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
foreach ($arch in 'x64', 'x86') {
    New-Item -ItemType Directory -Force (Join-Path $stage $arch) | Out-Null
    Copy-Item (Get-Dll $arch) (Join-Path $stage "$arch\minuxkey.dll")
}
& (Join-Path $PSScriptRoot 'build-forwarder.ps1') -Arm64Dll (Get-Dll 'arm64') -X64Dll (Get-Dll 'x64') -OutDir (Join-Path $stage 'arm64')

# 4. Inno Setup's compiler: on PATH, or in its default folder.
$iscc = (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source
if (-not $iscc) {
    $iscc = Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'
    if (-not (Test-Path $iscc)) { throw 'Inno Setup 6 not found (ISCC.exe). Install it from https://jrsoftware.org/isinfo.php.' }
}
$out = Join-Path $repo 'target'
Invoke-Tool $iscc @('/Q', "/DAppVersion=$version", "/DStageDir=$stage", "/DOutputDir=$out", 'packaging\windows\minuxkey.iss')

$setup = Join-Path $out "MinuxKey-$version-setup.exe"
if (-not (Test-Path $setup)) { throw "ISCC finished but $setup is missing." }
Write-Host "Built $setup"
