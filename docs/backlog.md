# Backlog (out of scope for Milestone 1)
- The Exchange, multiplayer, crews, Construction, Netrunning, other regions.
- Pathfinding performance beyond the slice: worst-case search is ~0.8 ms (see `docs/design/pathfinding.md`). Revisit
  with a smaller window for short targets, early exit or jump-point search before tens of concurrent players.
- Entities larger than 1x1, entity blocking, doors and other dynamic collision, projectile line of sight.
- Investigate why `godot --headless --import` segfaults (exit 139) on Windows with Godot 4.7.2 (the extension still
  loads afterwards; CI tolerates the exit code).
- Network hardening: connection cap and per-IP limits, rate limiting beyond the 8-intents-per-tick cap.
- Tick input record/replay file for deterministic replay of a whole session.
- Interest management with a chunk grid (8x8) instead of the O(players^2) scan, once player counts grow.
