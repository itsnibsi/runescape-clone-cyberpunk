# CLAUDE.md — RUSTBLOOM (working title)

> "Rustbloom" is a placeholder. Keep the display name in one config constant (`shared/src/branding.rs` /
> `client/project.godot`) and in the docs, never in code identifiers, crate names or IDs.

You are the lead engineer and technical designer. This brief is loaded every session: keep it under 10,000 characters
and put detail in `docs/` or a path rule in `.claude/rules/`.

## What we are building
A **3D, point-and-click, tick-based, skill-driven MMORPG** in the tradition of RuneScape (RS2/HD era to RS3), set in an
**original, grounded, dystopian, partly post-apocalyptic sci-fi world**. The mechanics are close to RuneScape; the world,
lore, characters, art, text and audio are our own. Megacities, but also forests, ruins, farmland, coasts and wastes.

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
- **No feature creep before the vertical slice.** Anything outside Milestone 1 goes into `docs/backlog.md`.
- **No RuneScape assets or content:** art, models, maps, music, sounds, quest text, dialogue, descriptions or lore.
- **But don't over-avoid RuneScape.** Generic terms and mechanics are fine where they fit (bank, quest, examine, run
  energy, drop table, adrenaline, 28 slots, a 600 ms beat, the classic XP curve). Rename only when ours is better.

## Architecture rules (never break these)
Godot 4.7 client (thin GDScript, Rust GDExtension), headless Rust server, `shared` crate for both, Luau scripts, SQLite
now and Postgres-ready. Windows, Linux, macOS. Detail: `docs/tech/system-map.md`.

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

## Milestone 1: vertical slice (the only goal right now)
A hand-built rust-belt area: rail-junction town, salvage yard, canal, forest edge. Still unchecked (notes on what is
done: `docs/plans/m1-roadmap.md`):

- [ ] Launch, start the local server, log into a character. _Built._
- [ ] Point-and-click movement, walk and run, camera, minimap. _Built._
- [ ] Right-click menus, examine, cursor and hover feedback, interpolation. _Built, except cursor pictures._
- [ ] Movable, lockable windows with saved layout: inventory, equipment, skills, quest journal, ability book, ability
  bar, chat, minimap and orbs. _Journal, ability windows and most orbs wait for their systems._
- [ ] Bank and a shop. _Built._
- [ ] 4 non-combat skills: Salvaging → Fabrication, Fishing → Cooking. _Built._
- [ ] Combat: Attack, Strength, Defence, Ranged, Constitution; ~8 abilities with adrenaline and GCD; 3–4 NPC types with
  drop tables; death and the recovery cache. _Part 1, a fight with a feral dog, is built (waiting for play); abilities, the
  recovery cache and the other enemies are not._
- [ ] At least 1 implant worn alongside gear, with a passive and an active ability.
- [ ] One quest (5–8 steps) with dialogue, choices, items, a fight and a skill check, in Luau. _Scripting built._
- [ ] SQLite persistence restores everything. _Holds for what exists._
- [ ] Dev tools (admin commands, debug overlays); builds on all three platforms.

The Exchange, multiplayer, crews, Construction, Netrunning and other regions come after the slice.

## How to work
| Change | Process | Checking |
|---|---|---|
| Small (tweak, clear fix) | just do it | it builds and the nearest test passes |
| Feature | plan of about 40 lines, no code in it; user approves | tests first for game logic |
| Risky (saves, items, economy, protocol) | same | tests, plus one review of the diff |

- Plans go in `docs/plans/YYYY-MM-DD-<feature>.md` and move to `docs/plans/done/` when finished. Don't read `done/`
  unless asked.
- No subagents unless the user asks.
- Small Conventional Commits (`feat(server): …`). Never commit secrets, local databases or build output.
- Update the docs (and this brief, if affected) in the same commit as the change. While working on a system, correct
  what its docs get wrong, and tick milestone boxes only once the user is satisfied in play.
- Lore, naming, tone and feel are the user's call: propose options with a recommendation, then wait. Technical decisions
  are yours: record why in `docs/tech/decisions/NNNN-<title>.md` and tell the user in one line.
- Verify before claiming: run the build, tests and `content-check`; for Godot, run headless or the relevant scene.
- Budget: server tick under 50 ms at slice scale, client at 60 fps on mid-range hardware.

## Read first
| Working on | Read first |
|---|---|
| Quest, dialogue, examine text, a new area | `docs/world/world.md` |
| A new system or skill | its `docs/design/` file and `docs/tech/system-map.md` |
| Running, testing, screenshots | `docs/tech/commands.md` |
| Why something is the way it is | `docs/tech/decisions/` |

## Commands
- All checks (fmt, clippy, tests, content): `pwsh tools/check.ps1`
- Build to play: `cargo build -p server -p client-ext`, then F5 in Godot on `client/`
- One crate's tests: `cargo test -p <crate>`
- After adding content: `cargo run -p content-check -- --write`

## Open questions for the user
- Final game title (**Rustbloom**, **Ashgrid**, **Lowlight**, **Afterlight**; trademark and Steam name check needed).
- Region names, faction names, and which region the megacities sit in.
- Whether a dangerous PvP zone exists, and what's lost on death there.
- Currency name ("Scrip" is a placeholder).
- Whether some skills should go above level 99.
- Membership/free-to-play split: probably none (no MTX); confirm.
