# Movement and pathfinding

Code: `shared/src/{coords,collision,pathfinding}.rs`.

- **Collision flags** (`u32` per tile): `BLOCKED`, edge walls `WALL_N/E/S/W`, corner walls `WALL_NE/SE/SW/NW`,
  `BLOCK_PROJECTILE`, `WATER`. A wall may be recorded on either side of an edge; both are honoured. Unloaded map
  squares read as `BLOCKED`. Storage is one 64x64 grid per (map square, plane), loaded on demand.
- **Diagonal steps** need all four orthogonal legs around the corner open and no corner wall on either tile, so
  nothing cuts corners.
- **Search:** BFS (not A*) on a 128x128 window centred on the start. Matches RS, is deterministic, and every
  step costs the same. Neighbour order is fixed (W, E, S, N, SW, SE, NW, NE).
- **Unreachable target:** the path leads to the explored tile with the smallest squared distance to the target;
  ties go to the shorter path, then the earlier-discovered tile. `reached = false`. Another plane gives an empty
  path.
- **Speed:** walk = 1 tile per beat (600 ms), run = 2 (`constants::step_ticks`). Run energy and weight are in `interaction.md` and `items.md`.
- **NPCs block NPCs** (server only, not in the collision map; `find_path_avoiding`). A wanderer whose next tile is taken
  drops the walk; a route walker or one going home goes round, and with no way round waits 3 beats and squeezes past.
  A chasing NPC never squeezes. A respawn waits until its tile is free. Players neither block nor are blocked.
- **Limits:** paths are searched for a 1x1 mover; no doors or other dynamic collision, line of sight.
- **Performance:** `cargo run --release -p shared --example path_bench`. About 0.8 ms a search in the worst cases
  (target outside the window or sealed off). `CollisionMap::window` copies the window's flags once into a `FlagWindow`, so
  the BFS never touches the hash map; a cache inside `CollisionMap::get` was rejected because the map would stop being
  `Sync`. One search per player per tick. Before many concurrent players: a smaller window for short targets, early exit
  or jump-point search (`docs/tech/performance.md`).
