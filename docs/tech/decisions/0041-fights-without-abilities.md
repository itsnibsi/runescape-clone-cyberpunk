# 0041: Fights without abilities, and nobody steers

2026-12-25. Status: accepted. Replaces what ADR 0040 kept of ADR 0037 (the dodge and the server's steering). How a fight works: `docs/design/combat.md`.

## Context
The user asked to "remove all the abilities and change the combat to be like it is in oldschool runescape", played the result, and said to delete the old parts.
Abilities, adrenaline, parry, dodge, openings, bleeds, stuns, guards and implant charge were then used by nothing.

## Decision
- **A fight is swings.** Weapon, armour, style, food and when to leave decide it. A creature may still wind up a heavy blow (`mark`, `on_mark`); the only answer is to walk.
- **All movement is ordered and walked by the server.** The client never moves its own body, so the budget, `Spot`, `PutBack` and `Strides` are gone.
- **Implants give numbers only.** They have no charge; the charge cell and the power pack are goods.
- **Retired messages keep their name and place, without fields** (protocol 48), because postcard counts variants by index and the golden bytes of the others should hold.
  `HitKind` lost its tail and `Effect` went whole: they had nothing after them, and the handshake refuses any other version.
- **Old saves load.** The charge in them is ignored, and so are the ability bar's keys in a saved layout.

## Consequences
- Films lead people about by walk orders (`film_crew.gd`), a tile at a time.
- The trailer "One night's work" shows the old fights, and cannot be filmed again as it was.
- About 6000 lines went. Git has them: the commit before this file.

## Revisit if
Weapons get a strong blow of their own (special attacks): that is one attack script and a bar, not this system back. A gamepad would want steering: start from ADR 0037.
