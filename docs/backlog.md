# Backlog (out of scope for Milestone 1)
- The Exchange, multiplayer, crews, Construction, Netrunning, other regions.
- Pathfinding performance: benchmark worst-case (open ground) searches in release and cache the map-square lookup in
  `CollisionMap::get` before the server tick depends on it.
- Entities larger than 1x1, entity blocking, doors and other dynamic collision, projectile line of sight.
- Investigate why `godot --headless --import` segfaults (exit 139) on Windows with Godot 4.7.2 (the extension still
  loads afterwards; CI tolerates the exit code).
