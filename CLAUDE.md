# CLAUDE.md — LAST NEON

> The game is called **Last Neon** (the user's choice, 2026-12-22). The display name lives in `shared/src/branding.rs` and
> `client/project.godot`; identifiers never carry it. Files and network names use `last_neon` / `last-neon`.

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
6. **Single-player first; the server boundary is the only MMO tax we pay.** The server is authoritative even on
   localhost because it keeps rules, saves and tests honest. The interest grid is built (ADR 0030, it made the tick 3x
   faster and costs 60 lines); nothing further is built for multiplayer (Postgres, rate limits, account services,
   reconnect) until a second human is about to play.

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
- **Item movements are transactional and audited.** Old saves do not migrate while the rework runs (one player, 2026-12-21).
- **Verify versions** against docs or crates.io before adding or upgrading a dependency; record them in
  `docs/tech/versions.md`.

## Direction: the rework (2026-12-21)
The engine knows primitives only; rules (combat, skills, banks, shops, quests) are TOML + Luau, and the world, data and UI
are made with in-game editor tools (`docs/plans/2026-12-21-rework.md`, `docs/tech/decisions/0032-engine-contract-and-scripting.md`,
`docs/tech/rework-audit.md`). Work on `rework/fresh-start`. New game rules go in scripts, not Rust. No worldbuilding or
art passes until the thin slice stands.

## Milestones
1 (vertical slice) and 2 (east along the Line to Pleasant Acres) are complete (history in git). The current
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

- **`main` is always green.** A red CI is the top task, above any feature. The old "iterate without checks" rule
  left four Godot smoke tests failing on the committed code (found 2026-12-21, `docs/strategy.md`). Compile the crate you touch as you go;
  at commit run `studio check --changed` and, if `client/`, `content/maps` or `content/ui` changed, the Godot smokes
  (`studio check --godot`); before a push run the full `studio check`.
- **The user's playtest judges look, feel and fun, not whether it works.** Before you ask for one, the game must start,
  the smokes must pass and `docs/playtest.md` must say what to try. Batch asks: one list, not one per feature.
- **A playtest ask that sits 7 days with no answer is accepted by default** (status `accepted-by-default`, still
  reversible). The user's time is the scarcest resource; don't let work queue behind it.
- **At most two plans are active at once.** Finish, cut or park one before starting a third.
- **Tools earn their place.** Don't build or extend tooling unless a named content or gameplay task is blocked
  without it. Content volume (items, recipes, quests, places, people) is the game; track it in `docs/STATUS.md`.

- The code bar (lints, error handling, tests, review): `docs/tech/quality.md`.
- Plans go in `docs/plans/YYYY-MM-DD-<feature>.md` with frontmatter status, and are deleted (`git rm`) when
  finished: git history is the archive.
- Workflow rules (WIP limit, commit per step, playtest pack, decision sheet, parallel sessions): `docs/tech/workflow.md`.
- **Use Sonnet subagents where they help**: self-contained work (building, searching, reviewing, testing) with a full
  brief: goal, files, constraints, checks to run, what to report. Skip them where doing it yourself is cheaper. Writers get
  their own worktree and files. Merge and verify their work yourself. Never trust a report without re-running its checks on the merged tree.
- Small Conventional Commits (`feat(server): …`). Never commit secrets, local databases or build output.
- Update the docs (and this brief, if affected) in the same commit as the change. While working on a system, correct
  what its docs get wrong, and tick milestone boxes only once the user is satisfied in play.
- Lore, naming and tone: **propose and proceed.** Pick a placeholder with a one-line reason, log it in
  `docs/decision-log.md`, keep it cheap to rename (content keys, not code), and move on; the user reverses what they
  dislike. Never block on a name. Technical decisions are yours: record why in `docs/tech/decisions/NNNN-<title>.md`.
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
Region and faction names are placeholders until the user picks; they are listed in `docs/STATUS.md`.
