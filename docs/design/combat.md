# Combat

Plans: `docs/plans/done/2026-12-08-combat.md` (outline), `done/2026-12-09-combat-fight.md` (part 1) and
`done/2026-12-10-combat-death.md` (part 2) and
`done/2026-12-10-abilities.md` (part 3), then `done/2026-12-11-combat-ranged.md` (part 4). Code: `shared::combat`
(the maths), `server/src/world/combat.rs`, `server/src/world/abilities.rs`, `server/src/world/cache.rs` (death), `docs/tech/decisions/0015-combat-numbers.md`.

## What exists (a fight, death, abilities, Ranged, aggression and guards)
Any two creatures can fight; creatures are all melee. Looks are placeholders.

- **Skills:** Attack, Strength, Defence, Constitution and Ranged. Constitution starts at level 10; health is
  10 per level, so a new character has 100. Health is saved (schema 9); a save without it loads at full health.
- **Starting a fight:** right click an NPC with an `Attack` option (a `fight` table in its definition), or left click when it
  is first. The player walks up, then swings the tick they arrive. Reach is orthogonal, like every action.
- **Style:** chosen in the Character window. Attack, Strength or Defence gets the XP, or Controlled shares it between
  the three (the odd points move round). Constitution gains either way. Combat level is
  `(defence + constitution) / 4 + (attack + strength) x 0.325`, rounded down.
- **Swings:** every `speed` beats: unarmed 4, a weapon's own (pry bar 4, shiv 3). Changing target keeps the timer. Walking
  away or acting on anything else ends the fight.
- **Hit chance:** (Attack level + 8) x (accuracy + 64) against (Defence level + 8) x (armour + 64), giving about 49% when
  even. Accuracy, damage and armour are summed over what is worn (`gear` on an item). A hit rolls 0 to the maximum
  hit, `(Strength + 8) x (damage + 64) / 64`: 9 at level 1 with bare hands.
- **XP:** 4 per 10 damage to the chosen style (Attack, Strength or Defence; Attack until chosen), and a third more to
  Constitution. Only damage actually taken off counts. The choice is made in the Skills window and kept with the
  character.
- **Eating:** an item with `heal` has the one option `Eat` (the ration bar and cooked fish); its tooltip in the bag gives
  the full amount and what there is room for now. It heals at once, costs the item (audited as `eat`) and
  delays the next swing 2 beats. It is eaten even at full health, silently: a waste is the player's own.
- **NPCs:** retaliate when hit, chase at a run within `leash` tiles of home, give up past it and walk home, and heal 10%
  a beat while idle. A player who is working or walking away is not pulled into a fight by being hit.
- **Death of an NPC:** its drops (the `always` table, then one pick from `main` by weight, `nothing` being a weight)
  fall where it stood, the killer's alone for 100 beats (audit `npc_drop`). It comes back at home after `respawn` beats.
- **Death of a player:** wake at the nearest clinic (the tile of a placed NPC marked `clinic = true`, on the same level if there is one, ties to the lower coordinates; the spawn if there is none) at full health, fight over. Worn gear stays on;
  everything carried goes into a recovery cache (below).
- **Client:** a health bar over anyone hurt (one shader, `health_bar.gdshader`, so the fill cannot drift from its frame),
  hit splats that rise from the target's waist, drawn by kind (`HitKind`, `hit_badge.gd`): a white number on a badge, `-` for a miss, and a badge shape and colour of its own for each kind (octagon hit, circle miss, shield guarded, diamond sure, hexagon over time); blows landing together fan out. The name over a hurt creature lifts clear of its bar. Health in the Skills window. A model that animates itself
  (`set_motion`) and carries `metadata/height` can stand in for a rigged person.
- **Dev:** `::setlevel constitution <n>` also fills health.

## Ranged
- **Nail gun** (main hand, speed 4, accuracy 4, damage 4, range 7) and **Nails** (ammo slot). Both are made at the
  workbench (the gun at Fabrication 3; 15 nails from one scrap steel), and Bel sells both.
- With the gun, the Ranged level decides both how often and how hard, and damage pays Ranged and Constitution; the
  style choice waits for a blade again. Combat level counts the better of Attack + Strength or twice Ranged.
- **Line of fire** (`shared::reach::line_of_fire`): within range with every tile the line touches clear. Objects with
  `blocks_projectiles` stop it; water, low things and fences do not. Out of range or blocked, you walk until you can,
  and off safe ground first.
- **Ammunition:** each shot takes one nail for good (audit `shot`, saved at once). With none, there is no fight and chat
  says so; being bitten then does not turn you back into it.
- **Abilities:** **Double tap** (two lighter shots) and **Pin** (the target cannot swing for 5 beats) need the gun; the
  melee blows are refused with it. Brace, Second wind and Clamp work with either.
- Client: a placeholder gun in the hand and a nail drawn from shooter to target.

## Aggression and guards
- A creature with `sight` goes for the nearest player it can see within that many tiles (a clear line, as for a shot),
  unless their combat level is more than twice its own. Only players within its `leash` of home, never on safe ground,
  and never from safe ground. The feral dog, scavenger and Shunter have a sight of 4; slag rats wait to be hit.
- The **Yard Guard** (`guard = true`, two posts on the line between Brakeman's Cross and the dogs) watches 5 tiles for
  creatures that have a sight. Players cannot attack it, and it never goes for them.
- **Kills with help:** XP is only for your own damage. A creature that took more damage from guards than from players
  drops nothing; otherwise the drops are the player's, even if the guard struck last. Healing to full forgets the count.

## The recovery cache
- It stands on the tile where you fell. Only you are told of it. Left click or **Recover** walks over and takes what
  fits; the rest stays and the clock keeps running.
- It lasts 15 minutes **in the world**: the clock stops while you are logged out and survives server restarts. You are
  warned at one minute; at zero the contents go to the cutters (below).
- One at a time. Dying again carrying something loses the first one to the cutters and starts a new cache at the new
  spot. Dying with an empty bag leaves the old one where and as it is.
- **The cutters:** what nobody fetched is held for sale back to its owner for a week of their play (168 hours logged
  in, `LOST_TICKS`), except Scrip, which they keep. More of a thing already held joins it and restarts its week. Saved
  with the character (schema 16).
- **Buying it back:** the Finder in the market square keeps a shop with `buy_back = 3` in `shops.toml`: its shelf is
  what is held for whoever is looking, at three times value (never free), paid from the bag, and it buys nothing.
  Audit: `buy_back`. The name and line are placeholders.
- **The bill:** the clinic takes 5 Scrip per combat level from the bank on every knock-out, or whatever is there if
  that is less. Audit: `clinic_bill`.
- It is part of the character's save (schema 10), so bag and cache change together. Audit: `cache_store`,
  `cache_take`, `cache_lost`.
- Client: a placeholder locker with a beacon (`recovery_cache.gd`), the time left at the top of the screen, a square on the minimap (held on the rim when far,
  whatever level it is on), and a tooltip with the time left and what is inside.
- Dev: `::die` knocks you out where you stand.
- Quest items go in too. The crossing's deed can be had again (the Shunter always drops it).

## Abilities
- **Bar and book:** twelve slots on keys 1 to 0, - and =, and a window listing every ability. Drag from the book to the
  bar or between slots; right click for Use, Add to bar or Remove, and Examine. The arrangement is saved with the
  interface layout.
- **A press is the swing:** it hits instead of the next ordinary attack and restarts the swing timer. Every swing,
  ordinary or not, starts the **global cooldown** of 3 beats, so pressing just after a swing waits it out.
- **Next:** a press during the global cooldown, or while walking up, is kept (the latest only) and used when it can be.
- **Armed:** in a fight, pressing one that lacks adrenaline, or whose own wait is longer than the global one, arms it.
  Ordinary swings and other abilities carry on; once it can be used it goes first, ahead of what is next. One at a time.
- **Taking it back:** press it again. Ending the fight disarms; walking off or doing something else also drops one that
  needs a target.
- **Refused, with the reason over the slot:** level too low, nothing to fight, or (out of a fight) not enough adrenaline
  or not ready. Abilities that hit nothing (Brace, Second wind) need no target.
- **Adrenaline** 0 to 100: an ordinary swing builds 2, a basic ability 10, a threshold needs and spends 50, an ultimate
  100. After 6 beats with no blow and no ability it drains 5 a beat. Knocked out, it is gone. Not saved.
- **Effects:** extra swings, bleeds (a part every 2 beats; they pay XP like any hit), a hobble (the target cannot
  swing), a guard (less damage taken) and a heal. Bleeds and hobbles follow only if a swing landed.
- **Opened by level**, in Attack, Strength, Defence or Constitution. Any weapon or bare hands. NPCs have none yet.
- **Automatic:** right-click an attack on the bar > Use automatically (an `A` on the slot). When nothing pressed is ready, the
  first automatic one in bar order that is off its wait and paid for takes the place of the plain swing. A press always goes
  first, and while something is armed the automatic ones spend no adrenaline. Kept with the interface layout; the client tells the
  server (`SetAutoAbilities`).
- **From an implant:** **Clamp** (the Grip Brace) costs 15% charge and no adrenaline: the next hit within 5 beats
  cannot miss and takes at least 1 off. It starts the global cooldown but does not hold back the ordinary swing. Its
  kind is `implant`, with `charge` and `sure` (beats) and no skill. It is not on a fresh bar: drag it from the book.
- **Content:** `content/data/abilities.toml`: `ability.*` with `name`, `description`, `kind`, `skill`, `level`,
  `cooldown` (beats) and any of `hits` (percent of the largest ordinary hit, one swing each), `accuracy`, `bleed`,
  `stun`, `guard`, `heal`. `content-check` validates them. The eight and their numbers are first drafts to tune in play.
- **Dev:** `::adrenaline 100`.

## Content
`fight = { health, attack, strength, defence, accuracy, damage, armour, speed, leash, respawn, sight, guard,
drops = { always = [...], main = [{ item, count = [1, 3], weight }], nothing } }` on an NPC; `gear = { accuracy, damage, armour, speed }` on a
worn item (`speed` only on a main-hand weapon, and required there); `heal` and `actions = ["Eat"]` on food.
`content-check` validates all of it.

## Health and safe zones
- A player who has neither hit nor been hit for 6 beats heals 1% of maximum health (at least 1) each beat; in a safe zone
  10%. Food heals at once and always says so in chat ("You eat the fish. It heals 30."), even at full health.
- Safe zones are tile rectangles in `content/zones.toml` (`shared::zones`; not named in the game). No fight may start in
  one (refused with "You can't fight here.") and any fight ends when either side is inside. The junction town is one.
- The health bar on the ability bar always shows health; its tooltip has the numbers.

## Known gaps
- Someone who comes into view of a hurt creature sees it unhurt until its health next changes.
- Game messages for kills and for being knocked out are plain placeholders.
- The dog is a boxy placeholder built in code (`client/models/feral_dog.gd`) with its own leg swing and tail; people have
  no attack clip, so a swing is a lunge toward the target and a hit knocks the target back a little. Real models and clips
  come with the art pass.

## Intended (later parts)
- A ranged style choice, recovering ammunition, creatures that shoot.
- **Ability bars:** several, with rebindable keys.
- Weapon-specific and area abilities.
- **Combat triangle:** Melee > Ranged > Netrunning > Melee (affects accuracy and damage taken).
- Crits; bleeds, stuns, binds, DoTs; boss mechanics.
- **Firmware** protection programs (Prayer analogue) drain implant charge.
- **Death:** no full-loot PvP in M1.
- **NPC AI:** retreat, attack styles, and special-attack scripts. Drop tables gain tertiary and shared rare tables.
