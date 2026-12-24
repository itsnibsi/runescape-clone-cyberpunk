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
- Cut 7 (death, abilities, implants, departures) is built as scripts on `fix/crowd-and-shaders`; it waits for a play check. Cut 8 (generic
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
- **Developer tools** (`plans/2026-12-22-dev-tools.md`): built, newest on `feat/android-demo`; Claude played the tour (`playtest.md`, "Played by Claude"), your own is still welcome.
- Active plans: map editor, tower engine (rework and editor suite are their umbrellas).
- **Neon rework, 2026-12-22** (`feat/neon-rework`, on top of `rework/fresh-start`): new models for the whole world, every town rebuilt and
  peopled, new light, rain and traffic. Unfinished: `design/art-wishlist.md`.
- **Quality passes, running since 2026-12-23** (`feat/quality-passes`, the newest work, not pushed): each region's own light and weather, sound,
  the countryside, Footing and floor 1, people with things to do, wildlife. The City's gate
  square, service streets, welded east door and impound yard are in. The countryside's people work, and the login and arrival stutter is mended. All four sides of the ring stand, peopled, with crossings. Tools show in the hand and every water spot has its own look. In work: the Cokeworks, Greenhouse Seven's crops, City shop fronts.

## Open branches
- **`feat/quality-passes`** (on top of `fix/crowd-and-shaders`, not pushed); `quality/*` are its helpers' branches.
- **`fix/crowd-and-shaders`** (on top of `feat/android-demo`, not pushed): the audit's fixes and cut 7.
- **`feat/android-demo`**: pushed, draft pull request 5 into `main`.
- **`feat/dev-tools`** (on top of `feat/neon-rework`) waits for your tour.
- **`feat/neon-rework`** waits for your playtest, then merges into `rework/fresh-start`.
- `art/tower-grey` (grey tower and town kit), `art/cutting-torch`, `art/server-stack`.

## Last session
2026-12-24: quality passes (decisions in `decision-log.md`, places in `world/city-streets.md` and `world/countryside.md`). The City's queues,
back streets, east door and impound yard; cars keep clear of things; the spire no longer hides the player (`whole_cutaway.gd`); a person
is one mesh. The user approved the look of Grainhold and Footing and asked for the rest to go on without waiting. Next: people for
the ring, the car routes, then a walk through it all. After that, cut 8.

## Content volume (`cargo run -q -p content-check` prints it)
88 items, 253 NPCs, 947 objects, 45 recipes, 4 quests, 11 abilities, 9 shops, 160 map squares, 25 Luau scripts.

## Waiting for you
**Watch the trailer** (`world/trailer.md`): is this the story, and is floor sixty-one's resident a keeper?
**Watch the play bot's videos** (`plans/2026-12-23-play-bot.md`) and answer the questions in each report, from a phone.
**Walk the town and floor 1** (`docs/playtest.md`, first section, 10 minutes), now modelled, with Pry or Rip and a sweeper you can dodge.
**Listen to the world** and tour the quality passes (second section). **Tour the developer tools** (third section). **Walk the new world**: does it look and feel right? Then the map editor, and a play check
of combat, gathering and making, bank and shops.
**Review** the Dead Tower draft (`world/tower/content.md`).
Open questions: region names (placeholders, now also Concord and the Constant Clerk); whether to merge the rework
back over `art-direction-reassessment` or keep them apart.
