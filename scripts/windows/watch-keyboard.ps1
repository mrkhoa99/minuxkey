<#
.SYNOPSIS
    Logs which keyboard the front window uses, for a few minutes after sign-in (diagnostics).

.DESCRIPTION
    Every 0.3 s, reads the keyboard layout of the foreground window's thread and writes a line
    when it changes: time, layout (e.g. 0409042A = Vietnamese, 04090409 = English) and the
    app's process name. It never reads keys or text.

    Log: %LOCALAPPDATA%\MinuxKey\keyboard-watch.log (replaced on each run). With -KeepLogs, each
    run writes keyboard-watch-<date>-<time>.log instead and only the newest 20 are kept, for a
    watcher that runs at every sign-in until the problem shows up again.

    Run it from a normal PowerShell window, not from a packaged app's terminal (such as the
    Claude app's): Windows gives packaged apps their own copy of %LOCALAPPDATA% and HKCU, so
    the log would land in that copy.
#>
[CmdletBinding()]
param([int]$Seconds = 180, [switch]$KeepLogs)

Add-Type -Namespace MinuxKeyDiag -Name User32 -MemberDefinition @'
[DllImport("user32.dll")] public static extern System.IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(System.IntPtr window, out uint processId);
[DllImport("user32.dll")] public static extern System.IntPtr GetKeyboardLayout(uint threadId);
'@

$dir = Join-Path $env:LOCALAPPDATA 'MinuxKey'
New-Item -ItemType Directory -Force $dir | Out-Null
$start = Get-Date
if ($KeepLogs) {
    $log = Join-Path $dir "keyboard-watch-$($start.ToString('yyyyMMdd-HHmmss')).log"
    Get-ChildItem $dir -Filter 'keyboard-watch-*.log' | Sort-Object Name -Descending |
        Select-Object -Skip 19 | Remove-Item
} else {
    $log = Join-Path $dir 'keyboard-watch.log'
}
"watch started $($start.ToString('HH:mm:ss.fff')), boot $((Get-CimInstance Win32_OperatingSystem).LastBootUpTime.ToString('HH:mm:ss'))" |
    Set-Content -Encoding utf8 $log

$last = ''
while (((Get-Date) - $start).TotalSeconds -lt $Seconds) {
    $processId = 0
    $window = [MinuxKeyDiag.User32]::GetForegroundWindow()
    $thread = [MinuxKeyDiag.User32]::GetWindowThreadProcessId($window, [ref]$processId)
    $layout = '{0:X8}' -f [MinuxKeyDiag.User32]::GetKeyboardLayout($thread).ToInt64()
    $name = (Get-Process -Id $processId -ErrorAction SilentlyContinue).ProcessName
    $now = "$layout $name"
    if ($now -ne $last) {
        "$((Get-Date).ToString('HH:mm:ss.fff')) $now" | Add-Content -Encoding utf8 $log
        $last = $now
    }
    Start-Sleep -Milliseconds 300
}
"watch ended $((Get-Date).ToString('HH:mm:ss.fff'))" | Add-Content -Encoding utf8 $log
