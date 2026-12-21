# 0030. A cell grid for interest management, measured first

2026-12-21.

## Context
`docs/tech/tick-order.md` and the backlog called interest management O(players squared). `bench_tick`
(`docs/tech/performance.md`) showed it: at 500 players in one town `stage_views` was 26 of 32 ms of the tick. At the
slice's scale (one player) none of this matters (0.01 ms); the change is justified by the 50 ms budget at the scale
the project says it is built for later, and by its being small: one pure type and one reshaped loop, no new concept.

## Decision
- `interest::EntityGrid` buckets every entity by plane and 64-tile cell (wider than `INTEREST_RADIUS +
  INTEREST_HYSTERESIS`), and `World::stage_views` merges, per player, the ascending known set with the ascending ids of
  the nearby cells. Entered / left lists, `Visibility`, `Sync` and all other messages are byte-identical to the old
  scan, because the merge visits ids in the same order and applies the same `visibility_change` rule.
- The grid is a `HashMap` that is only ever looked up by key, never iterated, so its order cannot reach the
  simulation. Candidate ids are sorted before use.
- "Whose look, work or ride changed this tick" is computed once as id lists, not looked up for every known entity of
  every player.
- Identity is proved by `bench_tick`'s `digest` and `out` hash (equal before and after, at six load levels), plus the
  existing suite.
- `FlagWindow` keeps a one-tile BLOCKED border so `can_step` on a tile inside it reads neighbours without bounds
  checks. Behaviour is unchanged (the existing window-versus-map test covers it).

## Not done
Search-buffer reuse in pathfinding (no measurable gain), batching `Sync` per cell, a pathfind rate limit, and any
change to the radius. Each waits for a number that asks for it.

## Revisit if
`bench_tick --players 1000` leaves the budget with spread-out players, or the views stage stops growing linearly in
players over a wide area (the guard in `loadtest_tests` will fail first).
