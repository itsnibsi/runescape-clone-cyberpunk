# Combat

Code: the rules of a fight are scripts (`content/scripts/server/shared/combat.luau` and `server/combat/*.luau`;
`scripting.md`). The engine keeps who fights whom, reach, chasing, timers, abilities' waits and adrenaline, death and the
cache (`server/src/world/{combat,abilities,cache}.rs`). `shared::combat` holds constants and the client's display copies
of `max_hit` and `combat_level`. Numbers: ADR 0015.

## Fights
Any two creatures can fight; all creatures are melee.

- **Skills:** Attack, Strength, Defence, Constitution and Ranged. Constitution starts at level 10; health is 10 per level,
  so a new character has 100. Health is saved.
- **Starting:** right click an NPC with `Attack`, or left click when it is first. The player walks up and swings the tick
  they arrive. Melee reach is orthogonal, like every action.
- **Style:** chosen in the Character window. Attack, Strength or Defence gets the XP, or Controlled shares it between the
  three; Constitution gains either way.
- **Swings:** every `speed` beats: unarmed 4, otherwise the weapon's. Changing target keeps the timer. Acting on
  anything else ends the fight.
- **Stepping away** (a walk ordered in a fight; `Steering::holds_until`): the fight goes on. Out of a blow being wound up it is a sidestep: they go back in by themselves once it
  has landed. At any other time they stay where they went and strike whoever comes in reach. It ends when the creature gives up or is out of sight.
- **Hit chance and damage** (`combat.luau`): the attacker's level and accuracy against the defender's level and armour,
  about even odds when matched; a hit rolls from 0 to a maximum set by Strength and weapon damage (9 at level 1
  bare-handed). Accuracy, damage and armour are summed over what is worn.
- **XP:** 4 per 10 damage to the style, and a third more to Constitution. Only damage actually taken off counts.
- **Eating:** food (`heal`) has the one option `Eat`. It heals at once, costs the item (audit `eat`) and delays the next
  swing 2 beats. It is eaten even at full health: a waste is the player's own.
- **NPCs:** retaliate when hit, and heal while idle. They chase as fast as you run (5 tiles a second) and sprint (6.7) with two
  tiles to go or more, so running alone does not shake one off: a dodge, a door, safe ground or distance does. A player is followed to three times
  the `leash` from home; past that, or past one `leash` for another creature, it gives up. A player who is
  working or walking away is not pulled into a fight by being hit.
- **Death of an NPC:** its drops (the `always` table, then one pick from `main` by weight, `nothing` being a weight) fall
  where it stood, one player's alone for 100 beats (audit `npc_drop`; whose: "Credit and loot"). It comes back at home after `respawn` beats.
- **Death of a player:** wake at full health at the nearest NPC marked `clinic = true` (same level first; the spawn if
  there is none). Worn gear and implants stay on; everything carried goes into a recovery cache.
- **Client:** a health bar over anyone hurt and hit splats drawn by kind (`HitKind`, `hit_badge.gd`): a badge shape and
  colour of its own for hit, miss, guarded, sure and over time.

## Ranged
- **Nail gun** (main hand, speed 4, range 7) and **Nails** (ammo slot). Both are made at the workbench and sold by Bel.
- With the gun, the Ranged level decides both how often and how hard, and damage pays Ranged and Constitution. Combat
  level counts the better of Attack + Strength or twice Ranged.
- **Line of fire** (`shared::reach::line_of_fire`): within range with every tile the line touches clear. Objects with
  `blocks_projectiles` stop it; water, low things and fences do not. Out of range or blocked, you walk until you can.
- **Ammunition:** each shot takes one nail for good (audit `shot`). With none, there is no fight and chat says so.

## Aggression and guards
- A creature with `sight` goes for the nearest player it can see (a clear line, as for a shot), unless their combat level
  is more than twice its own. Only players within its `leash` of home, and never on or from safe ground.
- **Tells and answers** (`combat.rs`: `mark`, `on_mark`, `parry`, `dodge`, `open`; numbers in `shared::combat`): a blow that is wound up can be answered.
  An aimed one (one tile) can be stepped off, dodged, parried or broken by a stun; a wide one (`reach` tiles each way) cannot be parried.
  - **Parry** (`C`): turns every blow for 5 ticks, then waits 30. One that turns an aimed blow is given back at once. A plain swing is turned without
    an opening.
  - **Opening:** 4 beats in which the creature does not act or move, and every blow on it lands and does half as much again (`Combat.blow`). Won by parrying an
    aimed blow, by a dodge from under the mark in its last 8 ticks, or by stunning it mid-tell. Each gives 15 adrenaline. Walking off wins nothing.
- **Heavy blows:** a creature with its own `attack` script may wind up (`mark`, `on_mark`): it stands still, the tile you were on
  is marked, and the blow lands there. Off the tile is a miss; on it, it always lands, for at least half its most (`Combat.heavy`).
  Stunning it, or getting away for good, calls it off. `combat/creatures.luau` has a table of who does what: dogs lunge and rats bite
  (aimed), scavengers swing overhead then wide, the floor sweeper hits its tile twice as hard, the yard shunter slams and rams, and worse below half health.
- **Noise** (the script verb `noise(tiles)`) sets every such creature within that many tiles on whoever made it, if it has
  nothing to fight and can walk to them within its leash. It carries through walls and to people it would leave alone for their
  level; safe ground stops it. *Rip* on a wire shutter makes it.
- The **Yard Guard** (`guard = true`) watches for creatures that have a sight. Players cannot attack it, and it never goes
  for them.
- **Kills with help:** XP is only for your own damage. A creature that took more damage from guards than from players drops
  nothing. Healing to full forgets the count.

## Credit and loot
- A creature remembers what each player took off it since it was last whole. When it falls it belongs to the **group that did the most**: a
  party, or somebody alone. Not to whoever struck last (changed 2026-12-25).
- Of that group the kill counts for those who did a fiftieth of its health and are within 32 tiles (`kill_credit` in
  `scripts/server/shared/combat.luau`): each gets the `fell` event (contracts, quests) and the tally.
- **Loot** is rolled once and goes to them in turn. With `each = true` in its `fight` everyone the kill counts for gets a roll of their own.
- Tests: `credit_tests.rs`.

## The Superintendent
One boss for five, in the lift shaft (`maps.md`, "Instances"). Everything about it is data and Luau: `npc.superintendent`, `combat/superintendent.luau`.
- **It mends itself** 10 health a beat (`mends`), more than one person of level 15 takes off. That, not a lock, is why it takes a group.
- Every third attack is shown: a wide slam that strikes **everybody** under it (`all` in a tell), or an aimed ram. Then it turns on
  somebody at random. Whoever it is on can parry the ram, and it reels for the whole group.
- At 60% it slams a tile wider, and every twelfth attack calls two floor sweepers.
- Everyone credited gets a roll of their own: scrip always, then parts, or 1 in 16 the inspection gloves.
- Proof, by bots through the real door: `superintendent_tests.rs`.

## The recovery cache
- It stands on the tile where you fell; only you are told of it. Left click or **Recover** walks over and takes what fits;
  the rest stays and the clock keeps running.
- It lasts 15 minutes **in the world**: the clock stops while you are logged out and survives restarts. You are warned at
  one minute.
- One at a time. Dying again while carrying something sends the first to the cutters and starts a new cache; dying with an
  empty bag leaves the old one.
- **The cutters:** what nobody fetched is held for sale back to its owner for a week of their play (`LOST_TICKS`), except
  Scrip, which they keep. It is bought back from a shop with `buy_back = 3` in `shops.toml`: three times value, never
  free, and it buys nothing. Audit: `buy_back`. Names are placeholders.
- **The bill:** the clinic takes 5 Scrip per combat level from the bank on every knock-out, or whatever is there if less
  (audit `clinic_bill`). The bill, what is dropped, for how long and what is said are `scripts/server/combat/death.luau`.
- Cache audit reasons: `cache_store`, `cache_take`, `cache_lost`. Quest items go in too.

## Abilities
- **Bar and book:** twelve slots on keys 1 to 0, - and =, and a window listing every ability. The arrangement is saved
  with the interface layout.
- **A press is the swing:** it replaces the next ordinary attack and restarts the swing timer. Every swing starts the
  **global cooldown** of 2 beats.
- **What answering is worth** (`answer_balance_tests.rs`: even level, pry bar, automatic Haymaker, a press within half a second of the blow, 200 ms of delay
  allowed for the parry). Time to win and health lost, standing against parrying: feral dog 11 s and 19, 7 s and 5; scavenger 14 s and 42, 12 s and 13;
  yard shunter 23 s and 78, 16 s and 13. Dodging does about as well.
- **Next:** a press during the global cooldown, or while walking up, is kept (the latest only) and used when it can be.
- **Armed:** in a fight, pressing one that lacks adrenaline, or whose own wait is longer than the global one, arms it. It
  goes first once it can. One at a time; press again to take it back.
- **Automatic:** right-click an attack on the bar > Use automatically. When nothing pressed is ready, the first automatic
  one in bar order that is ready takes the place of the plain swing. A press goes first, and while something is armed the
  automatic ones spend no adrenaline.
- **Refused, with the reason over the slot:** level too low, nothing to fight, or (out of a fight) not enough adrenaline or
  not ready. Abilities that hit nothing need no target. Gun abilities need the gun; melee blows are refused with it.
- **Adrenaline** 0 to 100: an ordinary swing builds 2, a basic ability 10 (5 when it was used automatically), a threshold needs and spends 50, an ultimate
  100. After 6 quiet beats it drains 5 a beat. Gone on a knock-out; not saved.
- **Effects:** extra swings, bleeds (a part every 2 beats; they pay XP), stuns, a guard and a heal. Bleeds and stuns follow
  only if a swing landed. NPCs have no abilities yet.
- **Shove** (Defence 1) hurts little and stuns a beat: the answer to a tell. **Sweep** (Strength 5, `around = true`) strikes everything beside you that can be
  fought, never a guard.
- **From an implant:** **Clamp** (the Grip Brace) costs charge, no adrenaline; the next hit within 5 beats cannot miss and
  takes at least 1 off. It does not hold back the ordinary swing.
- **Content:** `content/data/abilities.toml`; the numbers are first drafts to tune in play.
- Dev: `::adrenaline 100`, `::die`, `::setlevel <skill> <level>`.

## Content
`fight = { health, attack, strength, defence, accuracy, damage, armour, speed, leash, respawn, sight, guard, each, mends, drops = {
always, main = [{ item, count, weight }], nothing } }` on an NPC; `gear = { accuracy, damage, armour, speed }` on a worn
item (`speed` only on a main-hand weapon, and required there); `heal` and `actions = ["Eat"]` on food. A creature with its
own way of fighting binds `attack:<npc key>` in a script.

## Health and safe zones
- A player quiet for 6 beats heals 1% of maximum health (at least 1) each beat; in a safe zone 10%.
- Safe zones are tile rectangles in `content/zones.toml`. No fight starts in one, and any fight ends when either side is
  inside.

## Known gaps
- Someone who comes into view of a hurt creature sees it unhurt until its health next changes.
- Messages for kills and knock-outs, the dog model and the attack animations are placeholders.

## Intended (later parts)
- A ranged style choice, recovering ammunition, creatures that shoot.
- **Ability bars:** several, with rebindable keys. Weapon-specific and area abilities.
- **Combat triangle:** Melee > Ranged > Netrunning > Melee (affects accuracy and damage taken).
- Crits; binds, DoTs; boss mechanics.
- **Firmware** protection programs (Prayer analogue) drain implant charge.
- **Death:** no full-loot PvP in M1.
- **NPC AI:** retreat, attack styles, and special-attack scripts. Drop tables gain tertiary and shared rare tables.
