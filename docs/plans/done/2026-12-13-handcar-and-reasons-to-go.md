# The handcar, and a reason to go east

Status: **superseded by `2026-12-13-line-drones.md`; the handcar and its cargo bed were removed.** Was: **handcar built 2026-12-13, to be judged in play; reasons to go east still to do**. Built as option A, with
these changes: `GetOff` is a client message (the menu needs it, so "nothing else changes on the wire" no longer holds);
the relay room under the signal box is not built, so the handcar waits on the siding at the platform (x 40) and the
part is made at the existing workbench; the wreck lies across the line in the cokeworks (x 289 to 291, Salvaging 20 and
a pry bar). Objects go away per player with `cleared_by` in `objects.toml`.
Old status: **proposed**. Two of Milestone 2's boxes (`m2-roadmap.md`). The handcar changes the protocol and the world's
rules, so after approval it gets tests first and one review of the diff. Names and wording are drafts for you to change.

## The handcar
- **Getting it:** "The light up the line", a Rust Belt quest from the signal watcher (`travel.md`, `junction.md`):
  follow the light to the old relay room under the signal box, fix a maintenance handcar. The quest is a Luau script
  like Mara's. Level about 10, one skill check (Fabrication, a part to make).
- **Using it:** a **Handcar** object on the rails at the platform, option *Board* once the quest is done. On board you
  move at running speed with no run energy, only along rail tiles, and the walk path is limited to them. *Get off*
  from the menu at any rail tile. Nobody else is blocked by it; it is you on a rail.
- **Rail tiles:** the server learns them from objects in category `rail` (as it learns reach and options).
- **Protocol 29:** `Riding { entity, on }` to everyone who sees you, so the client draws the handcar under you and
  pumping. Nothing else changes on the wire.
- **A blockage:** the line east is closed by something you clear with a skill. **Decision for you**, below.
- **Tests first:** boarding needs the quest; only rail tiles are walked; no energy cost; off at the end; a blocked
  segment stops you; leaving the game ends the ride.

## Decision 1: how a blockage is cleared
- **A (recommended): objects that change with a variable.** The derailed wagon stands until `var.line_cleared` is set,
  then the map shows the track clear and the server stops blocking it. Doors and gates later work the same way, and
  the tick order already lists "object changes" as planned. Costs a server and client feature, about the size of the
  stairs work.
- **B: a rule only.** The wagon stays drawn, the handcar is let through once the variable is set. Cheap, but a wagon
  you "cleared" is still sitting there, and the player will notice.

## Reasons to go east (all your call: tone, names and jokes)
Pleasant Acres is satire and dry humour (`world.md`); the cokeworks is the working edge of the Rust Belt.
1. **Acres errands, by the residents' association** (recommended). Marjorie's committee wants things delivered and
   signed for, and every form is an obstacle. Uses the existing violation notices. Teaches the town's voice.
2. **The cokeworks job board** (recommended). The foreman pays for coke slag (Salvaging 15) and a pipe run
   (Fabrication); a place to level that the junction does not have.
3. **Better prices out there.** Dell's commissary buys what the junction undersells, and sells a part you need for
   Fabrication. No quest, only a reason to carry things.
4. **The convoy.** A Ranged and Defence quest on the dead highway. Later, once the handcar is in and there is a
   second fighting area to point at.
Recommendation: 1, 2 and 3 now, 4 with the next milestone.

## Order
Decision 1, then the handcar quest and ride, then the blockage, then the errands and job board.
