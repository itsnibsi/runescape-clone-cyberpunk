# Items, inventory, equipment, bank, shops and ground items

Code: the engine owns containers and every move between them (`shared::inventory`, `shared::containers` from
`content/data/core/containers.toml`, `server/src/world/{items,equipment,stored,shelf}.rs`); what opens the bank, and what a
shop charges and refuses, are scripts (`content/scripts/server/objects/bank.luau`, `shops/trade.luau`); client
`scripts/ground_items.gd` and `scripts/ui/{inventory,equipment,bank,shop}_panel.gd`.

## Inventory
- 28 slots. Slots are fixed; only the items in them are dragged. Onto an empty slot it moves, onto an item they swap.
  The client shows the move at once; the server answers every move, refused ones too, and its answer wins.
- A stackable item has one stack, never two, and is not split. Counts over 99,999 read `100K`, then `10M`, `2.1B` and
  `1T`, never rounded up. Shop prices and money read the same way, with the exact figure on hover.
  The colour goes with the letter: yellow without one, then white (K), green (M), blue (B) and violet (T).
- Each item has its own options (`actions` in content), and the first is what a left click does: **Wear** or **Equip**
  for gear. With none of its own, a left click is Use.
- **Use**: the slot is lit and the next click picks another carried item, or a person, usable object or
  ground item. So far only an ingredient used on its station does anything (`skills.md`). Any other click ends the selection; `Esc` ends it and does its
  usual job.
- Right click: the item's own options, then Use, Drop, Examine.
- Carried weight makes running cost more: at 63 kg it would cost double, a full load of scrap about 40% more.

## Equipment
- 12 gear slots: head, body, legs, hands, feet, main hand, off hand, back, neck, ring, ammo, pocket.
- **Equip** (hands) or **Wear** (the rest) puts an item on. A filled slot swaps: the old item takes the inventory slot
  the new one left, so it always fits.
- In the Equipment window a left click is **Unequip**, to the first free slot; with none, "Your inventory is full."
- Worn items weigh as much as carried ones. Fighting bonuses are the `gear` table (`combat.md`); nothing has
  requirements yet.
- **Ammunition** (the ammo slot, the one `containers.toml` lists under `piles`) is the one thing that stacks when worn: more of the same goes on the pile, and it comes
  off, or out of the bank, all together.
- Slots listed under `shown` (head, main hand, off hand, back) show on the character, to others too (`characters.md`).
- Equipping and unequipping save the character at once, with `equip` and `unequip` audit lines.

## Implants
A second layer worn **with** gear, in eight slots of their own: neural, ocular, skeletal, arms, legs, circulatory,
dermal and OS core. They stay in you through a death.
- There is one so far, the **Refit Grip Brace** (arms, load 2): accuracy +6% always, and the ability **Clamp**
  (`combat.md`). Dr. Lask sells it fitted for 250 scrip, takes it out for free and fits it again for free.
- **Capacity** is 5 + Constitution / 3. Every implant has a load; one that would go over cannot be fitted.
- **Charge** is 0 to 100 and saved. A **charge cell** (right click, Charge) restores 50 and is never wasted on a full
  charge. It is made at the workbench: Fabrication 3, a spent cell and 2 copper wire. Dr. Lask recharges for 40 scrip.
- The **Implants tab** of the Equipment window shows the slots, load and charge; a **charge orb** sits under the
  compass while something is fitted.
- **Content:** `implant = { slot, load, accuracy, ability }` on an item; `charge = n` and `actions = ["Charge"]` on a
  cell. Fitting and removing save at once, with `implant_fit` and `implant_remove` audit lines (`charge` for a cell).

## Bank
- Opened by **Bank** at a banker or the ticket window. Walking or acting elsewhere closes it, as do `Esc`
  and the cross.
- A fixed panel in the middle of the screen: 240 slots, 12 across, on the left; on the right the inventory or the gear,
  by tab. The ordinary Inventory and Equipment windows are shaded (a padlock, the window's name, "Currently
  unavailable") and ignore clicks meanwhile.
- On the Equipment tab a left click on banked gear puts it on, and what was worn there goes to the bank; other things
  still withdraw. Right click offers both on either tab.
- Everything stacks there (content is refused unless `container.bank` says `stacking = "all"`). It has no gaps: when a stack runs out the rest move up. Dragging onto an item swaps; onto
  empty space puts it last.
- The bottom row picks what a left click moves (1, 5, 10, All); right click offers those and a typed amount. Of things
  that do not stack, an amount takes that many starting from the one clicked.
- Worn gear is banked by clicking it. **Deposit all** banks everything carried or everything worn, whichever tab shows.
- With too little room, as many as fit move and you are told. Banked things weigh nothing.
- Every deposit and withdrawal saves at once with a `bank_deposit` or `bank_withdraw` audit line.

## Shops
- A shop is data in `content/data/shops.toml`; an NPC with the **Trade** option names it with `shop`. The first is
  Bel's stall in the junction, a general store.
- It sells at an item's `value` and pays half, rounded down. What would fetch nothing is refused, as are Scrip and
  untradeable things. Prices do not move with stock.
- Everyone shares one shelf of 40 slots. A shop's own lines stay listed at 0 when sold out and come back one every 30
  seconds (`restock_beats`, 50). Whatever else it is sold, including extra of an own line, can be bought back and goes one
  every minute (`clear_beats`, 100). A full shelf takes only more of what it already has.
- The shelf resets when the server restarts.
- The panel has a **Buy** tab (the shelf) and a **Sell** tab (the inventory, flowing across the same
  width as the shelf, 12 slots). A left click only picks. The
  strip below sets how many (`−`, a typed number, `+`, Max), shows the price, the total and your Scrip before and after,
  and its button trades. Amounts stop at what stock, Scrip and room allow.
- Right click trades 1, 5, 10 or All at once, or asks for a number.
- When something cannot be bought, the total's place says why: Sold out, Not enough Scrip or No room in inventory.
- What the shop will not buy is dimmed, cannot be picked and says so on hover. The tooltip otherwise gives the price.
- With too little Scrip, room or stock, as much as possible goes through and you are told why. Goods and Scrip change
  together or not at all.
- Every trade saves at once with `shop_buy` or `shop_sell` audit lines.

## On the ground
- Drop puts the whole stack on your tile. It is yours alone for 1 minute, anyone's for 2 more, then gone.
- A stackable dropped again on the same tile joins your pile while that pile is still only yours.
- **Pick up** walks onto the tile. Walking over an item never collects it.
- Names stand in a column over each tile, newest on top (a left click takes it). Unstackables of a kind share a line
  (`Scrap steel ×3`), stacks show their size (`Scrip (500)`), and past 6 lines the last says how many more. Labels are
  not clickable.
- Spawned items (placed on the map) are public and return 1 minute after being picked up.
- Ground items do not survive a server restart.

## Content
What a knocked-out player carried waits where they fell (the recovery cache: `combat.md`).

An item is a table in `content/data/items/` with a `model` under `client/models/`. Gear also has
`wear = { slot, model }`, whose model (`neon/items/worn_<name>.tscn`) is needed in the slots that show.

After adding one:
1. Build its model: a function in `tools/blender/neon/items.py` (`art-wishlist.md`, `neon-kit.md`), then
   `blender -b --python tools/blender/neon/items.py -- <name>` and import.
2. `godot --path client -s res://tools/render_item_icons.gd` (opens a window), then
   `godot --headless --path client --import`.
3. `cargo run -p content-check -- --write`.

`content-check` fails if a model or icon is missing.

## Dev command
`::item <name> [count]` in chat (`::setlevel` is in `skills.md`), e.g. `::item scrip 500`. Only on a server started with `--dev`, which a debug build of
the game does for its own local server.

## Not yet
Bank tabs and placeholders, using items on other things, noted items, gear requirements, two-handed gear, trading.

## Intended
From the project brief: what the game is meant to be. The rest of this file describes what exists.

### Equipment and implants
- **Gear slots:** head, body, legs, hands, feet, main hand, off hand, back, neck, ring, ammo, pocket.
- **Implant slots** (a second layer worn *with* gear, not instead of it): neural, ocular, skeletal, arms, legs,
  circulatory, dermal, and an OS core.
- Implants have **level requirements** (Cybernetics to install, sometimes Constitution or other skills to use)
  and a **capacity budget** that grows with Constitution, so a player can't stack every implant.
- Implants give passives (stat boosts, regen, resistances) and some grant **active abilities that can be
  placed on the ability bar**.
- Implants need **charge**, recharged at stations or with consumables. This ties into Firmware.
- Installed by clinics or ripperdoc NPCs (cost, risk) or by the player with high Cybernetics.

### Inventory, bank, items
- 28-slot inventory, stackable items, noted (certificate) items for bulk storage.
- Bank with tabs, search, placeholders, and deposit-all buttons. Gear presets come later.
- Ground items: private to the dropper for N ticks, then public, then despawn.
- Every item has: key, name, examine, icon (auto-rendered, `assets.md`), stackable, tradeable, value, weight,
  equipment data (optional) and actions.

## Stack limits
A stack holds at most 2 147 483 647 and every add is checked. A full stack of copper wire would weigh ~43 000 tonnes, so
weight (run cost) already stops hoarding; real limits on automation are gather rates, the audit log and, with the Exchange,
trade limits and sinks. Revisit if an item gets real monetary value.
