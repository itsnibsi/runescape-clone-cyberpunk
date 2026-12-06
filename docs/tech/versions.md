# Verified versions (2026-12-06)

| Item | Version | Notes |
|---|---|---|
| Rust | 1.98.1 (MSRV 1.94 from gdext/sqlx) | edition 2024 |
| Godot | 4.7.2-stable | local: `D:\Tools\Godot-4.7.2\` (not committed). 4.8 is still in development |
| godot (gdext) | 0.5.6, feature `api-4-7` | |
| mlua | 0.12.3, features `luau`, `vendored` | needs a C++ compiler (MSVC on Windows) |
| sqlx | 0.9.1, `runtime-tokio`, `sqlite`, `migrate`, `macros` | `macros` only for `migrate!`; no `query!` macros |
| tokio | 1.54.1 | |
| tracing | 0.1.44 | |
| postcard | 1.x | 2.0 is only an RC, see ADR 0002 |

Local Godot smoke test (after `cargo build -p client-ext`):
`Godot_v4.7.2-stable_win64_console.exe --headless --path client -- --quit-after-smoke` prints `EXT_OK:<display name>`.
