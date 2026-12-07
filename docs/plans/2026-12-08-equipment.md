# Equipment (M1 step 10, part 2 of 4)

Status: **approved 2026-12-08, built**; awaiting the verdict in play.

## Intent
Let the player put things on, see them on the character and have others see them. Combat, implants and the shop build on
this.

## Agreed with the user
- All 12 gear slots, in an Equipment window.
- Every item has its own options, and the first is what a left click does. For gear that is **Wear** or **Equip**; Use is
  only the most common default.
- In the Equipment window a left click is **Unequip**.
- Wearing into a filled slot swaps the two.
- The model's built-in backpack is hidden until a pack is worn.
- Hair under a hat or helmet is hidden.
- The examine lines below.
- An Implants tab, empty until step 14.
- Worn and wielded things show on the character, to other players too. Rigid pieces first (tool, helmet, backpack); body
  and leg clothing later.
- Test gear: the pipe wrench plus a few new items.
- Worn weight counts for run energy. Combat bonuses and level requirements wait for the systems that use them.
- Saved, and written to the item audit log.

## Approaches
- **A second slot container for worn items, with rigid models hung on bones (chosen).** Reuses `shared::inventory`; the
  shared skeleton has `Head`, `Wrist.L` and `Wrist.R` to hang things on.
- A "worn" flag on inventory slots. Less new code, but worn things would take inventory room.
- Swappable skinned body parts for every slot. Needed for clothing eventually, but it means fitting art to the skeleton
  before anything can be worn at all.

## Builder's calls (correct any of these)

**Wearing**
- Slots: head, body, legs, hands, feet, main hand, off hand, back, neck, ring, ammo, pocket.
- **Equip** for main and off hand, **Wear** for the rest.
- A carried item's menu is its own options, then Use, Drop, Examine. With none of its own, left click is Use.
- When swapping, the old item takes the inventory slot the new one left.
- Unequip puts the item in the first free inventory slot. With none free: "Your inventory is full."
- Worn items have Unequip and Examine. To drop one, unequip it first.

**Hair**
- A hat trims the hair above its brim, so what shows below it stays. A full helmet can hide all of it. Each head item
  says which; the hard hat trims.
- The player model has a closed scalp under its hair, so neither leaves a hole.
- Nothing is two-handed and nothing that stacks is wearable yet; both come with ranged weapons.

**Window**
- Slots laid out roughly like a body, with Gear and Implants tabs. An empty slot shows its name.
- It starts as a tab beside the inventory, in saved layouts too.

**Test gear** (one lies in the yard for each new item, and `::item` gives them)

| Item | Slot | Shows on you | Examine |
|---|---|---|---|
| Pipe wrench | main hand | yes | (as now) |
| Bin lid | off hand | yes | "Not a shield. It has been told this." |
| Hard hat | head | yes | "Cracked once. Somebody's skull sends its thanks." |
| Canvas pack | back | yes | "More patch than pack." |
| Work gloves | hands | no | "Still shaped like the last owner." |

## Not in this part
Bonuses, requirements, comparison tooltips, clothing on the body, attack animations, gear presets, implants.

## Approach
- **Content:** an item gains an optional `wear` table: `slot`, and a `model` under `client/models/worn/` that carries its
  own position on the bone and, for hats, what happens to hair. An item's `actions` become its own options, first
  one default (today they all list only `Drop`, which turns standard). `content-check` rejects a missing model, a
  stackable wearable, a wearable without Wear or Equip, and an option nothing handles yet.
- **Server owns it.** New intents: equip this inventory slot, unequip this worn slot. Both save the character at once
  with an audit line (`equip`, `unequip`).
- **Others see it.** An appearance message lists the visible items (head, hands, back) when a player comes into view and
  when they change. Other slots are never sent to other players.
- **Saving:** worn items join the character snapshot (schema 5); older saves load wearing nothing. An item the content no
  longer defines stays in the save.

## Files
- `shared`: gear slots; `content` (`wear`); `protocol` (version 12).
- `server`: `world/items.rs` (wear, remove, weight), appearance in the outbound stage, `persist` (schema 5).
- `client-ext`: intents, events, wear data in `ContentLibrary`.
- `client`: equipment panel, menu entries, attachments in `character.gd`, worn models and the model tool.
- `content`: four items, yard spawns (map export).
- Docs: `design/items.md`, `characters.md`, `economy.md`, persistence, protocol, CLAUDE.md.

## Tests (written first)
- Server: equip, swap, unequip; unequip with a full inventory; wearing something unwearable or an empty slot does nothing;
  worn weight costs energy; others get the appearance on sight and on change, without hidden slots.
- Persistence: a schema 4 save loads; worn items survive a restart; equip and unequip are saved at once.
- Godot smoke: left click equips, the model appears in the hand, left click in Equipment unequips; the hat trims the hair
  and taking it off brings it back.
- Screenshots standing, walking and running, to check nothing floats or clips badly.

## Risks
- The trimmed hair edge may show under the brim, and the wrench may sit oddly in a swinging hand. Only the screenshots and your eye
  in play will tell.

## Done when
You pick up the hard hat and wrench, put them on, see them while you run, take one off, log out and back in, and the
other is still on you.

---

# Implementation tasks (inline on `main`, tests first, a commit each)
1. `shared`: `equipment` (`GearSlot`, 12 slots, which show); `ItemDef.wear {slot, model}` and its checks;
   `Container::put`; protocol 12 (`Equip`, `Unequip`, `Equipment`, `Appearance`).
2. `server`: equip, swap, unequip, worn weight, appearance to onlookers, save schema 5 with audit.
3. `client-ext`: intents, events, wear data in `ContentLibrary`.
4. Content and art: four items, worn models (each says its bone, body part or hair rule), icons, yard spawns, export.
5. `client`: gear on the character, Equipment window, item default options.
6. Docs and screenshots.

## Review focus
1. Equipping with a stale view (slot emptied or changed) never duplicates or destroys.
2. A swap with a full inventory works, since the old item takes the slot freed.
3. Someone walking into view, or out and back, sees the current gear, including none.
4. A worn item the content no longer has, or that changed slot, loads, is kept and can be unequipped.
5. Putting the hat on and off repeatedly always brings the same hair back.
