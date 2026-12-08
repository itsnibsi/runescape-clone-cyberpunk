# Format, lint, tests and content checks. One line per step; a step's output is shown only when it fails.
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot)
$failed = $false
try {
    $steps = [ordered]@{
        'fmt'           = @('fmt', '--all', '--', '--check')
        'clippy'        = @('clippy', '--workspace', '--all-targets', '--', '-D', 'warnings')
        'test'          = @('test', '--workspace')
        'content-check' = @('run', '-p', 'content-check')
    }
    foreach ($name in $steps.Keys) {
        $arguments = $steps[$name]
        $output = & cargo @arguments 2>&1
        if ($LASTEXITCODE -eq 0) {
            "ok    $name"
        }
        else {
            "FAIL  $name"
            $output | ForEach-Object { "$_" }
            $failed = $true
        }
    }
}
finally {
    Pop-Location
}
exit [int]$failed
