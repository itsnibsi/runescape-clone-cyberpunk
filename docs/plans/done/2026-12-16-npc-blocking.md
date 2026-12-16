---
status: done
milestone: m3
depends: []
updated: 2026-12-16
---
# NPCs don't walk over each other

Status: done, merged into main after the user's playtest.

## Goal
Two NPCs never stand on the same tile. A wanderer goes somewhere else, a route walker goes round, and a pack of
dogs spreads out around you instead of merging into one dog. Players still walk through NPCs and each other.

## How
Occupancy is checked on the server, from NPC footprints, in the existing entity-id order (so it stays deterministic).
Static collision in `shared` is not changed: player pathing and the client's early movement are untouched. No protocol
or save changes.

## Steps
1. **No step onto another NPC.** Before a wander, route or walk-home step in `npc.rs`, check the tile. Taken: a wanderer
   drops the walk and picks again after a beat; a route walker or one going home searches again treating NPCs as walls.
   Tests in `npc_tests.rs`: two wanderers never share a tile over a long seeded run; a patroller goes round a still NPC;
   two patrollers head-on both get past; same seed, same town.
2. **Chasing.** `fight_ai` in `combat.rs` searches with the other NPCs as walls (a predicate added to the search in
   `shared::pathfinding`), so attackers take different sides; with no side free it waits.
   Tests in `combat_tests.rs`: several dogs on one player end on different tiles; one behind another in a one-wide
   passage waits, then moves up when the front one dies. Run `path_bench` to check the search is no slower.
3. **Appearing.** A respawn whose home tile is taken waits until it is free. (`relocate` already checks this.)
   Test: an NPC standing on the home tile delays the respawn.
   Docs for all three: `design/pathfinding.md` (Limits), `tech/tick-order.md` if a stage's wording changes.

## The one call that is yours
A walker with no way round at all (someone standing still in a doorway on its route):
- **A. Squeeze past after about 3 beats** (recommended). Nobody gets stuck for good; rare brief overlap.
- **B. Wait for as long as it takes.** Never overlaps, but a patrol can freeze until the other one moves.
- **C. Give up and head for its next stop.** Never overlaps or freezes, but it may skip part of its route.

This is for peaceful walking only. Attackers always wait, or the rule would be pointless in a fight.

## Risks
- Fights change: fewer enemies can hit you at once, and a doorway becomes a place to take them one by one.
- Chasing searches every step; a pack that is boxed in searches the full window each time. Stop retrying for a beat
  if that shows up in tick time.

## Out of scope
Players blocking NPCs or each other, NPCs stepping aside for you, NPCs larger than one tile beyond what footprints give.

## Checking
`studio check --changed` at commit, then launch it: watch the market street, and pull three dogs at once.

## Log
- 2026-12-16 User picked A (squeeze past). All three steps built in one commit on the branch.
- 2026-12-16 Playtested and merged.
