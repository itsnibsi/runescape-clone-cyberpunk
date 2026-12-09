# Repository guidance for coding agents

This is the tool-neutral entry point for automated contributors. Read it before changing the repository. Claude-specific path rules live in .claude/rules/; CLAUDE.md adds product vision and creative direction. Humans can start with CONTRIBUTING.md.

## Product constraints

Build the first playable vertical slice before expanding scope. The current milestone, accepted sequence and status live in docs/plans/m1-roadmap.md; do not maintain a second checklist. Park out-of-scope ideas in docs/backlog.md.

The game takes inspiration from RuneScape's broad genre and interaction model, but all setting, lore, dialogue, art, models, maps, music, sound and other authored expression must be original. Follow CLAUDE.md for the creative pillars and user-owned decisions. Do not invent or silently settle names, lore, tone or major game-feel choices.

## Architecture invariants

These are constraints, not suggestions. Read docs/tech/system-map.md before changing system boundaries.

- **Authority:** the Rust server owns all gameplay state, validation and outcomes. The Godot client sends intents and renders state; optimistic presentation must be correctable by the server. Single-player uses the same server binary as online play.
- **Simulation:** the world advances in fixed 100 ms ticks, in the documented order (docs/tech/tick-order.md). Gameplay time is whole ticks, not wall-clock time. Keep the world step deterministic for the same state, inputs and seed. All gameplay randomness comes from the world's seeded RNG.
- **Boundaries:** shared contains logic and types genuinely used by both server and client extension. client-ext::session remains pure Rust; Godot-facing glue belongs at the GDExtension boundary. GDScript is presentation and input glue, not a second gameplay authority.
- **Protocol:** postcard message enum variants are append-only and order-sensitive. Never reorder, remove or retype an existing variant. Bump PROTOCOL_VERSION, update protocol documentation and golden-byte tests intentionally. See docs/tech/protocol.md.
- **Persistence:** old supported saves migrate forward. Never rewrite an existing migration step. Snapshot schema changes require a version bump, a new migration and a hand-written old-save fixture test. Item transfers and other economic mutations are atomic and audited.
- **Content:** stable string keys are the source-level references; numeric IDs are maintained by content/ids.lock. Use content-check for writes, renames and retirements. Map scenes are authored in client/areas/; exported content/maps/ files must be regenerated and committed with their source scenes.
- **Scripts and assets:** Luau is sandboxed and budgeted. Client-side scripts cannot mutate authoritative state. Every third-party asset needs its source, author and licence recorded in client/assets/third_party/THIRD_PARTY.md.
- **Dependencies:** do not add a crate or plugin for convenience alone. Check current compatibility and maintenance, explain why it is needed, update Cargo.lock and docs/tech/versions.md, and keep dependency features minimal.

## Sources of truth

When material disagrees, use this order and make the discrepancy visible rather than silently papering it over:

1. Current user direction and accepted decisions.
2. Executable behavior and tests for what is implemented.
3. Technical/design documentation, distinguishing sections marked **Intended** from behavior that exists.
4. docs/plans/m1-roadmap.md for current milestone status and accepted scope; docs/backlog.md for deferred work.

A plan is not proof that a feature shipped. Do not mark milestone work done until it is implemented, verified and accepted in play where the roadmap requires playtesting.

## Before changing code

1. Read the relevant design doc and system map. Use the index in CLAUDE.md and the path-specific rules in .claude/rules/.
2. Inspect the existing implementation and nearest tests before choosing a design. Prefer the smallest coherent change that solves the actual problem.
3. Keep the vertical slice in scope. Put unrelated ideas in the backlog instead of bundling them into the change.
4. For feature or risky work, write a short plan using docs/engineering/workflow.md and obtain approval before implementation. Small, obvious fixes do not need a plan.
5. For protocol, persistence, economy, item ownership, determinism, security or architecture-boundary changes, explicitly identify compatibility and failure modes before coding.

## Implementation quality

- Make invalid states difficult to represent; validate all external input at the boundary and re-check permissions, range, counts and ownership on the server.
- Handle expected failures explicitly. Do not silently discard errors, fabricate success, or use panic-based control flow in runtime paths. Test-only unwrap is fine; production unwrap/expect needs a proven invariant and a clear reason.
- Keep functions and modules cohesive. Prefer clear data flow and domain types over boolean flags, magic numbers, broad shared abstractions or premature generalisation.
- Do not introduce unsafe without a narrow scope, a written safety justification and tests for its contract.
- Avoid unnecessary allocation, cloning, blocking IO or unbounded work on the tick path. Measure before optimizing; preserve the tick budget.
- Do not weaken tests, lint settings, CI checks or validation just to get a green run. If a check is flaky or incorrectly specified, fix the check and explain the evidence.
- Update the closest design/technical docs and docs/tech/system-map.md when behavior, boundaries, data flow or ownership changes. Add an ADR for a durable architectural trade-off.
- Never commit secrets, credentials, personal data, local databases, build output or generated caches.

## Required verification

Run the narrowest relevant check while iterating, then the full local gate before considering a Rust/content change complete:

~~~powershell
pwsh tools/check.ps1
~~~

That script runs workspace formatting, Clippy with warnings denied, all workspace tests and content-check. It does **not** run Luau type analysis or Godot smoke tests.

For changes outside that gate, use the relevant checks in docs/engineering/quality-gates.md and docs/tech/commands.md. At minimum:

- Gameplay logic: focused tests first; deterministic tick-stepped tests via server::harness::TestWorld.
- Protocol: golden-byte/codec tests, version mismatch behavior and updated docs/tech/protocol.md.
- Saves/database: old-version fixture, migration tests, transaction/audit assertions and persistence integration tests.
- Content/maps: cargo run -p content-check; regenerate maps and run the map exporter check when area scenes change.
- Godot/client: relevant headless smoke test; inspect a screenshot for visual/layout changes.
- Luau: run the pinned luau-lsp analysis command when scripts or typings change.

Report exactly what ran and what did not. Never claim a build, test, smoke test, screenshot review or manual playtest passed unless it was actually performed. A GitHub API review is not a local build.

## Delivery and project management

- Use a focused branch and a pull request for non-trivial work; do not push directly to main. Do not merge without explicit human approval.
- Keep changes reviewable and scoped. Prefer small Conventional Commits (for example: fix(server): validate bank withdrawal).
- The PR must explain the problem, chosen approach, user-visible impact, tests actually run and any compatibility or migration implications. Include screenshots for visual changes.
- Keep documentation and implementation in the same change. Update plans as work progresses and move completed plans to docs/plans/done/.
- Technical decisions may be made autonomously when they do not change the creative direction or product scope; document consequential trade-offs in docs/tech/decisions/NNNN-<title>.md.
- See docs/engineering/quality-bar.md, docs/engineering/workflow.md and docs/engineering/quality-gates.md for the detailed operating standard.
