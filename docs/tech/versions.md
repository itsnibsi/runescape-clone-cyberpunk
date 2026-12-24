# Verified versions (2026-12-15)

| Item | Version | Notes |
|---|---|---|
| Rust | 1.100.1 (CI pinned; MSRV 1.95 from sysinfo; 1.94 from gdext/sqlx) | edition 2024 |
| Godot | 4.8-stable (CI pinned; local `GODOT` must name the 4.8 console exe) | `project.godot` says `"4.8"`; the API level stays 4.7 until `gdext` adds `api-4-8` (ADR 0025) |
| godot (gdext) | 0.5.6, feature `api-4-7` | Latest on crates.io; `compatibility_minimum = 4.7` runs on 4.8 |
| mlua | 0.12.3, features `luau`, `vendored` | needs a C++ compiler (MSVC on Windows); `send` so the world can move to the tick thread |
| rust-analyzer | toolchain component (`rustup component add rust-analyzer`) | for the project's `rust-analyzer-lsp` Claude Code plugin (`.claude/settings.json`) |
| cargo-deny | 0.22.3 | advisories, licences, bans, sources (`deny.toml`); CI job `deny` (pinned by SHA-256); optional locally |
| luau-lsp | 1.71.0 | type-checks content scripts in CI (pinned by SHA-256); optional locally |
| cargo-nextest | 0.9.152 | isolated Rust test runner in CI (pinned by SHA-256); paired with `cargo test --doc` |
| insta | 1.49.0 (dev only) | snapshot testing for shared data, schemas, and diagnostics |
| proptest | 1.12.0 (dev only) | property-based testing and shrinking |
| schemars | 1.2.3 (optional, `shared` feature `schema`) | JSON Schemas of the content TOML, made by `content-check`; not in the server or client builds |
| taplo | 0.10.0 | TOML formatting (`taplo.toml`) and schema checks (`studio check` passes `--schema`; `[[rule]]` in `taplo.toml` cannot associate schemas) (pinned by SHA-256) |
| StyLua | 2.7.0 | Luau formatting (`.stylua.toml`) checked in CI (pinned by SHA-256) |
| sqlx | 0.9.1, `runtime-tokio`, `sqlite`, `migrate`, `macros` | `macros` only for `migrate!`; no `query!` macros |
| tokio | 1.54.1 | features: `rt-multi-thread`, `macros`, `net`, `time`, `signal`, `sync`, `io-util` |
| tracing | 0.1.44 | |
| tracing-subscriber | 0.3.23, feature `env-filter` | `RUST_LOG` filtering; logs go to stderr |
| postcard | 1.2.0 (`use-std`) | 2.0 is only an RC, see ADR 0002 |
| serde | 1.0.230 (`derive`) | 1.0.229 was yanked (found by cargo-deny, 2026-12-15) |
| rustls | 0.23.49, `aws_lc_rs`, `std` | TLS 1.3 only; the `ring` provider is deprecated (checked 2026-12-24) |
| tokio-rustls | 0.26.6, `aws_lc_rs` | the server's side (checked 2026-12-24) |
| webpki-roots | 1.0.12 | the public certificate authorities, for the client (checked 2026-12-24) |
| argon2 | 0.6.0 | password hashes (checked 2026-12-24) |
| rcgen | 0.14.12 (dev only) | certificates for tests (checked 2026-12-24) |
| thiserror | 2.0.21 | |
| sysinfo | 0.40.5, no default features, `system` | processor and memory use for the dev view (checked 2026-12-08) |
| toml | 1.2.3 | content definitions and the id lock (checked 2026-12-07) |
| toml_edit | 0.25.21 | the data editor changes content files in place, keeping comments and order (checked 2026-12-22) |
| serde_json | 1.0.157 | character snapshots |
| tempfile | 3.27.0 (dev only) | temporary database files in tests |
| rand | 0.10.4 (dev only) | extension trait is `RngExt` in 0.10 |
| actions/checkout | v7 (Node 24) | v4 used Node 20 |
| Swatinem/rust-cache | v2 (Node 24) | |

`GdUnit4`: compatibility with Godot 4.8 stable remains to be verified in the UI Inspector plan before making it mandatory in CI.

Local Godot smoke test (after `cargo build -p client-ext`):
`<Godot console binary> --headless --path client -- --quit-after-smoke` prints `EXT_OK:<display name>`.

CI runs the full smoke suite (`godot-smoke` job) on Godot 4.8-stable (pinned by SHA-512): Linux on PRs, Linux and Windows on pushes to `main`. macOS is not in CI (ADR 0020).
