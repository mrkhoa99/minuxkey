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
    Also keep MinuxKey after sign-in, unlock and UAC prompts, instead of English. Two settings,
    both under Settings → Time & language → Typing → Advanced keyboard settings (research R10,
    "Default keyboard"):
    - "Override for default input method" → MinuxKey;
    - "Let me use a different input method for each app window" → on. Without it, the password
      field of the sign-in and lock screens and the UAC prompt (which can't use an input method)
      switch every app to English, and Windows keeps that. With it, each window keeps its own
      keyboard and new windows start with the default, MinuxKey. Choosing a keyboard in one
      window then no longer changes the others; MinuxKey's VI/EN mode still applies everywhere.
    - "Input language hot keys" → "Switch Keyboard Layout" → Not Assigned. With per-window input
      on, Windows' own Ctrl+Shift takes the key before MinuxKey's VI/EN toggle sees it.
    Off unless you ask: they're your settings. dev-uninstall.ps1 clears the default, and puts
    the other two back only if this script changed them.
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
# MinuxKey's own settings; -MakeDefault notes there whether it turned the per-window setting on.
$SettingsKey = 'HKCU:\Software\MinuxKey'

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
    # "Let me use a different input method for each app window" (see .PARAMETER MakeDefault).
    # Set-WinLanguageBarOption sets both of its switches, so pass the language bar one through.
    $options = Get-WinLanguageBarOption
    # (New-Item -Force would empty an existing key, so create MinuxKey's only if it's missing.)
    if (-not (Test-Path $SettingsKey)) { New-Item $SettingsKey | Out-Null }
    if (-not $options.IsLegacySwitchingMode) {
        Set-WinLanguageBarOption -UseLegacySwitchMode -UseLegacyLanguageBar:$options.IsLegacyLanguageBar
        Set-ItemProperty -Path $SettingsKey -Name 'TurnedOnPerWindowInput' -Value 1 -Type DWord
    }
    # Windows' "Switch Keyboard Layout" hot key (Ctrl+Shift by default) → Not Assigned ('3').
    # Its old value ('' = Windows' default) is noted for dev-uninstall.ps1.
    $toggleKey = 'HKCU:\Keyboard Layout\Toggle'
    if (-not (Test-Path $toggleKey)) { New-Item $toggleKey | Out-Null }
    $layoutHotkey = [string](Get-ItemProperty -Path $toggleKey -Name 'Layout Hotkey' -ErrorAction SilentlyContinue).'Layout Hotkey'
    if ($layoutHotkey -ne '3') {
        Set-ItemProperty -Path $SettingsKey -Name 'PreviousLayoutHotkey' -Value $layoutHotkey
        Set-ItemProperty -Path $toggleKey -Name 'Layout Hotkey' -Value '3'
        # Tell Windows to reread the hot keys (SPI_SETLANGTOGGLE), as Settings does.
        Add-Type -Namespace MinuxKeySetup -Name User32 -MemberDefinition '[DllImport("user32.dll")] public static extern bool SystemParametersInfo(uint action, uint param, System.IntPtr value, uint flags);'
        [void][MinuxKeySetup.User32]::SystemParametersInfo(0x5B, 0, [IntPtr]::Zero, 2)
    }
    # An earlier version of this script switched the session back at sign-in through a
    # `rundll32 minuxkey.dll,ActivateForSession` entry. The DLL no longer has that function.
    Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'MinuxKey' -ErrorAction SilentlyContinue
    Write-Host 'MinuxKey is now your default keyboard, kept after sign-in, unlock and UAC prompts'
    Write-Host '(each app window keeps its own keyboard). Windows'' Ctrl+Shift layout hot key is off.'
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
