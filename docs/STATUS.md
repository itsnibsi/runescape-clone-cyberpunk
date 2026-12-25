# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **Old School combat waits for your play** (`plans/2026-12-25-old-school-combat.md`): steps 1 to 3 are built (rules, Combat window, balance). Step 4 deletes abilities, adrenaline, parry and dodge once you say so.
- **You finished the whole playtest on 2026-12-25** with nothing sent back, so everything built until then is signed off and its plans are in git.
- **The engine is small and the game is data and scripts** (ADR 0032): combat, gathering, making, bank, shops, equipment, death, implants and departures are TOML and Luau. Parked: a generic
  container message (`backlog.md`).
- **Editors in the running game:** the map (`F4`), data (`F6`), windows (`F7`): `design/map-editor.md`, `data-editor.md`, `ui-editor.md`. Older plans still open: `2026-12-21-editor-suite.md`,
  `2026-12-22-ui-from-data.md`, `2026-12-23-ui-editor.md`, `2026-12-15-client-performance.md`.
- **The Dead Tower** (`world/tower/pitch.md`): the town, floor 1 and the boss for five in the lift shaft stand; things "appear when" (`design/maps.md`).
- **Click to walk** is the one set of controls (ADR 0040), running is free.
- **Towards a large MMO** (`plans/2026-12-24-online.md`, ADR 0036): stages 1 to 4 of 6 are built: joining over TLS, whispers, parties, trade, the Exchange, running a realm (ADR 0038), group
  play (ADR 0039). Next is stage 5, regions in processes of their own.
- **Skills:** the gathering and making skills, Excavation with its collectors, and Bounty Hunting (`design/skills.md`).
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
2026-12-25: online stages 3 and 4, click to walk (ADR 0040), the playtest signed off, Old School combat built up to your play; all on `feat/new-skills`. Never tried: real people, a slow line, a week untended.

## Content volume (`cargo run -q -p content-check` prints it)
113 items, 258 NPCs, 969 objects, 52 recipes, 4 quests, 13 abilities, 9 shops, 160 map squares.

## Waiting for you
**Play the new combat**, 10 minutes: `playtest.md`.
**Watch the trailers** (`world/trailer.md`): which story sells the game?
**Read the choices** made for you (`decision-log.md`, 2026-12-24 and 25), and **review** the Dead Tower draft (`world/tower/content.md`).
Open questions: region names (placeholders, now also Concord, the Constant Clerk and the Superintendent).
