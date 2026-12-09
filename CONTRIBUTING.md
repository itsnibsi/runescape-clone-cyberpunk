# Contributing

This project is being built as a focused, playable vertical slice. Contributions should improve that slice without widening scope or adding process for its own sake.

## Start here

1. Read [AGENTS.md](AGENTS.md) for repository-wide engineering rules.
2. Read [CLAUDE.md](CLAUDE.md) for product vision and creative constraints.
3. Check [the M1 roadmap](docs/plans/m1-roadmap.md) and [the backlog](docs/backlog.md) before proposing work.
4. Read the relevant design document and [system map](docs/tech/system-map.md).

## Local setup and checks

Use the Rust toolchain, PowerShell 7 (pwsh), and the Godot version recorded in [verified versions](docs/tech/versions.md). Build the extension and server before launching the client:

~~~powershell
cargo build -p server -p client-ext
~~~

Run the standard local gate from the repository root:

~~~powershell
pwsh tools/check.ps1
~~~

This checks Rust formatting, Clippy, workspace tests and content. Luau analysis and Godot headless smoke tests are separate; use the exact commands in [the quality gates](docs/engineering/quality-gates.md) and [the command reference](docs/tech/commands.md).

## Change process

- Small, obvious fixes can be made directly on a focused branch.
- Features and risky changes need a short plan and approval before implementation. See [the workflow](docs/engineering/workflow.md).
- Do not push directly to main; open a pull request for non-trivial changes.
- Update docs and tests in the same change as behavior.
- Do not mark roadmap items complete until their acceptance criteria are met.

## Non-negotiables

The server is authoritative; the world tick is deterministic; protocol enums are append-only; saves migrate forward; item movements are transactional and audited; stable content IDs are managed by content-check; third-party assets are licence-logged. Details and test expectations are in [the quality bar](docs/engineering/quality-bar.md).
