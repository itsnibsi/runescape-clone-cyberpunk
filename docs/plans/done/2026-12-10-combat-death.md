# Combat part 2: death and the recovery cache

Status: **approved 2026-12-10 (clock paused when logged out, a second death merges); done: played and accepted.** Part 2 of `2026-12-08-combat.md`. Design: `docs/design/combat.md`.
Risky (saves, items, protocol): tests first, one review of the diff at the end.

## Playable result
Lose a fight: you wake at the clinic with your worn gear, and an empty bag. A cache stands where you fell, marked on
the minimap. Walk back, right-click **Recover**, and take your things. Take too long and they are gone.

## Rules
- Worn gear stays on you. Everything carried goes into the cache, Scrip included. Carrying nothing leaves no cache.
- Health is full at the clinic, as now.
- The cache lasts 10 minutes **of time logged in**. It survives logout and server restarts.
- Only its owner sees it. It cannot be attacked, moved or traded.
- **Recover** moves as much as fits. The rest stays and the clock keeps running. An empty cache disappears.
- Dying again while one is out: **one cache only.** What was in it joins the new one at the new spot, with a fresh
  10 minutes.
- Chat says what happened on death, at 1 minute left, and when the contents are lost.

## Pieces
1. `server`: the cache is part of the character (spot, items, ticks left). Death moves the bag into it in one step.
   The clock runs in tick stage 6. New module `world/cache.rs`.
2. Persistence: snapshot schema 10 with the cache, a migration step and a fixture test of an old save. Saved at once on
   death, on every recovery and on expiry, in the same snapshot as the bag.
3. Audit: `cache_store`, `cache_take`, `cache_lost`.
4. Protocol 25: tell the owner where the cache is, what it holds and how long is left; a recover intent that walks
   there first, like Pick up.
5. Client: placeholder model, left click and menu **Recover**, Examine, hover text with the contents and time left,
   minimap marker. No new window.
6. Dev: `::die`, so this can be tried without losing a fight.
7. Docs: `combat.md`, `items.md`, `persistence.md`, `protocol.md`, `tick-order.md`, roadmap.

## Tests first
Bag into cache and worn gear kept; empty bag leaves none; partial recovery with a full bag; expiry; no clock while
logged out; second death merges; save and reload gives the same cache; old save loads with none; nobody else sees it;
nothing is ever duplicated or lost without an audit line.

## Out of scope
Fees, insurance, other players looting, a cache window, final model and sound.

## For you to decide
1. **Clock while logged out:** paused (recommended), or real time.
2. **Dying twice:** merge into the new cache (recommended), or the old one is lost for good (harsher, more tension).
