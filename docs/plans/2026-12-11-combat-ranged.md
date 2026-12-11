# Combat part 4: Ranged, aggression, guards

Status: **approved 2026-12-11**, with the recommended choices. Follows `2026-12-08-combat.md` (outline). Two halves, each playable on its own, each
with one review of its diff. Tests first for the rules.

## 4a. Ranged
- **Skill:** Ranged, added at the end of the skill list, so old saves keep their numbers and start at level 1. It drives
  both accuracy and largest hit. Protocol bump.
- **Nail gun** (main hand) and **nails** (ammo slot, stackable), both made with Fabrication: 15 nails from 1 scrap
  steel. Recipes gain an output count. Bel also sells both, so a first try needs no grind.
- **Shooting:** up to 7 tiles with a clear line; walls and tall things block it, water and low things do not. Out of
  range or blocked, you walk until you can shoot. One nail a shot, gone for good, audited as `shot`.
- **No nails:** the fight stops and chat says why.
- **XP:** damage pays Ranged and Constitution. The melee style choice is left as it is.
- **Combat level:** blows count the better of Attack + Strength or twice Ranged.
- **Abilities:** attacking abilities become melee or ranged, refused with the wrong weapon. Two new ranged ones, a
  basic and a threshold. Brace, Second wind and Clamp work with either.
- **Looks:** placeholder gun and a nail streak from shooter to target.

## 4b. Aggression and guards
- **Aggression:** an aggressive creature goes for a player it can see within a few tiles, unless their combat level
  is more than twice its own. Never into or out of a safe zone; the leash stays as it is.
- **Who:** feral dog, scavenger and Shunter. Slag rats stay peaceful until hit.
- **Guards:** the Yard Guard stands at posts outside the junction and attacks aggressive creatures that come close.
  They win comfortably. XP is only for your own damage; a creature mostly killed by a guard drops nothing.

## Left out (to `docs/backlog.md`)
The scripted special attack and the incursions from the outline: neither is needed for the milestone box. Also the
combat triangle, a ranged style choice, recovering nails, and creatures that shoot.

## Choices for you (recommendations are written in above)
1. **Names:** "Nail gun", "Nails"; the two abilities **Double tap** (basic, two weaker shots) and **Pin** (threshold,
   target cannot swing for a few beats).
2. **Nails are always lost.** The other way is to recover some, which is kinder and adds litter.
3. **Which creatures are aggressive**, and that a high enough level makes them leave you alone.

## Done when
`pwsh tools/check.ps1` passes; the smoke tests cover shooting over water, a wall blocking, running out of nails, a
dog starting a fight and a guard ending one; and you have played it. Only then is the Combat box ticked.
