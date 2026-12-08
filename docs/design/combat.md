# Combat

The intended design, from the project brief. None of it is built yet (roadmap step 13).

## Combat (RS3-style ability combat)
- **600 ms beat base.** Global cooldown of **3 beats** between abilities. Auto-attacks fire between abilities on
  the weapon's attack speed.
- **Ability bars:** multiple bars, drag-and-drop from the ability book, with keybinds.
- **Adrenaline** 0–100%: **basic** abilities build it, **threshold** abilities spend some, and **ultimates** need
  and spend a lot. Exact numbers are ours to tune in data, not hardcoded.
- **Combat triangle:** Melee > Ranged > Netrunning > Melee (affects accuracy and damage taken).
- Accuracy vs. armor rating → hit chance; damage within a range; crits; bleeds, stuns, binds, DoTs; boss
  mechanics.
- **Firmware** protection programs (Prayer analogue) drain implant charge.
- Food and stims heal or buff with beat delays. Eating costs a beat of attack timing (RS-like).
- **Death:** respawn at the nearest clinic. Dropped items sit in a time-limited **recovery cache** at the death
  location (gravestone-like). There is no full-loot PvP in M1.
- **NPC AI:** data-driven aggression, aggro range, leash, retreat, attack styles, and special-attack scripts.
  Drop tables have always, main, tertiary and shared rare tables.
