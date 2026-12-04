<#
.SYNOPSIS
    CI's installer test (specs/013-windows-installer, research R6, contracts/release.md): silent
    install, checks, a second install (repair), checks, silent uninstall, checks that everything
    is gone and the user's Windows settings are back to what they were.

.DESCRIPTION
    Runs on GitHub's x64 (windows-2025) and Arm64 (windows-11-arm) runners, as an administrator:

        scripts\windows\ci-installer-test.ps1 -Setup <MinuxKey-x.y.z-setup.exe> -ToolsDir <folder>

    -ToolsDir holds load-tip.exe for each Rust target (<target>\load-tip.exe). Writes the Inno
    Setup logs to $env:RUNNER_TEMP\minuxkey-*.log. Never types or reads text.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)] [string]$Setup,
    [Parameter(Mandatory)] [string]$ToolsDir
)
$ErrorActionPreference = 'Stop'

$Clsid = '{6176EC9D-CECE-41CF-BCE5-05C47D5DAECE}'
$ProfileGuid = '{A486F0D5-12E4-4619-8AC5-F3D661682E09}'
$InputTip = "042A:$Clsid$ProfileGuid"
$InstallDir = Join-Path $env:ProgramFiles 'MinuxKey'
$logDir = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [IO.Path]::GetTempPath() }

$arm64 = [Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq 'Arm64'
$nativeFolder = if ($arm64) { 'arm64' } else { 'x64' }
# The app architectures this PC runs, as Rust targets of load-tip.
$targets = if ($arm64) {
    'aarch64-pc-windows-msvc', 'x86_64-pc-windows-msvc', 'i686-pc-windows-msvc'
} else {
    'x86_64-pc-windows-msvc', 'i686-pc-windows-msvc'
}
Write-Host "PC: $(if ($arm64) { 'Arm64' } else { 'x64' }); installer: $Setup"

function Assert([bool]$Condition, [string]$What) {
    if (-not $Condition) { throw "FAILED: $What" }
    Write-Host "ok: $What"
}

# The COM class's registered DLL in the 64-bit or 32-bit registry view ($null if missing).
function Get-InprocServer([Microsoft.Win32.RegistryView]$View) {
    $hklm = [Microsoft.Win32.RegistryKey]::OpenBaseKey('LocalMachine', $View)
    $key = $hklm.OpenSubKey("SOFTWARE\Classes\CLSID\$Clsid\InprocServer32")
    if ($key) { $key.GetValue('') } else { $null }
}

function Test-ProfileRegistered {
    Test-Path "HKLM:\SOFTWARE\Microsoft\CTF\TIP\$Clsid\LanguageProfile\0x0000042a\$ProfileGuid"
}

# Per-user state, read with Windows PowerShell (the International cmdlets the installer uses).
function Get-UserState {
    $json = powershell.exe -NoProfile -Command @'
# (Get-WinUserLanguageList writes the whole list as one object: assign it first, so the pipe
# goes through each language.)
$languages = Get-WinUserLanguageList
$vi = $languages | Where-Object LanguageTag -eq 'vi'
$toggle = Get-ItemProperty 'HKCU:\Keyboard Layout\Toggle' -Name 'Layout Hotkey' -ErrorAction SilentlyContinue
[pscustomobject]@{
    Tips = @(if ($vi) { $vi.InputMethodTips } else { @() })
    Override = [string](Get-WinDefaultInputMethodOverride).InputMethodTip
    PerWindow = (Get-WinLanguageBarOption).IsLegacySwitchingMode
    LayoutHotkey = if ($toggle) { [string]$toggle.'Layout Hotkey' } else { $null }
} | ConvertTo-Json -Compress
'@
    if ($LASTEXITCODE -ne 0) { throw 'Reading the user settings failed.' }
    $json | ConvertFrom-Json
}

function Invoke-Silently([string]$Exe, [string]$Log, [string[]]$Extra = @()) {
    $arguments = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=`"$(Join-Path $logDir $Log)`"") + $Extra
    $process = Start-Process $Exe -ArgumentList $arguments -Wait -PassThru
    Assert ($process.ExitCode -eq 0) "$([IO.Path]::GetFileName($Exe)) $($Extra -join ' ') exited with 0 (got $($process.ExitCode))"
}

function Test-Installed([string]$When) {
    Write-Host "--- checks: $When"
    Assert (Test-ProfileRegistered) 'the TSF profile is registered'
    Assert ((Get-InprocServer 'Registry64') -eq (Join-Path $InstallDir "$nativeFolder\minuxkey.dll")) "64-bit apps load $nativeFolder\minuxkey.dll"
    Assert ((Get-InprocServer 'Registry32') -eq (Join-Path $InstallDir 'x86\minuxkey.dll')) '32-bit apps load x86\minuxkey.dll'
    $state = Get-UserState
    Write-Host "User settings: $($state | ConvertTo-Json -Compress)"
    powershell.exe -NoProfile -Command 'Get-WinUserLanguageList | Format-Table LanguageTag, InputMethodTips -AutoSize | Out-String -Width 200'
    Assert ($state.Tips -contains $InputTip) 'MinuxKey is in the user''s Vietnamese keyboards'
    Assert ($state.Override -eq $InputTip) 'MinuxKey is the default input method (checkbox ticked in silent installs)'
    Assert ($state.PerWindow -eq $true) 'each window keeps its own keyboard'
    Assert ($state.LayoutHotkey -eq '3') 'Windows'' Ctrl+Shift layout hot key is off'
    foreach ($target in $targets) {
        & (Join-Path $ToolsDir "$target\load-tip.exe")
        Assert ($LASTEXITCODE -eq 0) "MinuxKey loads in a $target process"
    }
}

$before = Get-UserState
Write-Host "Before: $($before | ConvertTo-Json -Compress)"

Invoke-Silently $Setup 'minuxkey-install.log'
Test-Installed 'after install'

Invoke-Silently $Setup 'minuxkey-repair.log'
Test-Installed 'after installing again (repair)'

Invoke-Silently (Join-Path $InstallDir 'unins000.exe') 'minuxkey-uninstall.log'
# The uninstaller hands over to a copy of itself in a temp folder; wait for it to finish.
$deadline = (Get-Date).AddSeconds(60)
while ((Test-Path $InstallDir) -and (Get-Date) -lt $deadline) { Start-Sleep -Seconds 2 }

Write-Host '--- checks: after uninstall'
# A DLL that a running process still has loaded (on a desktop, Windows may load the default
# keyboard into its own processes) can't be deleted now: the uninstaller queues it for deletion
# at the next restart (FR-007). So every file still there must be in that queue.
$leftovers = @(Get-ChildItem $InstallDir -Recurse -File -ErrorAction SilentlyContinue)
if ($leftovers.Count -gt 0) {
    # Windows keeps the queue in PendingFileRenameOperations (and, on newer versions, also
    # PendingFileRenameOperations2), as \??\<path> entries.
    $sessionManager = Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager'
    $pending = @($sessionManager.PendingFileRenameOperations) + @($sessionManager.PendingFileRenameOperations2) |
        Where-Object { $_ } | ForEach-Object { $_ -replace '^\\\?\?\\', '' }
    Write-Host "Queued for the next restart: $($pending -join '; ')"
    foreach ($file in $leftovers) {
        Write-Host "still there: $($file.FullName)"
        $queued = $pending | Where-Object { $_ -ieq $file.FullName -or (Split-Path $_ -Leaf) -ieq $file.Name }
        Assert ([bool]$queued) "$($file.Name) is queued for deletion at the next restart"
    }
} else {
    Assert $true "$InstallDir is empty or gone"
}
Assert (-not (Test-ProfileRegistered)) 'the TSF profile is gone'
Assert ($null -eq (Get-InprocServer 'Registry64')) 'the 64-bit COM class is gone'
Assert ($null -eq (Get-InprocServer 'Registry32')) 'the 32-bit COM class is gone'
$after = Get-UserState
Write-Host "After: $($after | ConvertTo-Json -Compress)"
Assert ($after.Tips -notcontains $InputTip) 'MinuxKey is no longer in the language list'
Assert ($after.Override -ne $InputTip) 'MinuxKey is no longer the default input method'
Assert ($after.PerWindow -eq $before.PerWindow) 'per-window input is as before'
Assert ($after.LayoutHotkey -eq $before.LayoutHotkey) 'the layout hot key is as before'
Write-Host 'Installer test passed.'
exit 0
