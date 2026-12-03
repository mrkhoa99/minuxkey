<#
.SYNOPSIS
    Builds MinuxKey for Windows and installs it as a keyboard for development
    (specs/012-windows-input-method, quickstart W3).

.DESCRIPTION
    Run in an administrator PowerShell from the repository root:

        scripts\windows\dev-install.ps1              # install or update
        scripts\windows\dev-install.ps1 -MakeDefault # ... and make MinuxKey the default keyboard

    It builds minuxkey.dll for 64-bit apps (x64, or ARM64 on an ARM64 PC) and 32-bit apps,
    copies them to C:\Program Files\MinuxKey\, registers them (regsvr32), and adds the MinuxKey
    keyboard to your Vietnamese language. Run it again to update; scripts\windows\dev-uninstall.ps1
    removes it. The real installer comes with feature 013.

    An app that already loaded MinuxKey keeps the old version until it restarts (or you switch
    keyboards in it): Windows can't replace a DLL that is in use, so the old file is renamed and
    deleted on a later run.

.PARAMETER MakeDefault
    Also start every sign-in with MinuxKey instead of the first language's keyboard. Two steps
    (research R10, "Default keyboard"):
    - MinuxKey becomes your default input method (Settings → Time & language → Typing →
      Advanced keyboard settings → "Override for default input method");
    - a sign-in entry ("MinuxKey" in Task Manager → Startup apps) runs
      `rundll32 minuxkey.dll,ActivateForSession`, which switches the session to MinuxKey. Windows
      alone often starts on English anyway: the sign-in screen's password field can't use an
      input method, and Windows keeps the keyboard it switched to there.
    Off unless you ask: it's your setting. dev-uninstall.ps1 undoes both.
#>
[CmdletBinding()]
param(
    [switch]$MakeDefault
)
$ErrorActionPreference = 'Stop'

# MinuxKey's identity (contracts/tip.md): the COM class and the Vietnamese profile.
$Clsid = '{6176EC9D-CECE-41CF-BCE5-05C47D5DAECE}'
$ProfileGuid = '{A486F0D5-12E4-4619-8AC5-F3D661682E09}'
$InputTip = "042A:$Clsid$ProfileGuid"
$InstallDir = Join-Path $env:ProgramFiles 'MinuxKey'
# Programs Windows starts at sign-in for this user (-MakeDefault adds MinuxKey's activation).
$RunKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'

$principal = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run this from an administrator PowerShell: registering a Windows keyboard needs it.'
}
if (-not (Test-Path 'Cargo.toml')) {
    throw 'Run this from the repository root (where Cargo.toml is).'
}

# 64-bit apps load the DLL built for the PC's own architecture; 32-bit apps load the x86 one.
$native = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') {
    @{ Folder = 'arm64'; Target = 'aarch64-pc-windows-msvc' }
} else {
    @{ Folder = 'x64'; Target = 'x86_64-pc-windows-msvc' }
}
$builds = @(
    @{ Folder = $native.Folder; Target = $native.Target; Regsvr = Join-Path $env:WINDIR 'System32\regsvr32.exe' },
    @{ Folder = 'x86'; Target = 'i686-pc-windows-msvc'; Regsvr = Join-Path $env:WINDIR 'SysWOW64\regsvr32.exe' }
)

function Invoke-Regsvr32([string]$Exe, [string]$Arguments) {
    # With /s regsvr32 shows no dialog and reports failure only through its exit code.
    $process = Start-Process $Exe -ArgumentList $Arguments -Wait -PassThru
    if ($process.ExitCode -ne 0) {
        throw "$Exe $Arguments failed with exit code $($process.ExitCode)"
    }
}

foreach ($build in $builds) {
    Write-Host "Building MinuxKey for $($build.Target)..."
    rustup target add $build.Target | Out-Null
    cargo build -p minuxkey-windows --release --locked --target $build.Target
    if ($LASTEXITCODE -ne 0) { throw "cargo build for $($build.Target) failed" }

    $folder = Join-Path $InstallDir $build.Folder
    New-Item -ItemType Directory -Force $folder | Out-Null
    # Old copies left by earlier runs: delete the ones no app uses any more.
    Get-ChildItem $folder -Filter 'minuxkey.dll.*.old' -ErrorAction SilentlyContinue |
        Remove-Item -Force -ErrorAction SilentlyContinue
    $dll = Join-Path $folder 'minuxkey.dll'
    if (Test-Path $dll) {
        # A loaded DLL can't be overwritten, but it can be renamed (research R10).
        Rename-Item $dll "minuxkey.dll.$(Get-Date -Format yyyyMMddHHmmss).old"
    }
    Copy-Item (Join-Path 'target' "$($build.Target)\release\minuxkey.dll") $dll
    Invoke-Regsvr32 $build.Regsvr "/s `"$dll`""
    Write-Host "  registered $dll"
}

# Add the MinuxKey keyboard to the user's Vietnamese language (adding Vietnamese if needed).
$languages = Get-WinUserLanguageList
$vietnamese = $languages | Where-Object LanguageTag -eq 'vi'
if (-not $vietnamese) {
    $languages.Add('vi')
    $vietnamese = $languages | Where-Object LanguageTag -eq 'vi'
}
if ($vietnamese.InputMethodTips -notcontains $InputTip) {
    $vietnamese.InputMethodTips.Add($InputTip)
    Set-WinUserLanguageList $languages -Force
}

if ($MakeDefault) {
    # The same as choosing MinuxKey under "Override for default input method".
    Set-WinDefaultInputMethodOverride -InputTip $InputTip
    # Windows may still start the session on English (see .PARAMETER MakeDefault), so also switch
    # the session to MinuxKey at every sign-in, and once now.
    $rundll32 = Join-Path $env:WINDIR 'System32\rundll32.exe'
    $nativeDll = Join-Path $InstallDir "$($native.Folder)\minuxkey.dll"
    $activate = "`"$rundll32`" `"$nativeDll`",ActivateForSession"
    Set-ItemProperty -Path $RunKey -Name 'MinuxKey' -Value $activate
    Start-Process $rundll32 -ArgumentList "`"$nativeDll`",ActivateForSession" -Wait
    Write-Host 'MinuxKey is now your default keyboard: every sign-in starts with it.'
}

Write-Host ''
Write-Host 'MinuxKey is installed. Next:'
Write-Host '  1. Pick MinuxKey in the taskbar input indicator (or press Win+Space).'
Write-Host '  2. Type in Notepad: tieesng vieetj -> tieng viet with marks (docs/windows/manual-test.md).'
Write-Host '  3. Press and release Ctrl+Shift to switch Vietnamese off and on (VI/EN icon).'
if ($native.Folder -eq 'arm64') {
    Write-Host ''
    Write-Host 'Note (ARM64): x64 apps running under emulation need the installer of feature 013.'
}
