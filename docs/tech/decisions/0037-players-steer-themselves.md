# 0037: Players steer themselves

2026-12-24. Status: replaced by ADR 0040 on 2026-12-25, except how the server checks a move the client makes at once (`Steer`, `Spot`, the budget, `turn`,
`Strides`), which the dodge still uses, free running, and how creatures chase.

## Context
The user did not like click-to-walk and asked for free movement and a modern camera. After a browser sketch of three schemes they
chose the classic one (A and D turn, Q and E step aside, F interacts, left mouse orbits, right mouse steers) and running
without run energy. The world, its content, its creatures' paths and its scripts all think in tiles and a 100 ms tick.

## Decision
- **We move at once; the server checks.** The client slides its own body along the walls (`shared::steer::slide`) and sends where it is
  and faces each tick (`Steer`). The server takes it if the way is open and the distance is within a budget, and answers `Steered`; if not, `PutBack`.
  It does not run the keys again: with one 100 ms tick that would put every correction on screen. The price is that a cheat can choose any legal way at
  legal speed, which is what an honest player can do too.
- **The budget** is running speed and a tenth, saved up for at most 12 ticks, so a late burst over TCP is believed and a speed hack is not. A dodge adds to
  it, and the server counts the charges itself.
- **A position is a `Spot`**, 1/256 of a tile, and the tile grid stays under it: `player.pos` is worked out from the spot, so
  reach, scripts, creatures, water and saves did not change. Nobody is saved between tiles.
- **`turn`** counts the times the server moved us (`Teleported`, `PutBack`), and a `Steer` from before one is dropped.
- **Onlookers** get `Strides`: whoever steers, each tick they moved, and their heading. Paths (`Moves`) stay for creatures and for walking to a thing.
- **Click-to-walk stays** for walking up to something you act on, for phones, and as a setting (off).
- **Jumping is only for show.** Nothing in the map has a height to jump over.
- **`RunEnergy` keeps its place in the protocol** and is never sent; saves drop the field, and older ones still load.

## Consequences
- Carried weight has no effect until something else uses it (`docs/backlog.md`).
- Creatures had to become as fast as we are: they chase at 5 tiles a second and sprint at 6.7 when behind, up to three leashes from home (protocol 42, `Pace`).
- The camera hangs low behind us. What was built to be seen from above is now seen from the street.

## Revisit if
People play each other for stakes over real distances (then the server has to rewind time), or maps get heights that matter.
