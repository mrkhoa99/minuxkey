<#
.SYNOPSIS
    The per-user half of installing or removing MinuxKey: the language list and, if asked, the
    "default keyboard" settings (specs/013-windows-installer, contracts/user-setup.md).

.DESCRIPTION
    Changes only the current user's settings (HKCU), so it needs no administrator rights. The
    installer runs it as the signed-in user (Inno Setup's runasoriginaluser); the developer
    scripts (dev-install.ps1, dev-uninstall.ps1) run it too, so there is one copy of this logic.

        user-setup.ps1 -Install                 # add MinuxKey under Vietnamese
        user-setup.ps1 -Install -MakeDefault    # ... and keep it after sign-in, unlock and UAC
        user-setup.ps1 -Uninstall               # undo what -Install and -MakeDefault changed

    -MakeDefault changes three Windows settings (012 research R10, found on a real PC):
    - "Override for default input method" → MinuxKey;
    - "Let me use a different input method for each app window" → on. Without it, the sign-in
      screen, the lock screen and the UAC prompt (where no input method can run) switch every app
      to English, and Windows keeps that;
    - Windows' "Switch Keyboard Layout" hot key (Ctrl+Shift) → Not Assigned, or it takes
      MinuxKey's VI/EN shortcut once per-window input is on.
    It notes in HKCU\Software\MinuxKey which of them it changed, so -Uninstall puts back only
    those. Running any mode twice is safe.

    Never reads typed text; no network.
#>
[CmdletBinding(DefaultParameterSetName = 'Install')]
param(
    [Parameter(ParameterSetName = 'Install', Mandatory)] [switch]$Install,
    [Parameter(ParameterSetName = 'Install')] [switch]$MakeDefault,
    [Parameter(ParameterSetName = 'Uninstall', Mandatory)] [switch]$Uninstall
)
$ErrorActionPreference = 'Stop'

# MinuxKey's identity (012 contracts/tip.md): Vietnamese (042A), its COM class and profile.
$InputTip = '042A:{6176EC9D-CECE-41CF-BCE5-05C47D5DAECE}{A486F0D5-12E4-4619-8AC5-F3D661682E09}'
# MinuxKey's own settings key, which also holds the install record (013 data-model.md).
$SettingsKey = 'HKCU:\Software\MinuxKey'
$OverrideKey = 'HKCU:\Control Panel\International\User Profile'
$ToggleKey = 'HKCU:\Keyboard Layout\Toggle'
$RunKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'

function Get-Value([string]$Path, [string]$Name) {
    # The value, or $null when the key or the value doesn't exist.
    $item = Get-ItemProperty -Path $Path -Name $Name -ErrorAction SilentlyContinue
    if ($item) { $item.$Name } else { $null }
}

function Set-Value([string]$Path, [string]$Name, $Value, [string]$Type = 'String') {
    # (New-Item -Force would empty an existing key, so create it only if it's missing.)
    if (-not (Test-Path $Path)) { New-Item $Path | Out-Null }
    Set-ItemProperty -Path $Path -Name $Name -Value $Value -Type $Type
}

function Update-LanguageHotkeys {
    # Tells Windows to reread the input-language hot keys (SPI_SETLANGTOGGLE), as Settings does.
    if (-not ('MinuxKeySetup.User32' -as [type])) {
        Add-Type -Namespace MinuxKeySetup -Name User32 -MemberDefinition '[DllImport("user32.dll")] public static extern bool SystemParametersInfo(uint action, uint param, System.IntPtr value, uint flags);'
    }
    [void][MinuxKeySetup.User32]::SystemParametersInfo(0x5B, 0, [IntPtr]::Zero, 2)
}

function Install-Keyboard {
    $languages = Get-WinUserLanguageList
    $vietnamese = $languages | Where-Object LanguageTag -eq 'vi'
    if (-not $vietnamese) {
        # Add Vietnamese at the end (the display language and the order stay as they are), with
        # MinuxKey as its only keyboard: Windows would otherwise add its own Vietnamese keyboard,
        # and Ctrl+Shift would switch between the two (012 device test).
        $languages.Add('vi')
        $vietnamese = $languages | Where-Object LanguageTag -eq 'vi'
        $vietnamese.InputMethodTips.Clear()
        Set-Value $SettingsKey 'AddedVietnamese' 1 'DWord'
    }
    if ($vietnamese.InputMethodTips -notcontains $InputTip) {
        $vietnamese.InputMethodTips.Add($InputTip)
        Set-WinUserLanguageList $languages -Force
        Write-Host 'Added the MinuxKey keyboard under Vietnamese.'
    }
}

function Set-DefaultKeyboard {
    # The same as choosing MinuxKey under "Override for default input method".
    Set-WinDefaultInputMethodOverride -InputTip $InputTip

    # Per-window input. Set-WinLanguageBarOption sets both of its switches, so pass the language
    # bar one through unchanged.
    $options = Get-WinLanguageBarOption
    if (-not $options.IsLegacySwitchingMode) {
        Set-WinLanguageBarOption -UseLegacySwitchMode -UseLegacyLanguageBar:$options.IsLegacyLanguageBar
        Set-Value $SettingsKey 'TurnedOnPerWindowInput' 1 'DWord'
    }

    # Windows' "Switch Keyboard Layout" hot key → Not Assigned ('3'). The first value seen is the
    # one to restore ('' = Windows' default), so an existing record is never overwritten.
    $layoutHotkey = [string](Get-Value $ToggleKey 'Layout Hotkey')
    if ($layoutHotkey -ne '3') {
        if ($null -eq (Get-Value $SettingsKey 'PreviousLayoutHotkey')) {
            Set-Value $SettingsKey 'PreviousLayoutHotkey' $layoutHotkey
        }
        Set-Value $ToggleKey 'Layout Hotkey' '3'
        Update-LanguageHotkeys
    }
    Write-Host 'MinuxKey is your default keyboard, kept after sign-in, unlock and UAC prompts.'
    Write-Host 'Each app window keeps its own keyboard; Windows'' Ctrl+Shift keyboard switch is off.'
}

function Remove-All {
    # The default input method, if it still names MinuxKey (otherwise the user changed it).
    if ((Get-Value $OverrideKey 'InputMethodOverride') -eq $InputTip) {
        Remove-ItemProperty -Path $OverrideKey -Name 'InputMethodOverride'
        Write-Host 'MinuxKey is no longer the default input method.'
    }

    # Per-window input, only if -MakeDefault turned it on.
    if ((Get-Value $SettingsKey 'TurnedOnPerWindowInput') -eq 1) {
        $options = Get-WinLanguageBarOption
        Set-WinLanguageBarOption -UseLegacySwitchMode:$false -UseLegacyLanguageBar:$options.IsLegacyLanguageBar
        Remove-ItemProperty -Path $SettingsKey -Name 'TurnedOnPerWindowInput'
        Write-Host 'Turned off "a different input method for each app window" again.'
    }

    # The layout hot key, only if -MakeDefault changed it and it's still unassigned.
    $previous = Get-Value $SettingsKey 'PreviousLayoutHotkey'
    if ($null -ne $previous) {
        if ([string](Get-Value $ToggleKey 'Layout Hotkey') -eq '3') {
            if ($previous) {
                Set-Value $ToggleKey 'Layout Hotkey' $previous
            } else {
                Remove-ItemProperty -Path $ToggleKey -Name 'Layout Hotkey' -ErrorAction SilentlyContinue
            }
            Update-LanguageHotkeys
            Write-Host 'Put back Windows'' "Switch Keyboard Layout" hot key.'
        }
        Remove-ItemProperty -Path $SettingsKey -Name 'PreviousLayoutHotkey'
    }

    # The keyboard itself. Vietnamese goes too if -Install added it and nothing else uses it.
    $languages = Get-WinUserLanguageList
    $vietnamese = $languages | Where-Object LanguageTag -eq 'vi'
    if ($vietnamese -and ($vietnamese.InputMethodTips -contains $InputTip)) {
        [void]$vietnamese.InputMethodTips.Remove($InputTip)
        $addedVietnamese = (Get-Value $SettingsKey 'AddedVietnamese') -eq 1
        if ($addedVietnamese -and $vietnamese.InputMethodTips.Count -eq 0 -and $languages.Count -gt 1) {
            [void]$languages.Remove($vietnamese)
        }
        Set-WinUserLanguageList $languages -Force
        Write-Host 'Removed the MinuxKey keyboard.'
    }
    if ($null -ne (Get-Value $SettingsKey 'AddedVietnamese')) {
        Remove-ItemProperty -Path $SettingsKey -Name 'AddedVietnamese'
    }
}

try {
    if ($Install) {
        Install-Keyboard
        if ($MakeDefault) { Set-DefaultKeyboard }
    } else {
        Remove-All
    }
    # A sign-in entry from an earlier developer build (rundll32 …,ActivateForSession), which
    # the DLL no longer has.
    Remove-ItemProperty -Path $RunKey -Name 'MinuxKey' -ErrorAction SilentlyContinue
    exit 0
} catch {
    [Console]::Error.WriteLine("user-setup.ps1: $_")
    exit 1
}
