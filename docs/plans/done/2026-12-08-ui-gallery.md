# UI gallery

Status: **done**, accepted by the user.

## Goal
One scene, run with F6, that shows the panels in their awkward states without starting a server or playing to them.

## What it shows
| Panel | States |
|---|---|
| Inventory | empty, 28 slots full, huge stacks, smallest window |
| Equipment | nothing worn, every slot filled that content can fill, smallest window |
| Skills | all level 1, mid-level, all 99 with very large XP, smallest window |
| Bank | empty, all 240 slots, huge stacks, Equipment tab |
| Shop | full shelf, sold out, no money, no room, Sell tab with things it won't buy, longest item name |
| Make | each station with nothing, with everything, level too low |
| Dialogue | long line, five long choices |
| Messages | full log, 300-character message, 16-character names, one unbroken word |

Minimap, login, Esc screen, hover tip and XP drops are left out for now.

## How it works
- `client/gallery.tscn` with its script and the list of states in `client/scripts/gallery/`.
- It builds the real panel scripts and feeds them the same data the server messages would. No copies of panels.
- Items, shop and recipes come from `content/` through `ContentLibrary`, so `client-ext` must be built.
- Window panels sit in the real window frame, at default and smallest size.
- A stand-in connection prints what a click would send. Right-click menus work; nothing changes state.
- **One at a time:** a list on the left, the panel on a stage of 1280 x 720 or 1024 x 640 (a switch), placed as in
  the game.
- **All at once:** every state at actual size with its name above, in one scrolling sheet.
- A full bank repeats items, as there are only about 26. Long names are the longest real ones; no invented content.

## Check
- `-- --quit-after-gallery-smoke`, alongside the other smoke tests: builds every state at both sizes and prints
  `GALLERY_OK`, or names the state that failed. Added to the `godot-smoke` CI job.
- It fails on a state that does not build, or a one-at-a-time panel that leaves the stage. It does not judge looks.
- Script errors do not stop Godot, so CI also fails if the log holds one.

## Steps
1. The scene, the list and the inventory, equipment and skills states.
2. Bank, shop, make, dialogue and messages.
3. All at once, the smoke test, CI, `docs/tech/commands.md` and `docs/design/interface.md`.

Done when you have opened it with F6 and are satisfied. Layout faults it turns up are listed for you, not fixed
as part of this.
