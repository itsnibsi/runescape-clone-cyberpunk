# Combat style: choosing what a fight trains

Status: **done, tried in play 2026-12-11.** Earlier: **built overnight 2026-12-10 without prior approval** (the user asked for work to continue); waiting to be tried.

- **Problem:** only Attack (and Constitution) gained XP, so Strength and Defence could not be trained and nothing said
  what any of them do.
- **Choice:** the Skills window has "Fights train: Attack | Strength | Defence", named after the skill rather than a
  stance ("Accurate", "Aggressive"). Hovering a skill says what it does. Constitution always gains with it.
- **Server:** `SetCombatStyle` (protocol 24); the style is the synced var `var.combat_style`, so it is saved and sent
  to the client with no schema change.
- **Left out:** splitting XP three ways, per-weapon styles, stance bonuses. Abilities (Milestone 1) may change this.
