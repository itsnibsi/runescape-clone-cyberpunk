# Engineering quality bar

This is the project's definition of good engineering. It is intentionally outcome-focused: use the lightest process that protects correctness, player experience and future change.

## Principles

1. **Correct before clever.** Prefer understandable, explicit code over clever control flow, speculative frameworks or abstractions that have only one caller.
2. **Small vertical slices.** A change should complete one coherent behavior end to end. Do not scatter partial systems across layers or mix unrelated cleanup into feature work.
3. **Server owns truth.** The client may predict presentation, never authority. Server validation is mandatory even when the only current player is local.
4. **Determinism is a feature.** Given the same initial world, seed and ordered inputs, simulation results must be reproducible. Wall-clock time, thread scheduling and unseeded randomness must not leak into gameplay rules.
5. **Compatibility is designed.** Protocol, save data, content IDs and item economy have explicit evolution rules; treat changes to them as migrations, not routine refactors.
6. **Evidence over claims.** Tests, builds, profiler output and visual inspection support completion claims. State limitations plainly.
7. **No quality theatre.** Do not add process, dependencies, comments, tests or abstractions that do not reduce a real risk or clarify a real contract.

## Code expectations

### Rust

- Keep domain rules in the appropriate crate/module; shared is only for logic/types used by both server and client extension.
- Prefer domain-specific types and explicit conversions at boundaries. Keep validation close to ingress, before untrusted data reaches world state.
- Return meaningful errors for expected failures. Preserve context when propagating errors; do not silently turn errors into defaults.
- Avoid panics in runtime paths. Use unwrap/expect only when an invariant is locally established and failure is genuinely unrecoverable; explain non-obvious cases.
- Keep unsafe isolated and justified with a // SAFETY: explanation. Do not suppress Clippy warnings without a narrow reason.
- Keep the deterministic world step synchronous and free from socket/database IO. Async IO and persistence coordination stay outside the world simulation.
- Avoid gratuitous clones, allocations and cross-module reach-through. Optimize the measured hot path, not imagined ones.

### Godot and GDScript

- GDScript owns presentation, scene composition and input forwarding. It must not become a second source of gameplay truth.
- Keep scripts focused and typed where it improves readability and catches mistakes. Prefer reusable scenes/components over duplicated UI behavior, but avoid building a UI framework for one-off controls.
- Preserve the established visual language and shared theme scales. Do not introduce one-off spacing/type constants where a project token exists.
- Scene changes must preserve stable node paths, resource references and script UIDs where applicable. Regenerate exported maps when area scenes change.
- For visual changes, a headless pass is necessary but not sufficient: inspect a representative screenshot or run the scene in the editor.

### Content, scripts and assets

- Use stable keys; never hand-edit generated numeric IDs. Use content-check for add/rename/retire operations.
- Keep TOML data declarative. Use Luau only where data cannot express behavior.
- Treat content scripts as untrusted input: retain sandbox limits and generated typings; add validation for any new exposed API.
- Third-party material must have provenance and licence information recorded before it is committed. Never use RuneScape-derived assets or expression.

## Correctness and testing

Choose tests by the risk and the layer changed. The relevant tests should prove the behavior, including refusal/failure paths, not just execute the happy path.

| Change area | Required evidence |
|---|---|
| Pure shared/server logic | Focused unit tests; cover boundaries and invalid inputs |
| World/gameplay behavior | Tick-stepped tests using server::harness::TestWorld; seeded RNG; assert state, outbound messages and repeatability where relevant |
| Client session / networking | Pure-Rust session tests plus integration coverage for framing, handshake, reconnect/close and server correction |
| Wire protocol | Codec/framing tests, golden bytes, trailing/oversize frame rejection, version mismatch behavior; update protocol history |
| Save schema / database | New schema version and migration step; hand-written fixture from the old version; round-trip, corruption/future-version and transaction/audit tests |
| Items, bank, shop, economy | All-or-nothing transaction tests; ownership/count/slot/overflow checks; audit log assertions |
| Content and IDs | Positive and negative content-check cases; stable lock-file behavior; do not commit generated output without checking the diff |
| Maps / area scenes | Exporter tests and --check comparison; validate collision, reachability, spawn constraints and preserved smoke-test route |
| Luau API or scripts | Sandbox/budget/error tests where API behavior changes; generated type definitions; luau-lsp analysis |
| Godot UI / presentation | Relevant headless smoke test; screenshot/editor inspection for visual changes; verify input, focus, resizing and long/empty states where affected |

Tests should be deterministic and fast. Avoid sleeps and timing-based assertions when a tick-stepped or synchronization-based test can prove the same contract. Do not test private implementation details when observable behavior is the contract.

## Performance and runtime budgets

- The world tick has a 100 ms hard interval and a 50 ms soft warning budget. Do not consume the full budget as a target; keep meaningful headroom.
- Client target: 60 FPS on mid-range hardware.
- Measure before optimizing. For a reported regression, capture a reproducible scenario and compare before/after numbers. Keep profiling/dev instrumentation from changing authoritative simulation behavior.
- Never move blocking disk/network work into the world tick to make an implementation simpler.

## Definition of done

A change is done when all applicable items are true:

- [ ] The user-facing or internal problem is solved within the approved scope.
- [ ] The design fits existing ownership boundaries and architecture invariants.
- [ ] Expected failures and invalid inputs are handled deliberately.
- [ ] Tests cover the new behavior and important regressions at the right layer.
- [ ] Relevant local checks and CI gates pass, or any unavailable/unrun checks are clearly reported.
- [ ] Docs, system map, protocol history, migration notes, content IDs or roadmap status are updated where applicable.
- [ ] The diff contains no accidental generated files, caches, secrets, unrelated formatting or unexplained dependency changes.
- [ ] A reviewer can understand the intent, risk and evidence without reconstructing the conversation.

For visual/gameplay milestone acceptance, a passing automated test does not replace the required in-game review.
