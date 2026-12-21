# Code quality bar

What "done" means for code here, and what enforces it. Lints and CI enforce most of it; the rest is review.

## Rust
- **Lints** live in `[workspace.lints]` (root `Cargo.toml`) and `clippy.toml`; every crate inherits them
  (`[lints] workspace = true`). CI runs clippy with `-D warnings`. Allow a lint locally with
  `#[expect(clippy::x, reason = "...")]`, never a bare `allow`: `expect` fails once the reason is gone.
- **No `unwrap()` outside tests**; `expect("why this cannot fail")` only for real invariants. Errors that can happen
  (bad content, a closed socket, a corrupt save) are `Result`s with `thiserror` types, reported with context.
- **No `unsafe`** outside `client-ext` (gdext needs it); `shared`, `server` and the tools forbid it.
- **Numbers that matter** (item counts, money, XP, coordinates): `try_from` or explicit saturating/checked maths, with a
  test at the edge. Never `as` across signedness or to a smaller type in these. Five cast lints enforce it (truncation,
  sign loss, wrap, lossless, precision loss); use `shared::numeric` helpers or `#[expect(.., reason)]`. Audit and
  verdicts: `docs/tech/cast-audit.md`.
- **Determinism:** gameplay code takes time from the tick and randomness from the seeded RNG. No `Instant::now()`,
  `HashMap` iteration order or thread timing inside `World::tick`.
- **No panics on input.** Anything from the network, a save or content is validated; a bad client cannot crash or
  stall the server.
- `dbg!`, `todo!`, `unimplemented!` and stray `println!` don't reach main (`print_stdout` allowed only in binaries
  that speak on stdout: `server` prints `LISTENING`, the tools print reports).

## GDScript
- Static types on every variable, parameter and return (`var x: int`, `x := 0`, `-> void`), and on loop variables in
  new code (`for row: Dictionary in rows`). Only 3 untyped declarations were left (fixed 2026-12-15); 434 older loop
  variables are untyped, so Godot's `untyped_declaration` warning stays off until they are (`backlog.md`).
  `studio godot scripts` fails on any script error.
- Thin: presentation and intents only. No gameplay rules in the client (the server is authoritative).
- One responsibility per script; pure logic (models, layout maths) in a separate script with a headless test, like
  `addons/jig/gallery_model.gd`.

## Luau
- Typed against `content/scripts/types/server.d.luau` (`luau-lsp analyze` in CI); formatted with StyLua.
- Shared helpers in `content/scripts/server/shared/`; quests use `Quest.bind` and `Stage.<quest>.<name>` constants,
  not raw numbers.

## Tests
- **Game logic gets tests**, run at commit; risky work (below) gets them first. Seeded, tick-stepped (`server::harness::TestWorld`), no sleeps or wall clocks.
- A bug fix that could come back comes with the test that would have caught it.
- Behaviour across systems: a scenario in `server/tests/scenarios/` (runs twice; must be deterministic).
- Encodings and generated output: `insta` snapshots or golden bytes, updated only on purpose.
- Edge-heavy maths (XP curve, drop rolls, stack sizes): `proptest`.
- Client: the headless smoke runs (`studio godot <mode>`); add a marker check when adding a screen.

## Review (risky changes: saves, items, economy, protocol)
One read of the full diff before committing, against this list: migration step and fixture test present; item moves
transactional and audited; protocol enums append-only and `PROTOCOL_VERSION` bumped; no new panic on input; docs updated
in the same commit. `/code-review` does this read when asked.

## What runs where
Nothing runs between edits while iterating: `--changed` is for commit time, `studio check` for risky work and before a push.

| Check | Local quick (`--changed`) | `studio check` | CI |
|---|---|---|---|
| rustfmt, clippy `-D warnings` | touched crates | all | all, Windows and Linux |
| tests (nextest) and doc tests | touched crates | all | all |
| content-check | if content or loaders changed | yes | yes |
| luau-lsp, StyLua, Taplo | if Luau or TOML changed | if installed | yes |
| cargo-deny (advisories, licences, sources) | no | if installed | yes |
| Godot smoke runs | `scripts` for GDScript, others when chasing a bug | no | Linux on PRs, both on main |

Hooks in `.claude/settings.json` format Rust files after each edit, so formatting never fails a check.
