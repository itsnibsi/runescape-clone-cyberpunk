# Items, inventory and ground items (M1 step 10, part 1 of 4)

Status: **approved 2026-12-07** (with the corrections folded in below), **built**; awaiting the verdict in play.

Step 10 is built in four parts: this one, then equipment, bank and shop. XP drops and level-up messages move to step 12,
when something first gives XP.

## Intent
Give the player things to carry, drop and pick up. Everything later (equipment, bank, shop, skills) moves items through
what is built here.

## Decided with the user
- 28 slots. The slots are fixed; only the **items** in them can be dragged.
- A stackable item has **one stack**. It never occupies two slots and cannot be split.
- Right-click on a carried item offers Use, Drop and Examine.
- **Left click on a carried item is Use:** it selects the item, and the next click picks what to use it on: another
  carried item or something you can interact with in the world. Nothing can be used on anything yet.
- Dropped items are private for 1 minute, public for 2 more, then gone.
- Ground items are never picked up by walking over them. They have their own actions, **Pick up** and Examine.
- Several different test items.
- Icons are rendered from small 3D models, which also show on the ground.
- Carried weight makes running cost more energy.
- The inventory is saved, and the server logs items created, destroyed and moved.
- A few pieces of salvage lie in the yard and reappear, and `::item` in chat gives items for testing.

## Builder's calls (correct any of these)

**In the inventory**
- Dragging an item onto an empty slot moves it; onto another item, the two swap.
- While an item is selected its slot is lit and the hover line reads "Use Rag -> Mara". Using it answers "Nothing
  interesting happens.". Clicking the ground (which walks), the same item again or anything else ends the selection;
  `Esc` ends it and still does its usual job.
- In the world, Use works on people, usable objects and items on the ground.
- Hovering shows the name. A stack shows its count, shortened when large (`100K`).
- Picking up a stackable you already hold adds to your stack, even with a full inventory. Otherwise a full inventory says
  "Your inventory is full." and the item stays where it is.

**On the ground**
- Drop drops the whole stack. The same stackable dropped again on that tile by you joins the pile.
- Several items on one tile are all listed in the right-click menu. Left click picks up the newest.
- They highlight on hover and get the square mark when clicked, like everything you can use.
- Items lying in the yard are public and reappear 1 minute after being taken. Ground items do not survive a server
  restart.

**Other**
- A new character starts with nothing.
- A full load of scrap (about 25 kg) drains run energy about 40% faster than empty pockets.
- `::item <name> [count]` works only on a dev server (the one a debug build of the game starts). Commands are not shown
  to other players.
- Ten items: scrap steel, raw canal fish and scrip, plus copper wire (stacks), spent cells (stacks), rag, empty tin,
  pipe wrench, plank and ration bar. Their models are simple ones of our own.

## Not in this part
Equipment, bank, shop, noted items, using one item on another, eating, trading between players, drag-to-bin.

## Approach
- **Server owns every item.** The client sends intents (move slot, drop slot, take) and draws what comes back.
- **One container type** in `shared` (slots, stacking, add, remove, swap), used by the server now and the bank and shop
  later.
- **Saving.** The inventory joins the character snapshot (schema 4). A drop or a take saves that character at once, so
  a crash cannot leave one item in two places. An item the content no longer defines stays in the save.
- **Audit log.** A new table, written by the persistence actor: tick, character, item, count, reason.
- **Icons** are rendered once by a Godot tool script into committed PNGs, like the interface textures. The Rust
  `tools/icon-render` stub cannot render Godot models, so it is removed.
- **Yard spawns** are placed in the area scene and exported with the map, as NPCs are.

## Files
- `shared`: new `inventory` module; `content` (item model); `map` (item spawns); `protocol` (version 11).
- `server`: `world` (inventory, ground items, take and drop, weight, `::item`); `persist` (schema 4, audit table);
  `main` (`--dev`).
- `client-ext`: send and receive; item definitions in `ContentLibrary`.
- `client`: inventory panel (replaces its placeholder), ground items in the world, menu entries, icon tool, map export
  addon.
- `content`: item models, yard spawns.
- Docs: new `design/items.md` and `design/economy.md` (sources and sinks), persistence, protocol, tick order,
  CLAUDE.md.

## Tests (written first)
- Container: stacking into one stack, full inventory, count limit, swap and move, removing.
- Server: drop and take; private then public then gone, by tick; another player cannot take a private item; two players
  taking the same item, one gets it; spawns reappear; weight drain; `::item` refused without `--dev`.
- Persistence: an old save loads with an empty inventory; items survive restart; a drop is saved immediately; audit rows
  match what happened.
- Godot smoke: drag moves the item and not the slot, right-click Drop, the item shows on the ground, Take brings it back.

## Done when
You pick up scrap in the yard, see it in your inventory with an icon, drag it about, drop it, take it again, log out and
find it still there.

---

# Implementation tasks (inline on `main`, tests first, a commit each)
1. `shared`: `inventory` (container), protocol 11, item `model`, map `[[item]]` spawns.
2. `server`: inventory, ground items, drop, pick up, use, weight, `::item` with `--dev`.
3. `server`: save schema 4, audit table written with the save.
4. `client-ext`: intents, events, item definitions, `--dev` for the local server.
5. Content and art: ten items, model and icon tools, yard spawns, map export.
6. `client`: inventory panel, ground items, Use.
7. Docs and screenshot.

## Review focus
1. Two players picking up the same item on the same tick: one gets it.
2. Dragging with a stale view (slot changed under the pointer) never duplicates or destroys.
3. A drop followed by a crash cannot leave the item both carried and logged as dropped.
4. A save holding an item the content no longer has loads and keeps it.
5. `::item` with silly numbers (0, huge, unknown name) does no harm.
