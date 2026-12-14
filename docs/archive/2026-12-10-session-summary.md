# Catch-up: building the world (9 to 10 December 2026)

Written for Nico to read after sleeping. The "Overnight" section at the bottom is updated as work goes in.

## Where things stood when you went to bed

Committed:
- **Frame of the world** settled in `docs/world/`: City due east at the Line's end, PvP only inside the Cordon,
  underground as pockets rather than a basement under every block, uncapped height levels, a reputation word per
  faction, names decided region by region.
- **Levels**: any number of floors up or down; ladders, hatches, manholes and stairs run from Luau.
- **Streaming**: map squares are built ahead of you a little each frame.
- **Content**: land east to Pleasant Acres (cokeworks, dead highway, streets, the gated estate), a rail yard
  underground with the Shunter, a clubhouse with an upstairs archive, slag rats and scavengers.
- **The level crossing quest**, with quest markers in the world and on the minimap.
- **Your first ten notes**: upstairs view fixed (a backdrop plane was hiding the floor below), popups stay on their
  target and stack, bigger names, no "You", lockboxes and the second bank removed, `::home`.

Being worked on as you left, and since committed: the redrawn landscape (one piece, x -64..575 by y -64..127,
organic ground, lines that cross it, a power line to steer by) and clearer lighting (haze by distance instead of
fog over your feet).

## What you asked, and what I made of it

| You said | What it means for the work |
|---|---|
| The world is open and fluid, not separate little blocks | Lay out the land as one thing; services only in towns |
| Build it super well, to our lore | Lore is thin; I follow `docs/world/` and mark anything new as working text |
| Quality, performance, easy to understand, open world | Measure frame times; explain skills and goals on screen |
| It leans too post-apocalyptic; it is also cyberpunk | Put working technology in every area (see Overnight) |
| Keep going until the limit runs out | No waiting for approval overnight; choices are listed here for you to overrule |

## Choices made without you (overrule freely)
- All names, examine lines and quest text are working drafts. The largest lore call: the crossing deed says the
  crossing belongs to the junction.
- The old outskirts scene was replaced by the generated landscape. It had no hand edits.
- The junction got two short road stubs and lost five trees, to join the roads outside.
- Quest start hints and Mara's journal entry are new working text (`content/data/quests/<name>.toml`).
- Fog and light above ground were changed to make the land readable. Constants are at the top of
  `client/scripts/world_view.gd` (`HAZE_FROM`, `HAZE_TO`, `HAZE`).
- Quest guidance: option A (a marker), which I had recommended and you did not object to.

## Considered, and left alone
- **Hills and slopes**: they touch collision, movement and clicking; they deserve their own plan.
- **A faint trail on the ground** for quests: needs long-distance route finding and walks you through the world.
- **One huge editor scene**: slow to edit and bad for git; `client/world_overview.tscn` shows all areas together
  instead.
- **Building map squares on worker threads**: tried earlier, corrupted rendering resources (ADR 0017).

## Known gaps
- Keeping the deed has no consequence yet.
- Milestone 1 boxes stay unticked until you have played them.

## To play
Close the game, `cargo build -p server -p client-ext`, F5. `::home` returns to the start, `::tele x y [level]`
jumps, `::var crossing 0` replays the quest, `::setlevel salvaging 5` opens the jammed drawer.

## Overnight
1. **One landscape, light and smooth streaming** (committed). The land is generated as one piece
   (`client/tools/make_world.gd`). Walking into a new square used to stall one frame for about 52 ms; the worst frame
   on a long walk is now 20 ms (ground meshes built in bulk, one square added or freed per frame). All checks and the
   Godot smoke tests pass.
2. **The cyberpunk half** (committed). Technology that still works, in every area: public terminals whose notices tell
   you where things are, vending machines that sell ration bars, advertising screens, relay masts, camera poles, line
   cabinets, solar panels, downed drones, courier drones overhead and air traffic going to and from the City. Little
   neon. All notice and advert text is a working draft in `content/scripts/server/objects/street_tech.luau`.
3. **Constitution, Strength, Defence** (committed). Your question: only Attack and Constitution were gaining XP. The
   Skills window now has "Fights train" with a button for Attack, Strength and Defence (sword, fist, shield), and every
   skill says what it does when you hover it. Attack = how often you hit, Strength = how hard, Defence = how often
   you are missed, Constitution = health. I built this without your approval of a plan
   (`docs/plans/done/2026-12-10-combat-style.md`); it is small and easy to change.
4. **Quest journal** (committed). A fourth tab beside the inventory: each quest with what to do now, or, if you have
   not started it, where to go. Mara's errand is now in it too, with a marker like the crossing quest. With both quests under way, the marker
   shows the crossing's step; the journal shows both.
5. **Indoors** (committed). Walls between you and the camera drop to a kerb while you are inside a building.
