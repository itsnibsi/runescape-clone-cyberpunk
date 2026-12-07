# Items, inventory, equipment and ground items

Plans: `docs/plans/2026-12-07-items-inventory.md`, `2026-12-08-equipment.md`. Bank and shop come next.

Code: `shared::inventory` (the slot container), `server/src/world/items.rs`, `client/scripts/ui/inventory_panel.gd`,
`client/scripts/ground_items.gd`, `server/src/world/equipment.rs`, `shared::equipment`,
`client/scripts/ui/equipment_panel.gd`.

## Inventory
- 28 slots. Slots are fixed; only the items in them are dragged. Onto an empty slot it moves, onto an item they swap.
  The client shows the move at once; the server answers every move, refused ones too, and its answer wins.
- A stackable item has one stack, never two, and is not split. Counts over 99,999 read `100K`, then `10M`.
- Each item has its own options (`actions` in content), and the first is what a left click does: **Wear** or **Equip**
  for gear. With none of its own, a left click is Use.
- **Use**: the slot is lit and the next click picks another carried item, or a person, usable object or
  ground item. Nothing can be used on anything yet. Any other click ends the selection; `Esc` ends it and does its
  usual job.
- Right click: the item's own options, then Use, Drop, Examine.
- Carried weight makes running cost more: at 63 kg it would cost double, a full load of scrap about 40% more.

## Equipment
- 12 gear slots: head, body, legs, hands, feet, main hand, off hand, back, neck, ring, ammo, pocket.
- **Equip** (hands) or **Wear** (the rest) puts an item on. A filled slot swaps: the old item takes the inventory slot
  the new one left, so it always fits.
- In the Equipment window a left click is **Unequip**, to the first free slot; with none, "Your inventory is full."
- Worn items weigh as much as carried ones. Nothing worn gives bonuses or has requirements yet.
- Head, main hand, off hand and back show on the character, to others too (`docs/design/characters.md`).
- Equipping and unequipping save the character at once, with `equip` and `unequip` audit lines.
- The Implants tab is empty until implants exist.

## On the ground
- Drop puts the whole stack on your tile. It is yours alone for 1 minute, anyone's for 2 more, then gone.
- A stackable dropped again on the same tile joins your pile while that pile is still only yours.
- **Pick up** walks onto the tile. Walking over an item never collects it.
- Names stand in a column over each tile, newest on top (a left click takes it). Unstackables of a kind share a line
  (`Scrap steel ×3`), stacks show their size (`Scrip (500)`), and past 6 lines the last says how many more. Labels are
  not clickable.
- Spawned items (placed in the area scene) are public and return 1 minute after being picked up.
- Ground items do not survive a server restart.

## Content
An item is a table in `content/data/items.toml` with a `model` under `client/models/`. Gear also has
`wear = { slot, model }`, whose model (under `client/models/worn/`) is needed in the slots that show.

After adding one:
1. Build its model (`client/tools/make_item_models.gd` makes the simple ones).
2. `godot --path client -s res://tools/render_item_icons.gd` (opens a window), then
   `godot --headless --path client --import`.
3. `cargo run -p content-check -- --write`.

`content-check` fails if a model or icon is missing.

## Dev command
`::item <name> [count]` in chat, e.g. `::item scrip 500`. Only on a server started with `--dev`, which a debug build of
the game does for its own local server.

## Not yet
Using items on things, eating, noted items, bonuses and requirements, two-handed and stacking gear, trading.
