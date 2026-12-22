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
- Cut 6 (bank, shop, equipment) is built as scripts and merged; it waits for a play check. The content developer
  improvements are merged too. **The merged tree has not been checked: run `studio check`, `studio test --scenarios` and
  `studio check --godot` first.**
- **Top task: finish the map editor** (`plans/2026-12-22-map-editor.md`, `design/map-editor.md`). It is not merged yet,
  so F4 does nothing on this branch. See Last session.
- New direction 2026-12-22: **the Dead Tower** (`world/tower/pitch.md`, draft content in `world/tower/content.md`);
  engine work in `plans/2026-12-22-tower-engine.md`, after the editor.
- Parked: the interface as data (`plans/2026-12-22-ui-from-data.md`) and client performance.
- Active plans: map editor, tower engine (rework and editor suite are their umbrellas).

## Open branches (not merged, nothing pushed)
- `feat/map-editor-ui` (16fbc7b): editor window, panels and core up to ebcc86a; its own smoke passed.
- `feat/map-editor-core`: two newer core commits (`var`/`from`/`until`, warnings) and a `wip:` commit of `::reload maps`.
- `art/tower-grey` (grey tower and town kit), `art/cutting-torch`, `art/server-stack`.

## Last session
2026-12-22, overnight with parallel agents; stopped before the editor was finished. Next, in order: check the merged
tree; finish `::reload maps`; merge core then window into this branch; see that `var`/`from`/`until` pass through
`client-ext/src/map_document/values.rs`; rebuild, run `client/scripts/editor/editor_smoke.gd`; polish (walls hard to see
from above, blank palette thumbnails, redraw 10-80 ms against 4-8, no crash recovery). The town needs the sky camera:
the default one cannot see the tower. At most two compiling agents at once, and they commit each step.

## Content volume (`cargo run -q -p content-check` prints it)
86 items, 80 NPCs, 571 objects, 43 recipes, 3 quests, 11 abilities, 8 shops, 156 map squares, 12 Luau scripts. All of it
carries over as TOML.

## Waiting for you
**Review** the Dead Tower draft (`world/tower/content.md`). **Confirm the grey shapes** (nothing placed): the cutting torch (branch `art/cutting-torch`, A recommended) and the server
stack (branch `art/server-stack`, B recommended: cut its second back rack down).
**Play check** for combat, gathering and making, and bank and shops
(`docs/playtest.md`). Open questions: final title and region names (placeholders); whether to merge the rework
back over `art-direction-reassessment` or keep them apart.
