# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **The project is being reworked** (`plans/2026-12-21-rework.md`, approved 2026-12-21): a small engine, the rules in TOML and Luau,
  then manual editor tooling (`plans/2026-12-21-editor-suite.md`). Cuts 1 to 7 are done: combat, gathering and making, bank, shop, equipment, death,
  abilities, implants and departures are scripts and wait for your play check. Of cut 8 the windows are data; the generic container message is parked.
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
- **You steer yourself now** (your ask and choices, 2026-12-24; `plans/2026-12-24-free-movement.md`, ADR 0037): classic keys, a camera behind you, F to use,
  Tab to target, dodge on V, no run energy. Built; waits for your play. Creatures run you down, and no longer dance round someone at a tile's edge. A walk of every reachable tile found nothing to catch on.
- **Active combat** (your ask, 2026-12-24; `plans/2026-12-24-active-combat.md`): all five steps built. Creatures show heavy blows (orange: turn it with `C`; red
  stripes: get out), a good answer opens them, Shove and Sweep are new, blows and footsteps are heard. Waits for your play.
- **Towards a large MMO** (your ask, 2026-12-24; `plans/2026-12-24-online.md`, ADR 0036): stage 1 of 6 is built. Others can join over TLS
  with a password, whisper, talk to the world and party. Stage 2: trade between two people and the Exchange (offers left with Sorrel by the bank) are built and wait for your play. Friends only: nobody can be removed yet.
- **Two new skills** (`plans/2026-12-24-excavation-bounty.md`): Excavation with its collectors, and Bounty Hunting (contracts from Halka in Brakeman's Cross),
  both to level 15. Built; wait for your play.
- Active plan: online stage 3 (`plans/2026-12-24-running-a-realm.md`): operators, reconnecting, backups. Everything else waits for you or for that.
- **Neon rework, 2026-12-22**: new models for the whole world, every town rebuilt and
  peopled, new light, rain and traffic. Unfinished: `design/art-wishlist.md`.
- **Quality passes, 2026-12-23 and 24**: each region's own light and weather, sound,
  the countryside, Footing and floor 1, people with things to do, wildlife. The City's gate
  square, service streets, welded east door and impound yard are in. The countryside's people work, and the login and arrival stutter is mended. All four sides of the ring stand, peopled, with crossings. Tools show in the hand and every water spot has its own look. The Cokeworks has its battery,
  canteen and coal heap (Back Row's washing too).

## Open branches
- **`feat/new-skills` holds everything**: `main` was merged into it on 2026-12-24, and it adds online play, Excavation and the collectors. `main` has all the rest; every `feat/*`, `fix/*`, `quality/*` and `rework/*` branch is in it or replaced by it.
- `wip/greenhouse-stamps`: finished, measured and dropped (no cheaper, `tech/performance.md`); the branch can be deleted.
- `art/tower-grey`, `art/cutting-torch`, `art/server-stack`: grey drafts, kept apart on purpose.
- Draft pull request 5 (`feat/android-demo` into `main`) is older than `main` here.

## Last session
2026-12-24, evening: active combat, Bounty Hunting, footsteps, the tile-edge fix and the second trailer (`world/trailer.md`, "One night's work", 2:47), all on
`feat/new-skills`. Protocol 45. Checked with tests, smokes and filmed runs, not over a slow connection.

## Content volume (`cargo run -q -p content-check` prints it)
112 items, 256 NPCs, 969 objects, 52 recipes, 4 quests, 13 abilities, 9 shops, 160 map squares.

## Waiting for you
**Run about** (`docs/playtest.md`, first section, 10 minutes): does moving, looking and fighting feel right now? This comes before every playtest below.
**Fight back** (`docs/playtest.md`, first section, 10 minutes): do the marks and the answers make a fight you want to be in?
**Watch both trailers** (`world/trailer.md`; the new one is `target/film/last-neon-one-nights-work.mp4`, not published): which story sells the game?
**Hunt a contract** (`docs/playtest.md`, "Bounties", 10 minutes): does one make you want another?
**Watch the play bot's videos** (`plans/2026-12-23-play-bot.md`) and answer the questions in each report, from a phone.
**Dig again** (`docs/playtest.md`, first section, 10 minutes): does Excavation now feel like its own skill? And do the collectors give a reason to go on?
**Join your own server with two clients** and read the choices (`docs/playtest.md`, fourth section; `decision-log.md`, 2026-12-24).
**Walk the town and floor 1** (`docs/playtest.md`, third section, 10 minutes), now modelled, with Pry or Rip and a sweeper you can dodge.
**Listen to the world** and tour the quality passes (its section). **Tour the developer tools** (its section). **Walk the new world**: does it look and feel right? Then the map editor, and a play check
of combat, gathering and making, bank and shops.
**Review** the Dead Tower draft (`world/tower/content.md`).
Open questions: region names (placeholders, now also Concord and the Constant Clerk).
