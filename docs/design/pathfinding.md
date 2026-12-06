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
- **Speed:** walk = 1 tile/tick, run = 2 (`advance`). Run energy and weight are not modelled yet.
- **Limits:** entities are 1x1; no entity-vs-entity blocking, doors or dynamic collision, line of sight.
