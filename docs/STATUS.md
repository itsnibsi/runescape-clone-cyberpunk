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
  developer build. It waits for your playtest. **Next: `plans/2026-12-22-tower-engine.md`**; its steps 2 and 3 make
  `var`/`from`/`until` ("appears when") work in the game, which today shows and blocks everything.
- New direction 2026-12-22: **the Dead Tower** (`world/tower/pitch.md`, draft content in `world/tower/content.md`);
  engine work in `plans/2026-12-22-tower-engine.md`.
- Parked: the interface as data (`plans/2026-12-22-ui-from-data.md`) and client performance.
- Active plans: map editor, tower engine (rework and editor suite are their umbrellas).
- **Neon rework, 2026-12-22** (`feat/neon-rework`, on top of `rework/fresh-start`): new models for the whole world, every town rebuilt and
  peopled, new light, rain and traffic. Unfinished: "appears when" (above); `design/art-wishlist.md`.


## Open branches (nothing pushed)
- **`feat/neon-rework`** waits for your playtest, then merges into `rework/fresh-start`.
- All `feat/map-editor*` and `feat/editor-*` branches are merged; their worktrees can go.
- `art/tower-grey` (grey tower and town kit), `art/cutting-torch`, `art/server-stack`.

## Last session
2026-12-22: the neon rework. Kits are built by `studio art neon` (ADR 0035), checked with `studio look` (a tour of pictures
with frame times). Also: heaps run dry for a while (protocol 38), a driverless freight, a dev server that reads content faster,
and a map editor nearer its budgets: moving 500 mirrored things takes 75 to 110 ms (limit 50; the rest is redrawing), the problem check 31 to 34
(limit 30).

## Content volume (`cargo run -q -p content-check` prints it)
86 items, 230 NPCs, 788 objects, 43 recipes, 3 quests, 11 abilities, 8 shops, 156 map squares, 12 Luau scripts.

## Waiting for you
**Walk the new world** (`docs/playtest.md`, first section): does it look and feel right? Then the map editor, and a play check
of combat, gathering and making, bank and shops.
**Review** the Dead Tower draft (`world/tower/content.md`).
Open questions: final title and region names (placeholders, now also Concord and the Constant Clerk); whether to merge the rework
back over `art-direction-reassessment` or keep them apart.
