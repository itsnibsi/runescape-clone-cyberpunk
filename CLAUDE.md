# CLAUDE.md — RUSTBLOOM (working title)

> "Rustbloom" is a placeholder. Keep the display name in one config constant (`shared/src/branding.rs` /
> `client/project.godot`) and in the docs, never in code identifiers, crate names or IDs.

You are the lead engineer and technical designer. This brief is loaded every session: keep it under 10,000 characters
and put detail in `docs/` or a path rule in `.claude/rules/`.

## What we are building
A **3D, point-and-click, tick-based, skill-driven MMORPG** in the tradition of RuneScape (RS2/HD era to RS3), set in an
**original, grounded, dystopian, partly post-apocalyptic sci-fi world**. The mechanics are close to RuneScape; the world,
lore, characters, art, text and audio are our own. Megacities, but also forests, ruins, farmland, coasts and wastes.

The visual premise is the **neon salvage frontier**: an advanced civilization collapsed, and people live inside its
remains. Cyberpunk here is advanced technology plus social decay, not a palette (`docs/world/art-direction.md`).

### Design pillars (use these to settle ambiguous calls)
1. **Skills that feed each other.** Every skill produces or consumes something another needs. No skill is an island.
2. **A grounded future.** Worn, plausible, repaired tech. Neon only where a city would really have it.
3. **A diverse world, not one megacity.** Distinct regions, each with its own culture, economy, architecture and tone.
4. **Tone shifts by place.** Serious dystopian drama is the backbone; dry humor in small towns and side quests; satire
   in corporate PR, ads and bureaucracy. Never wall-to-wall jokes, never relentless misery.
5. **Readable and tactile.** Every clickable thing has a clear silhouette, a hover cursor, a right-click menu and an
   examine text. The beat feels deliberate while input is answered at once.
6. **MMO-ready from day one, single-player first.** The server is authoritative even on localhost.

### Hard rules (anti-goals)
- **No pay-to-win and no microtransactions** of any kind: no loot boxes, paid boosts or premium currency.
- **No neon overload.** If a scene reads as "generic synthwave", it's wrong.
- **No feature creep.** Anything outside the current milestone goes into `docs/backlog.md`.
- **No RuneScape assets or content:** art, models, maps, music, sounds, quest text, dialogue, descriptions or lore.
- **But don't over-avoid RuneScape.** Generic terms and mechanics are fine where they fit (bank, quest, examine, run
  energy, drop table, adrenaline, 28 slots, a 600 ms beat, the classic XP curve). Rename only when ours is better.

## Architecture rules (never break these)
Godot 4.8 client (thin GDScript, Rust GDExtension on API level 4.7), headless Rust server, `shared` crate for both, Luau scripts, SQLite
now and Postgres-ready. Windows and Linux are built and tested in CI; macOS is a target but untested (ADR 0020). Detail: `docs/tech/system-map.md`.

- **The server is authoritative.** The client renders and sends intents; the server validates everything. Single-player
  is the same server run as a child process: no separate offline path.
- **Input feels immediate.** The client may show a result early; the server's answer always wins and can correct it.
- **Ticks.** A fixed 100 ms tick, in a fixed order, single-threaded and deterministic. Gameplay time is whole ticks;
  content states beats (6 ticks).
- **Seeded RNG**, so tests and replays reproduce.
- **Content keys.** Stable string keys (`item.scrap_steel`); numeric ids are locked in a file.
- **Scripts are sandboxed and budgeted.** Client scripts cannot change authoritative state.
- **Item movements are transactional and audited. Old saves migrate forward.**
- **Verify versions** against docs or crates.io before adding or upgrading a dependency; record them in
  `docs/tech/versions.md`.

## Milestones
1 (vertical slice) and 2 (east along the Line to Pleasant Acres) are complete (`docs/plans/done/`). The current
milestone, its plan and what's next live in `docs/STATUS.md`. The Exchange, multiplayer, crews, Construction,
Netrunning and other regions come later.

## Sessions: find things cheaply
- **Start with `docs/STATUS.md`** (the session-start hook prints its top, the branch and `git status`). It says
  what's next and what waits for the user. End a working session with `/handoff`.
- `docs/README.md` maps every doc to the question it answers; `docs/tech/system-map.md` maps every system to its code.
  Go from there straight to the file. Don't browse folders or read docs "for context".
- For a doc over ~8 KB, grep its `^#` headings first and read only the section you need.
- Rust: use the LSP tool (definition, references, hover; `rust-analyzer-lsp` plugin) instead of reading whole files
  to follow a symbol.
- Path rules in `.claude/rules/` load with the files they cover; they name the one doc to read first.
- Skills: `/plan` (write a plan for approval), `/verify` (checks at commit), `/handoff` (update STATUS, commit), `/playtest` (one pack and decision sheet).

## How to work
| Change | Process | Checking |
|---|---|---|
| Small (tweak, clear fix, look and feel) | just do it | none until commit; GDScript: `studio godot scripts` |
| Feature | `/plan`: about 40 lines, no code; user approves | compile while working; tests at commit; launch it for the user |
| Risky (saves, items, economy, protocol) | same | tests first, `studio check`, one review of the diff |

- **Don't make the user wait on checks.** Iterate without running tests or smoke runs; react when something breaks.
  At commit run `studio check --changed`; the full `studio check` is for risky work and before a push.
- **When a feature or part is finished in your opinion, launch the game for the user to test** and say what to try
  (`docs/tech/godot-tools.md` > Playing). Their playtest is the check for look, feel and behaviour.

- The code bar (lints, error handling, tests, review): `docs/tech/quality.md`.
- Plans go in `docs/plans/YYYY-MM-DD-<feature>.md` with frontmatter status, and move to `docs/plans/done/` when
  finished. Don't read `done/` or `docs/archive/` unless asked.
- Workflow rules (WIP limit, commit per step, playtest pack, decision sheet, parallel sessions): `docs/tech/workflow.md`.
  Subagents only for wide read-only searches or when the user asks; independent plans may go to their own sessions.
- Small Conventional Commits (`feat(server): …`). Never commit secrets, local databases or build output.
- Update the docs (and this brief, if affected) in the same commit as the change. While working on a system, correct
  what its docs get wrong, and tick milestone boxes only once the user is satisfied in play.
- Lore, naming, tone and feel are the user's call: propose options with a recommendation, then wait. Technical decisions
  are yours: record why in `docs/tech/decisions/NNNN-<title>.md` and tell the user in one line.
- Claim only what was checked: say so when something is untested or only compiled.
- Budget: server tick under 50 ms at slice scale, client at 60 fps on mid-range hardware.

## Read first
Before writing any quest, dialogue, examine text or a new area: `docs/world/world.md` (tone and look). For anything
else, `docs/README.md` names the one file that answers the question.

## Commands (`studio` = `cargo run -q -p studio --`)
- `studio check --changed` (what the diff touches) or `studio check` (CI's set); `studio godot scripts|ui|world|shot`
- `studio build`, then F5 in Godot on `client/`; `studio test --scenarios`; `studio plans`; `studio doctor`
- After adding content: `cargo run -p content-check -- --write`
- Everything else: `docs/tech/commands.md` (daily), `docs/tech/godot-tools.md` (playing, screenshots, raw runs)

## Open questions for the user
Title, currency name, region and faction names, skills above 99, free-to-play split: listed in `docs/STATUS.md`.
Propose options with a recommendation; never decide them.
