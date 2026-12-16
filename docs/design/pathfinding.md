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
- **Speed:** walk = 1 tile per beat (600 ms), run = 2 (`constants::step_ticks`). Run energy is in `interaction.md`; weight is not modelled yet.
- **NPCs block NPCs** (server only, not in the collision map; `find_path_avoiding`). A wanderer whose next tile is taken
  drops the walk; a route walker or one going home goes round, and with no way round waits 3 beats and squeezes past.
  A chasing NPC never squeezes. A respawn waits until its tile is free. Players neither block nor are blocked.
- **Limits:** paths are searched for a 1x1 mover; no doors or other dynamic collision, line of sight.
- **Performance** (`cargo run --release -p shared --example path_bench`, 1000 iterations each, median per search):

  | Case | Before | After |
  |---|---|---|
  | open ground, target 60 tiles away | 3.84 ms | 0.77 ms |
  | open ground, target 60 diagonal-ish | 3.89 ms | 0.75 ms |
  | open ground, target outside window | 4.40 ms | 0.78 ms |
  | sealed pocket target (explores the full window) | 4.49 ms | 0.82 ms |

  The speed-up comes from `CollisionMap::window`, which copies the 128x128 search window's flags once (row spans per
  map square) into a `FlagWindow`; the BFS then never touches the hash map. A cache inside `CollisionMap::get` was
  rejected: `get(&self)` would need interior mutability and the map would stop being `Sync`. What remains is the BFS
  itself (about 16k tiles, mostly diagonal-rule lookups). The server runs at most one search per player per tick, so
  roughly 60 worst-case searches fit the 50 ms soft budget of a 100 ms tick; fine for the slice. Revisit (smaller window for
  short targets, early exit, jump-point search) before concurrent players reach the tens.
