# 0029. People are visible at 40 m and named at 17 m

2026-12-16. Replaces the radius in ADR 0005; the rest of that record stands.

## Context
At 15 tiles the world looked empty: a guard on the tracks, the doctor and everyone fishing did not exist until you
were nearly beside them, while scenery drew for over 100 m. The vision asks for a world that looks lived in.

## Decision
- `INTEREST_RADIUS` is 40 tiles (dropped beyond 42).
- The client draws everyone it is told of, and shows name tags and ground item names only within 17 m of the player
  (`NAME_REACH`), or the distance would fill with text.

## Measured
`studio godot route`, idle average, 15 to 40: Junction 11.0 to 12.0 ms, Cokeworks 7.5 to 7.6, the highway 6.4 to 6.5,
Pleasant Acres 7.3 to 7.7. The four arrival stops that were over budget before are still over.

## Revisit if
A place gets crowded enough that 40 m means hundreds of entities (the market town at full size, or multiplayer). The
next step would be a smaller radius for players and animation LOD, not a smaller world.
