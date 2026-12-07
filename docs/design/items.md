# Items, inventory and ground items

Plan: `docs/plans/2026-12-07-items-inventory.md`. Equipment, bank and shop come next.

Code: `shared::inventory` (the slot container), `server/src/world/items.rs`, `client/scripts/ui/inventory_panel.gd`,
`client/scripts/ground_items.gd`.

## Inventory
- 28 slots. Slots are fixed; only the items in them are dragged. Onto an empty slot it moves, onto an item they swap.
  The client shows the move at once; the server answers every move, refused ones too, and its answer wins.
- A stackable item has one stack, never two, and is not split. Counts over 99,999 read `100K`, then `10M`.
- Left click is **Use**: the slot is lit and the next click picks another carried item, or a person, usable object or
  ground item. Nothing can be used on anything yet. Any other click ends the selection; `Esc` ends it and does its
  usual job.
- Right click: Use, Drop, Examine.
- Carried weight makes running cost more: at 63 kg it would cost double, a full load of scrap about 40% more.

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
An item is a table in `content/data/items.toml` with a `model` under `client/models/`.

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
Using items on things, eating, noted items, equipment, trading.
