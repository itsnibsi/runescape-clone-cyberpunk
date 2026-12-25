# Combat

Code: the rules of a fight are scripts (`content/scripts/server/shared/combat.luau` and `server/combat/*.luau`;
`scripting.md`). The engine keeps who fights whom, reach, chasing, timers, death and the
cache (`server/src/world/{combat,cache}.rs`). `shared::combat` holds constants and the client's display copies
of `max_hit` and `combat_level`. Numbers: ADR 0015; why there are no abilities: ADR 0041.

## Fights
Any two creatures can fight; all creatures are melee.

- **Skills:** Attack, Strength, Defence, Constitution and Ranged. Constitution starts at level 10; health is 10 per level,
  so a new character has 100. Health is saved.
- **Starting:** right click an NPC with `Attack`, or left click when it is first. The player walks up and swings the tick
  they arrive. Melee reach is orthogonal, like every action.
- **Style:** says what a fight trains and adds levels while it is chosen (`STYLES` in `combat.luau`; Constitution gains either way). By hand: Accurate (Attack, +3),
  Aggressive (Strength, +3), Defensive (Defence, +3), Controlled (a third each, +1 each). With a gun: Accurate (Ranged, +3), Rapid (Ranged, shoots a beat sooner),
  Long range (Ranged and Defence by halves, +3 Defence, 2 tiles further). As in Old School RuneScape.
- **Legs and the triangle:** a weapon stands on a leg (`leg` in its `gear`: striker, lancer or runner; left out, a
  shot is a lancer's and anything else a striker's), and a creature may have one in `fight.leg` (the Superintendent
  is a striker). Striker beats lancer beats runner beats striker: an attacker's chance gains or loses 10%
  (`Combat.triangle`) only where both fighters have a leg; unlegged creatures are neutral both ways. The signal
  jack is a runner at melee reach, training with the melee styles until a Netrunning skill exists (ADR 0042).
- **Swings:** every `speed` beats: unarmed 4, otherwise the weapon's. Changing target keeps the timer. Acting on
  anything else ends the fight.
- **Walking off** ends the fight; click the enemy to go back.
- **Auto retaliate** (`var.auto_retaliate`, on at first): struck while doing nothing, or at work, you strike back. On your way somewhere you walk on.
- **Hit chance and damage** (`combat.luau`): the attacker's level and accuracy against the defender's level and armour,
  about even odds when matched; a hit rolls from 0 to a maximum set by Strength and weapon damage (9 at level 1
  bare-handed). Accuracy, damage and armour are summed over what is worn.
- **XP:** 4 per 10 damage to the style, and a third more to Constitution. Only damage actually taken off counts.
- **Eating:** food (`heal`) has the one option `Eat`. It heals at once, costs the item (audit `eat`) and delays the next
  swing 3 beats. It is eaten even at full health: a waste is the player's own.
- **NPCs:** retaliate when hit, and heal while idle. They walk after you, so running gets away. A player is followed to three times the `leash` from home;
  past that, or past one `leash` for another creature, it gives up. All of them only swing, but the Superintendent.
- **Death of an NPC:** its drops (the `always` table, then one pick from `main` by weight, `nothing` being a weight) fall
  where it stood, one player's alone for 100 beats (audit `npc_drop`; whose: "Credit and loot"). It comes back at home after `respawn` beats.
- **Death of a player:** wake at full health at the nearest NPC marked `clinic = true` (same level first; the spawn if
  there is none). Worn gear stays on; everything carried goes into a recovery cache.
- **Client:** a health bar over anyone hurt and hit splats drawn by kind (`HitKind`, `hit_badge.gd`): a badge shape and
  colour of its own for a hit and a miss.

- **Combat window:** the weapon, its styles, Auto retaliate, combat level and max hit (`interface.md`).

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
- **Heavy blows:** a creature with its own `attack` script may wind up (`mark`, `on_mark`): it stands still, the tiles round you are marked, and the blow lands there.
  Off them is a miss; on them it always lands, for at least half its most (`Combat.heavy`). Only the Superintendent has one. Getting away for good calls it off.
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
- **It mends itself** 3 health a beat (`mends`), more than one person of level 15 takes off. That, not a lock, is why it takes a group.
- Every third attack is a slam, shown on the floor for 3 beats, that strikes **everybody** still under it: walk out, then click it to go back. Then it turns on
  somebody at random.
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

## Content
`fight = { health, attack, strength, defence, accuracy, damage, armour, speed, leash, respawn, sight, guard, each, mends, leg, drops = {
always, main = [{ item, count, weight }], nothing } }` on an NPC; `gear = { accuracy, damage, armour, speed, leg }` on a worn
item (`speed` only on a main-hand weapon, and required there); `heal` and `actions = ["Eat"]` on food. A creature with its
own way of fighting binds `attack:<npc key>` in a script.

## Health and safe zones
- A player quiet for 6 beats heals 1% of maximum health (at least 1) every 10 beats; in a safe zone 10% every beat.
- Safe zones are tile rectangles in `content/zones.toml`. No fight starts in one, and any fight ends when either side is
  inside.

## Developer commands
`::die`, `::god`, `::kill`, `::setlevel <skill> <level>`; more in `tech/godot-tools.md`.

## Known gaps
- Someone who comes into view of a hurt creature sees it unhurt until its health next changes.
- Messages for kills and knock-outs, the dog model and the attack animations are placeholders.

## Intended (later parts)
- Recovering ammunition, creatures that shoot.
- **Special attacks:** a weapon's own strong blow, from a bar that refills.
- **Netrunning proper:** a skill, quickhacks and ammo, with more legged creatures for the triangle to bite on.
- More boss mechanics.
- **Firmware** protection programs (Prayer analogue).
- **Death:** no full-loot PvP in M1.
- **NPC AI:** retreat, attack styles, and special-attack scripts. Drop tables gain tertiary and shared rare tables.
