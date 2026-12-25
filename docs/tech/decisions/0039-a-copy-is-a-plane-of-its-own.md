# 0039: A copy of a place is a plane of its own

2026-12-25. Status: accepted. Plan: `docs/plans/2026-12-25-group-play.md`. In play: `docs/design/maps.md` > Instances.

## Context
A group needs a place nobody else can walk into: its own creatures, drops and fights. The world has one map, everything in it is
found by tile, and some 40 places in the server ask "is this on my plane?" before they let one thing touch another.

## Options
1. **A mark on every entity** saying which copy it is in. Every one of those places has to ask about it as well; one that forgets
   lets two groups hit, see or loot each other, and nothing shows it.
2. **A second `World`** for each copy. Clean, but characters, parties, trades and saves would have to move between worlds.
3. **A plane for each copy:** copy `n` of a tile is the same tile `n * 64` planes up.

## Decision
The third. Real levels run from -32 to 31 (`shared::coords::real_plane`), and copies start above them.
- Whatever compares planes keeps copies apart without knowing of them. A place that forgets a copy sees another plane and refuses: safe.
- Collision is read from the real plane, inside `CollisionMap`, so a copy costs no map.
- `TileCoord` **writes only its real plane**, to the wire and to saves. The client never learns of copies, and no save can name one.
- What a client or a script says about a level is a real one; the server puts it in the copy the player is in.
- An instance is a rectangle in `content/instances.toml`, with a door outside it. Creatures placed in it stand only in the copies. A character
  who begins there (a save, a crash) begins at the door, and a recovery cache from there waits at the door.

## Consequences
- Placed objects are shared between copies: one that is picked clean is so in all of them. Nothing in the first instance can be.
- A copy ends when nobody and nothing lying about is in it, so nothing a player could still pick up goes with it.
- A new kind of thing with a place is apart in copies if it keeps a `TileCoord` and compares planes, like everything else.

## Revisit if
An instance wants its own state of the map (doors opened, objects used up), or more than 200 copies are open at once.
