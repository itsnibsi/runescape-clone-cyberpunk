# Deprecated shim: use `cargo run -q -p studio -- check` (docs/tech/commands.md).
Push-Location (Split-Path $PSScriptRoot)
try { & cargo run -q -p studio -- check @args; exit $LASTEXITCODE } finally { Pop-Location }
