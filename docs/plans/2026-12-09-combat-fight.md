# Combat part 1: a fight

Status: **approved 2026-12-09; built, waiting for you to play it** (then move to `done/`). Part 1 of `2026-12-08-combat.md`. Design: `docs/design/combat.md`.
Risky (saves, items, protocol): tests first, one review of the diff at the end.

## Playable result
Walk up to a feral dog near the forest edge, right-click **Attack**, trade blows until one of you drops. Eat a cooked
fish mid-fight. Kill it: it drops loot and comes back later. Lose: wake at the clinic at full health, nothing lost.
The dog hits back if you hit it first. No aggro yet (part 4). Looks are placeholders.

## Rules (numbers live in data, not code)
- **Skills** appended to `shared::skills`: Attack, Strength, Defence, Constitution (Ranged waits for part 4). Constitution
  starts at level 10; max health is 10 x level. Existing saves migrate forward with the new skills at their start levels.
- **Creature** is one shared piece of state (health, current target, next-attack tick) held by players and NPCs alike, so
  any two creatures can fight. Melee only, adjacent tiles, reusing the walk-then-act rule.
- **Auto-attack** fires on the weapon's speed, stated in beats (unarmed 4, pry bar 4). Starting a fight swings on the next
  tick; changing target does not reset the timer.
- **Hit roll:** attacker's Attack level plus weapon accuracy against defender's Defence level plus armour rating gives a
  hit chance. Damage is 0 to a max from Strength plus weapon damage. One seeded RNG, drawn in entity-id order.
- **XP:** 4 per damage dealt to Attack/Strength (by chosen style, one style for now: Attack), plus Constitution at 1.33.
  Style choice comes with abilities. Only damage you deal earns XP.
- **Eating:** food items get a heal value in data; eating heals at once and pushes your next swing back 2 beats.
- **NPC:** retaliates when hit, chases within a leash, gives up past it and heals while idle. On death it rolls its drop
  table (always plus weighted main) to the ground, owned by the killer for a short time, and respawns at home after a
  set number of beats.
- **Player death:** moved to the clinic, health full, fight cleared. The recovery cache is part 2.

## Pieces
1. `shared`: skills, creature stats and combat maths (pure, unit-tested), content fields for NPC stats, weapon and armour
   stats, food heal, drop tables; `content-check` validates them; new ids in `ids.lock`.
2. `server::world::combat`: tick stage 4 as in `tick-order.md`; NPC retaliation and leash join stage 5; respawn joins
   stage 6. Item drops and eating go through the audited item calls.
3. Protocol: an `Attack` option on NPCs (existing option intent), plus outbound health, hit and fight-state messages.
   One version bump, documented in `docs/tech/protocol.md`.
4. Persistence: health and the new skills in the snapshot, version bumped, migration test from the old snapshot.
5. Client (placeholder): health bar over the fighter, hit numbers, an HP readout in the skills window, Attack in the menu
   and hover tip. No models or animations yet.
6. Content: feral dog (draft name, your call), a drop table with scrap and a bone-like trophy, food heal on the cooked
   fish, placed in the forest edge for testing. Pry bar gets weapon stats.
7. Docs: `combat.md` rewritten to what exists, `tick-order.md`, `system-map.md`, `skills.md`, roadmap.

## Tests first
Hit chance and max hit at known levels; same seed gives the same fight (digest); retaliation; leash and heal; eating
delays the swing; kill gives XP once and drops once; respawn timing; player death resets to the clinic; old snapshot
loads; protocol round trip; content-check rejects a bad drop table.

## Out of scope
Abilities, adrenaline, Ranged, aggro, zones, guards, the recovery cache, scripted specials, moving gathering into Luau.

## For you to decide
- Dog name and the trophy drop's name are placeholders for your call.
- Constitution 10 and health 10 x level: say if you want a different feel (RS3 shows life points as 10 x level).
