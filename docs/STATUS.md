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
- **Next: combat to Luau (cut 4, approved: `plans/2026-12-21-cut4-combat-to-luau.md`, steps 1 to 7 done; waiting for your play check). Step 4, the thin slice,** on the new core: walk, gather, talk, fight, shop, all as TOML + Luau. First the
  cut order in the plan's Log, then break up `server/src/world/mod.rs`, then move combat to script.
- The editor spine (`plans/2026-12-21-editor-1-spine.md`) is paused after step 2.
- Active plans: rework, editor suite, client performance (`plans/2026-12-15-client-performance.md`).

## Content volume (`cargo run -q -p content-check` prints it)
86 items, 80 NPCs, 571 objects, 43 recipes, 3 quests, 11 abilities, 8 shops, 156 map squares, 12 Luau scripts. All of it
carries over as TOML.

## Waiting for you
Cut 5 (`plans/2026-12-21-cut5-work-to-luau.md`) is approved and under way; steps 1 to 5 done (gathering and making are scripts, the Rust rules are deleted), step 6 (acceptance) next. **Play check** for combat (`docs/playtest.md`). Open questions: final title and region names (placeholders); whether to merge the rework
back over `art-direction-reassessment` or keep them apart.
