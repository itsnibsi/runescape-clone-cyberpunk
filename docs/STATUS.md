# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **The project is being reworked** on branch `rework/fresh-start` (`plans/2026-12-21-rework.md`, approved 2026-12-21):
  a small engine, with the rules moved out of Rust into TOML and Luau, then manual editor tooling (in-game world editor,
  data editor, UI editor: `plans/2026-12-21-editor-suite.md`). `art-direction-reassessment` is left as it was.
- Done so far: scene export retired (`content/maps/*.toml` is the world source); keep/cut audit
  (`tech/rework-audit.md`); engine contract and scripting ADR 0032; cut of the worldbuilding docs, city generators
  and old plans.
- Cuts 2 and 3 done: script host to ADR 0032 (event tables and handles, `interrupt`, per-tick budget, verb-table test); stats, containers, pools, saves at schema 1.
- Cuts 4 (combat) and 5 (gathering and making) are done as scripts; both wait for your play check.
- Cut 6 (bank, shop, equipment) is built as scripts and merged; it waits for a play check. Content developer
  improvements are merged.
- **Map editor, release 1, is built and merged** (`plans/2026-12-22-map-editor.md`, `design/map-editor.md`): `F4` in a
  developer build. It waits for your playtest. **`plans/2026-12-22-tower-engine.md`** steps 1 to 4 are done:
  things "appear when", and the tower's windows light with `var.footing_band` (`design/maps.md`). **Step 5, the grey town and floor 1, is built**
  and waits for your walk; nothing is modelled before it.
- New direction 2026-12-22: **the Dead Tower** (`world/tower/pitch.md`, draft content in `world/tower/content.md`);
  engine work in `plans/2026-12-22-tower-engine.md`.
- **The interface as data** (`plans/2026-12-22-ui-from-data.md`): steps 1 to 7 built, and of step 8 the seven windows it was started for. The look, the bank, the inventory, the shop, the
  equipment, the skills, the character, the journal, the abilities and the messages are made from `content/ui` and follow it while the
  game runs. **The interface editor** (`F7`, `design/ui-editor.md`) changes them all and waits for your tour. Parked: client performance.
- **Developer tools** (`plans/2026-12-22-dev-tools.md`): built, newest on `feat/android-demo`; Claude played the tour (`playtest.md`, "Played by Claude"), your own is still welcome.
- **Towards a large MMO** (your ask, 2026-12-24; `plans/2026-12-24-online.md`, ADR 0036, on `feat/online`): stage 1 of 6 is built. Others can join over TLS
  with a password, whisper, talk to the world and party. Next: stage 2, trade between people, then the Exchange. Friends only: nobody can be removed yet.
- **Two new skills** (`plans/2026-12-24-excavation-bounty.md`, approved 2026-12-24, on `feat/new-skills`): Excavation is rebuilt on Archaeology's mechanics
  (hotspots, survey drone, materials, sieve, restoring) to 15, and the `fell` event is in; two collectors take sets and sell upgrades for chits. Bounty Hunting next.
- Active plans: two new skills, tower engine; online stage 2 is paused for them; the map editor waits for you (rework and editor suite are their umbrellas).
- **Neon rework, 2026-12-22** (`feat/neon-rework`, on top of `rework/fresh-start`): new models for the whole world, every town rebuilt and
  peopled, new light, rain and traffic. Unfinished: `design/art-wishlist.md`.


## Open branches (nothing pushed)
- **`feat/online`** (on top of `feat/android-demo`) waits for you to join it with a second client.
- **`feat/dev-tools`** (on top of `feat/neon-rework`) waits for your tour.
- **`feat/neon-rework`** waits for your playtest, then merges into `rework/fresh-start`.
- `art/tower-grey` (grey tower and town kit), `art/cutting-torch`, `art/server-stack`.

## Last session
2026-12-24, `feat/online`, not pushed: accounts, TLS and limits, chat channels and parties, and a tick that takes about half the time in a crowd
(1000 players 28.6 ms, was 52.3). Tested with two real clients on one machine, not with people or over the internet.
Before that, 2026-12-23: Footing and floor 1 of the Dead Tower in grey. It still waits for your answers; only then is it modelled.

## Content volume (`cargo run -q -p content-check` prints it)
108 items, 240 NPCs, 836 objects, 52 recipes, 4 quests, 11 abilities, 9 shops, 160 map squares, 29 Luau scripts.

## Waiting for you
**Dig again** (`docs/playtest.md`, first section, 10 minutes): does Excavation now feel like its own skill? And do the collectors give a reason to go on?
**Join your own server with two clients** and read the choices (`docs/playtest.md`, third section; `decision-log.md`, 2026-12-24).
**Walk the grey town and floor 1** (`docs/playtest.md`, second section, 10 minutes). **Tour the developer tools** (fourth section). **Walk the new world**: does it look and feel right? Then the map editor, and a play check
of combat, gathering and making, bank and shops.
**Review** the Dead Tower draft (`world/tower/content.md`).
Open questions: region names (placeholders, now also Concord and the Constant Clerk); whether to merge the rework
back over `art-direction-reassessment` or keep them apart.
