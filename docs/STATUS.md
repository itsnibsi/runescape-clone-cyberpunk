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
  developer build. It waits for your playtest. **`plans/2026-12-22-tower-engine.md`** steps 1 to 3 are done:
  "appears when" works in the game (`design/maps.md`). Next there: step 4, the skyline.
- New direction 2026-12-22: **the Dead Tower** (`world/tower/pitch.md`, draft content in `world/tower/content.md`);
  engine work in `plans/2026-12-22-tower-engine.md`.
- **The interface as data** (`plans/2026-12-22-ui-from-data.md`): steps 1 to 6 done: the look, the bank and the inventory
  are made from `content/ui` and follow it while the game runs. Next is step 7, the interface editor
  (`plans/2026-12-23-ui-editor.md`, proposed). Parked: client performance.
- **Developer tools** (`plans/2026-12-22-dev-tools.md`): built, newest on `feat/android-demo`; Claude played the tour (`playtest.md`, first section), your own is still welcome.
- Active plans: map editor, tower engine (rework and editor suite are their umbrellas).
- **Neon rework, 2026-12-22** (`feat/neon-rework`, on top of `rework/fresh-start`): new models for the whole world, every town rebuilt and
  peopled, new light, rain and traffic. Unfinished: `design/art-wishlist.md`.


## Open branches (nothing pushed)
- **`feat/dev-tools`** (on top of `feat/neon-rework`) waits for your tour.
- **`feat/neon-rework`** waits for your playtest, then merges into `rework/fresh-start`.
- `art/tower-grey` (grey tower and town kit), `art/cutting-torch`, `art/server-stack`.

## Last session
2026-12-22: developer tools (`plans/2026-12-22-dev-tools.md`, branch `feat/dev-tools` on top of `feat/neon-rework`): map editor release 2,
"appears when", a data editor with scripts (`F6`), `F5` from an edit to playing it, live reload of data, maps and scripts, errors with
line and suggestion, checks that run side by side. Then loose ends: a race in the gear restart test (it failed CI on Ubuntu), plan statuses, bank and shops in the playtest pack. The game is called Last Neon everywhere. Pick up at `plans/2026-12-22-ui-from-data.md`, step 3.

## Content volume (`cargo run -q -p content-check` prints it)
86 items, 230 NPCs, 788 objects, 43 recipes, 3 quests, 11 abilities, 8 shops, 156 map squares, 12 Luau scripts.

## Waiting for you
**Approve the interface editor's plan** (`plans/2026-12-23-ui-editor.md`).
**Tour the developer tools** (`docs/playtest.md`, first section). **Walk the new world** (second section): does it look and feel right? Then the map editor, and a play check
of combat, gathering and making, bank and shops.
**Review** the Dead Tower draft (`world/tower/content.md`).
Open questions: region names (placeholders, now also Concord and the Constant Clerk); whether to merge the rework
back over `art-direction-reassessment` or keep them apart.
