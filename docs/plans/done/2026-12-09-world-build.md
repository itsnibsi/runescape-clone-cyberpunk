# Building the world

Status: **done, tried in play 2026-12-11.** Earlier: **asked for by the user, 2026-12-09**; steps 1 to 9 are built, waiting for play (step 5 without a dock button; the canal ends
at the highway; climb landings are checked by a test in `shared`, not by `content-check`) ("build the world scenes, preloading, stairs, scenery, cities,
interactions, mobs, quests; commit incrementally"). Runs alongside the rest of Milestone 1, which stays open. Frame:
`docs/world/world-plan.md`. Risky parts (protocol, saves) get tests first and a diff review.

## Steps (one commit or more each)
1. **Uncapped levels.** `TileCoord.plane` becomes a signed level (`i16`): 0 the ground, below ground negative, upper
   floors positive; no `PLANES` cap. Map files carry a level (`<sx>_<sy>.toml` stays level 0, others
   `<sx>_<sy>.L<n>.toml`). The wire sends levels zigzagged; saves read old `plane` numbers unchanged. The client lifts
   each level by a storey height and draws the player's level (and those under it when above ground; only its own
   below ground, with an underground light and no sky).
2. **Climbing, in scripts.** `on_object(key, option, fn)` handlers and a `move_to(x, y, level)` call (the engine's
   teleport, checked: walkable, mapped). Ladders, stairs, manholes and trapdoors are objects plus a few lines of Luau.
   `content-check` checks handler keys; a test checks that each climb lands on a walkable tile.
3. **Preloading.** The client builds squares two out, a few milliseconds a frame on the main thread (ADR 0017), shows
   them one out, and drops them with hysteresis; square data is read when first needed.
   Target: no frame over 33 ms while running across square edges.
4. **Areas by place.** Scenes move to `client/areas/<region>/<place>.tscn` (`rust_belt/junction.tscn`,
   `rust_belt/outskirts.tscn`, ...); an area scene states its level; the exporter walks the folders.
5. **A scatter brush.** A seeded generator that fills a rectangle of an area from a biome preset (ground mix, plants,
   clutter, clearings, kept paths), as ordinary nodes, so the land between towns is quick to make and then hand-edited.
6. **East along the Line** (world-plan milestone 2): squares 3 to 8 along the rails. The cokeworks (a high Salvaging
   site), the dead highway, the near edge of the Cul-de-Sacs and **Pleasant Acres**, a gated estate town with people,
   a shop and a bank; new pieces (houses, fences, slag, a footbridge, a gate) built in our look.
7. **Below ground and above.** The buried rail yard under the Rust Belt (level -1, a dungeon spanning more than one
   square, ladders and stairs in), and a two-storey building in Pleasant Acres (stairs up).
8. **Mobs.** Two or three new creatures with drop tables, placed by level band (slag rats at the cokeworks, scavengers
   on the highway, something worse in the rail yard).
9. **A quest** in Luau along the new stretch (the residents' association and the level crossing, `travel.md` step 3),
   with dialogue, a choice, items, a fight and a skill check.

## Checks
Tests for levels on the wire, in saves, in collision and in climbing; tests for climbs and map levels; the
world smoke walks into the new land, climbs down and back up; screenshots of each new place; frame time measured
crossing square edges with the dev view.

## Names
Places and people use working names from `docs/world/` and are the user's to change; display names live in data only.
