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

$Clsid = '{6176EC9D-CECE-41CF-BCE5-05C47D5DAECE}'
$ProfileGuid = '{A486F0D5-12E4-4619-8AC5-F3D661682E09}'
$InputTip = "042A:$Clsid$ProfileGuid"
$InstallDir = Join-Path $env:ProgramFiles 'MinuxKey'

$principal = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run this from an administrator PowerShell.'
}

# If MinuxKey is the default input method (dev-install.ps1 -MakeDefault), clear that override so
# Windows doesn't point at a removed keyboard. It is stored per user under Control Panel.
$userProfile = 'HKCU:\Control Panel\International\User Profile'
$override = (Get-ItemProperty -Path $userProfile -Name InputMethodOverride -ErrorAction SilentlyContinue).InputMethodOverride
if ($override -eq $InputTip) {
    Remove-ItemProperty -Path $userProfile -Name InputMethodOverride
    Write-Host 'MinuxKey is no longer the default input method.'
}
# ... and "Let me use a different input method for each app window", only if -MakeDefault
# turned it on (it noted that in MinuxKey's settings); if you had it on already, it stays.
$settingsKey = 'HKCU:\Software\MinuxKey'
if ((Get-ItemProperty -Path $settingsKey -Name TurnedOnPerWindowInput -ErrorAction SilentlyContinue).TurnedOnPerWindowInput -eq 1) {
    $options = Get-WinLanguageBarOption
    Set-WinLanguageBarOption -UseLegacySwitchMode:$false -UseLegacyLanguageBar:$options.IsLegacyLanguageBar
    Remove-ItemProperty -Path $settingsKey -Name TurnedOnPerWindowInput
    Write-Host 'Turned off "different input method for each app window" again.'
}
# ... and Windows' "Switch Keyboard Layout" hot key, if -MakeDefault unassigned it ('' = it was
# Windows' default, so remove the value).
$previous = Get-ItemProperty -Path $settingsKey -Name PreviousLayoutHotkey -ErrorAction SilentlyContinue
if ($previous) {
    $toggleKey = 'HKCU:\Keyboard Layout\Toggle'
    if ($previous.PreviousLayoutHotkey) {
        Set-ItemProperty -Path $toggleKey -Name 'Layout Hotkey' -Value $previous.PreviousLayoutHotkey
    } else {
        Remove-ItemProperty -Path $toggleKey -Name 'Layout Hotkey' -ErrorAction SilentlyContinue
    }
    Remove-ItemProperty -Path $settingsKey -Name PreviousLayoutHotkey
    # Tell Windows to reread the hot keys (SPI_SETLANGTOGGLE), as Settings does.
    Add-Type -Namespace MinuxKeySetup -Name User32 -MemberDefinition '[DllImport("user32.dll")] public static extern bool SystemParametersInfo(uint action, uint param, System.IntPtr value, uint flags);'
    [void][MinuxKeySetup.User32]::SystemParametersInfo(0x5B, 0, [IntPtr]::Zero, 2)
    Write-Host 'Put back the Windows "Switch Keyboard Layout" hot key.'
}
# ... and the sign-in entry an earlier dev-install.ps1 -MakeDefault added.
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
if (Get-ItemProperty -Path $runKey -Name 'MinuxKey' -ErrorAction SilentlyContinue) {
    Remove-ItemProperty -Path $runKey -Name 'MinuxKey'
    Write-Host 'Removed the MinuxKey sign-in entry.'
}

# Remove the keyboard from the language list first, so Windows switches to another one.
$languages = Get-WinUserLanguageList
$vietnamese = $languages | Where-Object LanguageTag -eq 'vi'
if ($vietnamese -and ($vietnamese.InputMethodTips -contains $InputTip)) {
    [void]$vietnamese.InputMethodTips.Remove($InputTip)
    Set-WinUserLanguageList $languages -Force
    Write-Host 'Removed the MinuxKey keyboard from Vietnamese.'
}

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
