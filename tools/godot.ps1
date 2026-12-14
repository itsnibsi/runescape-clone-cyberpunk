# Runs Godot headless for a check and stops at the first sign of trouble instead of waiting for a watchdog.
#   pwsh tools/godot.ps1 scripts   every script compiles (about a second; run this first)
#   pwsh tools/godot.ps1 ui|login|gallery|world|smoke
#   pwsh tools/godot.ps1 shot <absolute .png path> [extra game args, e.g. --fight --at=41,12]   (opens a window, 1920x1080;
#       --window=WxH changes that; --crop=x,y,w,h and --around=self|npc/<key>|ui/<window>|x,y save only part of the picture)
# Prints one line on success; on failure the output so far, with the first error last. Exit code 0 or 1.
[CmdletBinding(PositionalBinding = $false)]
param(
    [Parameter(Mandatory, Position = 0)][ValidateSet('scripts', 'smoke', 'ui', 'login', 'gallery', 'world', 'shot')][string]$Mode,
    [Parameter(ValueFromRemainingArguments)][string[]]$Rest,
    [int]$TimeoutSeconds = 0
)
$root = Split-Path $PSScriptRoot
$godot = if ($env:GODOT) { $env:GODOT } else { 'D:\Tools\Godot-4.7.2\Godot_v4.7.2-stable_win64_console.exe' }
$server = '--server=../target/debug/server.exe'
$window = '1920x1080'
foreach ($a in $Rest) { if ($a -like '--window=*') { $window = $a.Substring(9) } }
# PowerShell also cuts `--cmd=::spawn dog` at the colon; a piece with no `--` of its own belongs to the flag before it.
$joined = [System.Collections.Generic.List[string]]::new()
foreach ($a in $Rest) {
    if ($joined.Count -ge 2 -and $a -notlike '--*' -and $joined[$joined.Count - 1] -like '--*=*') { $joined[$joined.Count - 1] += ':' + $a }
    else { $joined.Add($a) }
}
$Rest = @($joined | Where-Object { $_ -notlike '--window=*' })
# PowerShell turns `--at=41,12` into `--at=41 12`; put the commas back in plain number lists.
$Rest = @($Rest | ForEach-Object { if ($_ -match '^--[\w-]+=[-\d. ]+$') { $_ -replace ' ', ',' } else { $_ } })
$spec = switch ($Mode) {
    'scripts' { @{ args = @('-s', 'res://tools/check_scripts.gd'); ok = 'SCRIPTS_OK'; limit = 60 } }
    'smoke'   { @{ args = @('--', '--quit-after-smoke'); ok = 'EXT_OK'; limit = 60 } }
    'ui'      { @{ args = @('--', '--quit-after-ui-smoke'); ok = 'UI_OK'; limit = 90 } }
    'login'   { @{ args = @('--', '--quit-after-login-smoke'); ok = 'LOGIN_OK'; limit = 90 } }
    'gallery' { @{ args = @('--', '--quit-after-gallery-smoke'); ok = 'GALLERY_OK'; limit = 90 } }
    'world'   { @{ args = @('--', '--quit-after-world-smoke', $server); ok = 'WORLD_OK'; limit = 260 } }
    'shot'    { @{ args = @('--resolution', $window, '--', "--screenshot=$($Rest[0])", $server) + $Rest[1..99]; ok = $null; limit = 90; headed = $true } }
}
if ($TimeoutSeconds -gt 0) { $spec.limit = $TimeoutSeconds }
$arguments = @('--path', (Join-Path $root 'client'))
if (-not $spec.headed) { $arguments += '--headless' }
$arguments += $spec.args

$info = [System.Diagnostics.ProcessStartInfo]::new($godot)
foreach ($a in $arguments) { $info.ArgumentList.Add($a) }
$info.RedirectStandardOutput = $true
$info.RedirectStandardError = $true
$info.UseShellExecute = $false
$lines = [System.Collections.Concurrent.ConcurrentQueue[string]]::new()
$process = [System.Diagnostics.Process]::new()
$process.StartInfo = $info
$handler = { if ($null -ne $EventArgs.Data) { $Event.MessageData.Enqueue($EventArgs.Data) } }
$subs = @(
    Register-ObjectEvent $process OutputDataReceived -Action $handler -MessageData $lines
    Register-ObjectEvent $process ErrorDataReceived -Action $handler -MessageData $lines
)
$null = $process.Start()
$process.BeginOutputReadLine()
$process.BeginErrorReadLine()

$bad = 'SCRIPT ERROR|Parse Error|SMOKE_FAIL|SCRIPTS_FAIL|^ERROR:|_FAIL'
$seen = [System.Collections.Generic.List[string]]::new()
$clock = [System.Diagnostics.Stopwatch]::StartNew()
$verdict = $null
while ($null -eq $verdict) {
    $line = $null
    while ($lines.TryDequeue([ref]$line)) {
        $seen.Add($line)
        if ($line -match $bad) { $verdict = "FAIL  $Mode (first error after $([int]$clock.Elapsed.TotalSeconds) s)"; break }
        if ($spec.ok -and $line -match $spec.ok) { $verdict = "ok    $Mode  $line ($([int]$clock.Elapsed.TotalSeconds) s)"; break }
    }
    if ($null -ne $verdict) { break }
    if ($process.HasExited -and $lines.IsEmpty) {
        $verdict = if ($Mode -eq 'shot' -and $process.ExitCode -eq 0) { "ok    shot ($([int]$clock.Elapsed.TotalSeconds) s) $((@($seen | Where-Object { $_ -like '*CROP:*' -or $_ -like '*SHOT:*' }) | Select-Object -Last 2) -join ' ')" } else { "FAIL  $Mode (exited with $($process.ExitCode) and no result)" }
        break
    }
    if ($clock.Elapsed.TotalSeconds -gt $spec.limit) { $verdict = "FAIL  $Mode (no result in $($spec.limit) s)"; break }
    Start-Sleep -Milliseconds 50
}
if (-not $process.HasExited) { $process.Kill($true) }
$subs | ForEach-Object { Unregister-Event -SubscriptionId $_.Id }
if ($verdict.StartsWith('FAIL')) {
    $seen | Select-Object -Last 25 | ForEach-Object { "  $_" }
    $verdict
    exit 1
}
$verdict
exit 0
