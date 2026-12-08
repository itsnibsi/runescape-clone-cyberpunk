# Verified versions (2026-12-06)

| Item | Version | Notes |
|---|---|---|
| Rust | 1.98.1 (MSRV 1.95 from sysinfo; 1.94 from gdext/sqlx) | edition 2024 |
| Godot | 4.7.2-stable | local: `D:\Tools\Godot-4.7.2\` (not committed). 4.8 is still in development |
| godot (gdext) | 0.5.6, feature `api-4-7` | |
| mlua | 0.12.3, features `luau`, `vendored` | needs a C++ compiler (MSVC on Windows); `send` so the world can move to the tick thread |
| luau-lsp | 1.70.1 | type-checks content scripts in CI (pinned by SHA-256); optional locally |
| sqlx | 0.9.1, `runtime-tokio`, `sqlite`, `migrate`, `macros` | `macros` only for `migrate!`; no `query!` macros |
| tokio | 1.54.1 | features: `rt-multi-thread`, `macros`, `net`, `time`, `signal`, `sync` `io-util` |
| tracing | 0.1.44 | |
| tracing-subscriber | 0.3, feature `env-filter` | `RUST_LOG` filtering; logs go to stderr |
| postcard | 1.2.0 (`use-std`) | 2.0 is only an RC, see ADR 0002 |
| serde | 1.x (`derive`) | |
| thiserror | 2.0.21 | |
| sysinfo | 0.40.5, no default features, `system` | processor and memory use for the dev view (checked 2026-12-08) |
| toml | 1.2.3 | content definitions and the id lock (checked 2026-12-07) |
| serde_json | 1.0.157 | character snapshots |
| tempfile | 3.27.0 (dev only) | temporary database files in tests |
| rand | 0.10.4 (dev only) | extension trait is `RngExt` in 0.10 |
| actions/checkout | v7 (Node 24) | v4 used Node 20 |
| Swatinem/rust-cache | v2 (Node 24) | |

Godot 4.8 (checked 2026-12-06): RC 1 has shipped but stable is not announced, so we stay on 4.7.2. Read the
migration guide before moving.

Local Godot smoke test (after `cargo build -p client-ext`):
`Godot_v4.7.2-stable_win64_console.exe --headless --path client -- --quit-after-smoke` prints `EXT_OK:<display name>`.

CI runs the same smoke test (`godot-smoke` job) with Godot downloads pinned by SHA-512: Linux on PRs, all three OSes on
pushes to `main`.
