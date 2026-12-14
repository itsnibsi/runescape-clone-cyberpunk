---
paths:
  - "**/*.rs"
---
# Rust code

Read AGENTS.md, docs/engineering/quality-bar.md and the relevant design doc before making non-trivial changes.

- Keep world simulation deterministic, synchronous and tick-stepped. Do not read wall-clock time or perform socket/database IO inside the world step.
- Keep shared limited to code genuinely shared by server and client extension. Keep client-ext::session pure Rust; isolate Godot API work in the GDExtension-facing layer.
- Validate untrusted data at ingress. Server-side checks remain authoritative for ownership, reach, counts, timing and permissions.
- Prefer domain types, explicit error handling and narrow module APIs. Avoid runtime panics, needless clones, broad allow attributes and speculative abstractions.
- Any unsafe block needs a local // SAFETY: rationale and tests that exercise its contract.
- Gameplay logic: tests first where practical, using seeded RNG and server::harness::TestWorld. Cover refusal paths and deterministic outcomes, not only the happy path.
- Changes to protocol, save snapshots, item ownership/economy or tick order are risky. Follow the relevant protocol.md / saves.md rule and update the corresponding technical history.
- Run cargo fmt --all -- --check, cargo clippy --workspace --all-targets -- -D warnings, focused tests and ultimately pwsh tools/check.ps1.
