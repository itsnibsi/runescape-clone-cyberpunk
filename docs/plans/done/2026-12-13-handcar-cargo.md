# Handcar cargo

Status: **superseded by `2026-12-13-line-drones.md`; the handcar and its cargo bed were removed.** Was: **approved and built 2026-12-13, to be judged in play** (12 slots; the Cargo option on the handcar and in a rider's menu).
Old status: proposed. Risky (items, saves, protocol), so tests first and one review of the diff. The handcar is half again
as fast as running (done). This gives it a second reason to exist: hauling.

## The problem
The inventory is 28 slots and the only store is the bank, in towns. A salvager on the line fills up and walks back. The
handcar is fast but carries nothing extra.

## Proposal: a cargo bed
- A **12-slot cargo bed** belongs to the player and lives on their handcar. Its contents are saved with the player.
- **Reached by** a *Cargo* option on the handcar object (at the platform), and a *Cargo* entry in the rider's menu while
  riding. Opening it works like the bank panel: move a stack between inventory and bed, one slot or all.
- **Only while riding or standing at the handcar.** Not from anywhere else, and not from the bank, so it cannot stand
  in for one.
- **No selling, trading or dropping from it.** Items go bed to inventory and back, nothing else.
- **Limits that keep the bank useful:** 12 slots against the bank's much larger store, no stackable-coin storage
  (Scrip stays in the inventory), and nothing placed on the bed is protected on death (it stays on the bed, not
  yours to lose, but it also does not follow you to a cache).
- **Death and dismount:** nothing happens to the bed. Getting off leaves it where it is, on the siding, until you
  return and board.

## Needs
- **Server:** a `cargo` store in the player profile (same shape as the bank), transactional moves through the existing
  item-move path with audit entries; a migration that adds an empty bed to old saves.
- **Protocol 30:** `CargoOpened`, `Cargo` (contents), `CargoClosed` to the client; `CargoMove` intent from it. Same as the
  bank messages.
- **Client:** reuse the bank panel with 12 slots and a "Cargo bed" title.
- **Content:** `object.handcar` gets the *Cargo* option; no new items.

## Tests first
- Moving an item to the bed and back loses and duplicates nothing, and is audited.
- The bed is refused when not riding and not at the handcar, and when full.
- The bed survives a save and load, and an old save loads with an empty bed.
- Scrip cannot be placed on it; a rider's other actions are still refused.

## Decisions for you
1. **12 slots** (recommended) or more or fewer.
2. **Is a mobile store acceptable at all?** The risk is that it hollows out the bank. If you would rather it did not
   exist, the alternative is a raised carry weight limit while riding, which is smaller and touches nothing saved.
3. Name: "Cargo bed" is a draft.
