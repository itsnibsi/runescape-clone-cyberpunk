# Deprecated shim: use `cargo run -q -p studio -- godot <mode> ...` (docs/tech/commands.md).
# PowerShell cuts `--cmd=::spawn dog` at the colon and joins `--at=41,12` with a space; pass those quoted when calling studio directly.
Push-Location (Split-Path $PSScriptRoot)
try { & cargo run -q -p studio -- godot @args; exit $LASTEXITCODE } finally { Pop-Location }
