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
- **Next: cut 6**, bank, shop and equipment as containers plus scripts (the rework plan's cut order). Plan written,
  waiting for approval.
- The editor spine (`plans/2026-12-21-editor-1-spine.md`) is paused after step 2.
- Active plans: rework, editor suite, client performance (`plans/2026-12-15-client-performance.md`).

## Content volume (`cargo run -q -p content-check` prints it)
86 items, 80 NPCs, 571 objects, 43 recipes, 3 quests, 11 abilities, 8 shops, 156 map squares, 12 Luau scripts. All of it
carries over as TOML.

## Waiting for you
**Approve or change the cut 6 plan** (`plans/2026-12-22-cut6-bank-shop-equipment.md`, three choices in it).
Cut 5 (gathering and making as scripts) is done. **Play check** for combat and for gathering and making
(`docs/playtest.md`). Open questions: final title and region names (placeholders); whether to merge the rework
back over `art-direction-reassessment` or keep them apart.
