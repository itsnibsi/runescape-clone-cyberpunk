# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **The project is being reworked**, since 2026-12-24 on `main` (`plans/2026-12-21-rework.md`, approved 2026-12-21):
  a small engine, with the rules moved out of Rust into TOML and Luau, then manual editor tooling (in-game world editor,
  data editor, UI editor: `plans/2026-12-21-editor-suite.md`).
- Done so far: scene export retired (`content/maps/*.toml` is the world source); keep/cut audit
  (`tech/rework-audit.md`); engine contract and scripting ADR 0032; cut of the worldbuilding docs, city generators
  and old plans.
- Cuts 2 and 3 done: script host to ADR 0032 (event tables and handles, `interrupt`, per-tick budget, verb-table test); stats, containers, pools, saves at schema 1.
- Cuts 4 (combat) and 5 (gathering and making) are done as scripts; both wait for your play check.
- Cut 6 (bank, shop, equipment) is built as scripts and merged; it waits for a play check. Content developer
  improvements are merged.
- Cut 7 (death, abilities, implants, departures) is built as scripts; it waits for a play check. Cut 8 (generic
  container messages, panels as data) is left.
- **Map editor, release 1, is built and merged** (`plans/2026-12-22-map-editor.md`, `design/map-editor.md`): `F4` in a
  developer build. It waits for your playtest. **`plans/2026-12-22-tower-engine.md`** steps 1 to 4 are done:
  things "appear when", and the tower's windows light with `var.footing_band` (`design/maps.md`). **Step 5, the town and floor 1, is built and
  modelled** (look approved 2026-12-23) and waits for your walk; the layout can still change.
- New direction 2026-12-22: **the Dead Tower** (`world/tower/pitch.md`, draft content in `world/tower/content.md`);
  engine work in `plans/2026-12-22-tower-engine.md`.
- **The interface as data** (`plans/2026-12-22-ui-from-data.md`): steps 1 to 7 built, and of step 8 the seven windows it was started for. The look, the bank, the inventory, the shop, the
  equipment, the skills, the character, the journal, the abilities and the messages are made from `content/ui` and follow it while the
  game runs. **The interface editor** (`F7`, `design/ui-editor.md`) changes them all and waits for your tour. Parked: client performance.
- **Developer tools** (`plans/2026-12-22-dev-tools.md`): built; Claude played the tour (`playtest.md`, "Played by Claude"), your own is still welcome.
- **Free movement is proposed** (your ask, 2026-12-24; `plans/2026-12-24-free-movement.md`): WASD, a mouse camera, E to interact and fighting on the move, with a playable
  sketch of three schemes. It waits for your choice. New work on click-to-walk or tile combat waits with it.
- **Towards a large MMO** (your ask, 2026-12-24; `plans/2026-12-24-online.md`, ADR 0036): stage 1 of 6 is built. Others can join over TLS
  with a password, whisper, talk to the world and party. Next: stage 2, trade between people, then the Exchange. Friends only: nobody can be removed yet.
- **Two new skills** (`plans/2026-12-24-excavation-bounty.md`, approved 2026-12-24): Excavation is rebuilt on Archaeology's mechanics
  (hotspots, survey drone, materials, sieve, restoring) to 15, and the `fell` event is in; two collectors take sets and sell upgrades for chits. Bounty Hunting next.
- Active plans: two new skills, tower engine; online stage 2 is paused for them; the map editor waits for you (rework and editor suite are their umbrellas).
- **Neon rework, 2026-12-22**: new models for the whole world, every town rebuilt and
  peopled, new light, rain and traffic. Unfinished: `design/art-wishlist.md`.
- **Quality passes, 2026-12-23 and 24**: each region's own light and weather, sound,
  the countryside, Footing and floor 1, people with things to do, wildlife. The City's gate
  square, service streets, welded east door and impound yard are in. The countryside's people work, and the login and arrival stutter is mended. All four sides of the ring stand, peopled, with crossings. Tools show in the hand and every water spot has its own look. The Cokeworks has its battery,
  canteen and coal heap (Back Row's washing too). Unfinished: Greenhouse Seven's leaves as stamps, to cost less (`wip/greenhouse-stamps`).

## Open branches
- **`feat/new-skills` holds everything**: `main` was merged into it on 2026-12-24, and it adds online play, Excavation and the collectors. `main` has all the rest; every `feat/*`, `fix/*`, `quality/*` and `rework/*` branch is in it or replaced by it.
- `wip/greenhouse-stamps`: unfinished; the greenhouse models must be built again with it, then looked at.
- `art/tower-grey`, `art/cutting-torch`, `art/server-stack`: grey drafts, kept apart on purpose.
- Draft pull request 5 (`feat/android-demo` into `main`) is older than `main` here.

## Last session
2026-12-24: `main` and the online and new-skills work brought together on `feat/new-skills`, not pushed. Protocol 40 has both sides' messages.
Before that: accounts, TLS and limits, chat channels and parties, and a tick that takes about half the time in a crowd
(1000 players 28.6 ms, was 52.3). Tested with two real clients on one machine, not with people or over the internet.

## Content volume (`cargo run -q -p content-check` prints it)
108 items, 255 NPCs, 969 objects, 52 recipes, 4 quests, 11 abilities, 9 shops, 160 map squares, 34 Luau scripts.

## Waiting for you
**Choose how the game is played**: try the three schemes (`plans/free-movement-lab/index.html`), then answer the decisions in `plans/2026-12-24-free-movement.md`. This comes before every playtest below.
**Watch the trailer** (`world/trailer.md`): is this the story, and is floor sixty-one's resident a keeper?
**Watch the play bot's videos** (`plans/2026-12-23-play-bot.md`) and answer the questions in each report, from a phone.
**Dig again** (`docs/playtest.md`, first section, 10 minutes): does Excavation now feel like its own skill? And do the collectors give a reason to go on?
**Join your own server with two clients** and read the choices (`docs/playtest.md`, fourth section; `decision-log.md`, 2026-12-24).
**Walk the town and floor 1** (`docs/playtest.md`, third section, 10 minutes), now modelled, with Pry or Rip and a sweeper you can dodge.
**Listen to the world** and tour the quality passes (its section). **Tour the developer tools** (its section). **Walk the new world**: does it look and feel right? Then the map editor, and a play check
of combat, gathering and making, bank and shops.
**Review** the Dead Tower draft (`world/tower/content.md`).
Open questions: region names (placeholders, now also Concord and the Constant Clerk).
