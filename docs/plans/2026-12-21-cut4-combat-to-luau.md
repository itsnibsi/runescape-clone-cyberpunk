---
status: proposed
milestone: m4
depends: [2026-12-21-rework.md]
updated: 2026-12-21
---
# Cut 4: combat to Luau

Status: proposed 2026-12-21, waiting for approval. Cut 4 of `2026-12-21-rework.md`, ADR 0032 section 6. No save
compatibility needed. Cuts 2 (script host) and 3 (stats, containers, free def fields) are done and are what this stands on.

## Goal
The engine keeps **who fights whom** (engagement, reach and range, chasing, the swing timer, respawn) and two generic
verbs on hit points. Everything with a combat word in it (hit chance, damage roll, styles, XP for damage, combat level,
eating) is a Luau module reading item and NPC fields. Test: a new enemy with its own numbers is TOML only.

## What it replaces (measured)
`world/combat.rs` 1,080 lines (formulas in `strike`, `hurt`, `credit`, `combat_skills`, `eat`), `shared/src/combat.rs`
267 lines (hit chance, max hit, styles, combat level, XP split), `combat_tests` 896 lines, a lab in `tools/sim`.
Abilities (`abilities.rs`), death (`fell`, `knock_out`, drops) and ammo call `strike`/`hurt`; they stay Rust this cut.

## Design
- Engine: each attacker whose swing timer is up raises event `swing:<npc def or player>` `{ actor, target, option }`
  (option = style or ability id). The handler decides the outcome; the timer length comes from a free field.
- New verbs (ADR table): `hp.strike(target, amount, kind)` (clamps, credits the attacker, triggers `fell` in Rust),
  `hp.heal`, `hp(target)`, `max_hp(target)`, `random(n)` and `chance(p)` from the world RNG, `add_xp(stat, amount)`,
  `set_combat_style`. Event `hit:<def>` `{ target, source, amount }` after damage lands.
- `content/scripts/server/shared/combat.luau`: the formulas, as plain functions. `skills.luau`-style helpers
  (`combat_level`) live beside it. Numbers (accuracy, damage, armour, speed) are free fields on items and NPCs.
- **Decision for you: abilities and `tools/sim`.** Abilities (cut 7) still need a damage number from Rust. Options:
  (a) abilities raise the same `swing` event with their id, so one script owns all damage (recommended: one
  source of truth, no formulas left in Rust); (b) keep a small Rust formula until cut 7 (duplicates numbers, drifts).
  `tools/sim` follows (a): it loads the script host and calls `combat.luau`, no second copy of the maths.

## Steps (one commit each; `studio check --changed`, scenarios at the end)
1. **Golden tests first** (risky: balance and RNG order). Pin today's results as numbers, not as calls to the Rust
   formulas: a hit-chance and max-hit table, XP per damage and the style split, combat levels, and three seeded fights
   (player vs two NPC kinds, with and without a ranged weapon) recorded as final hp, ticks and XP. Must pass before and
   after every later step. Docs: none.
2. **Verbs and events.** `hp.strike`, `hp.heal`, `hp`, `max_hp`, `random`, `chance`, `add_xp`, `swing`, `hit`;
   prelude, typings, verb-table test, `scripting.md`. Tests: each verb, a `swing` handler that strikes for a fixed
   amount, seeded `random` replays the same, the per-tick budget still holds with 50 fighters.
3. **Formulas to Luau.** `combat.luau` plus the `swing` handlers for the player and NPCs; Rust `strike`/`hurt` shrink to
   the verb. Golden tests unchanged. Free fields added to the item and NPC TOML by a script (`content-check`
   verifies). Review of the diff by a second reader (economy).
4. **XP, styles, eating, combat level** to script (`credit`, `combat_skills`, `eat`); combat level asked of the module
   (the HUD message keeps its shape). Golden tests unchanged.
5. **Abilities on the same event** (option a), or the stopgap if you pick (b). `ability_tests` stay green.
6. **Delete.** `shared/src/combat.rs` formulas, the formula half of `world/combat.rs`, the Rust tests the golden and
   scenario tests now cover (`combat_tests` ported to scenario tests of the scripts); `tools/sim` re-pointed;
   `system-map.md`, `tick-order.md`, the audit table and the plan Log updated.
7. **Acceptance.** Add a second enemy kind and a new weapon with TOML only (a test does it); measure the tick with
   50 fights and scripts on (budget 50 ms); `studio check` full, Godot smokes; launch it for a play check.

## Risks
- RNG order changes balance silently. Mitigation: step 1 goldens, one `random` stream, same call order.
- Script round trips slow the tick. Mitigation: per-tick budget (done), measured in steps 2 and 7; a deferred swing
  only delays the hit by a tick.
- Abilities, death and drops stay coupled to Rust until cut 7. Accepted, and named in the log.

## Out of scope (to `backlog.md`)
Abilities as defs, death and clinic bill, drop tables (cut 7); ammo and gathering (cuts 5 and 6); new enemies or
balance changes; the client combat HUD (cut 8).

## Checking
Light checks while iterating, `studio check --changed` per commit, full `studio check` and `studio test --scenarios`
at step 7, the Godot smokes, then one play check by you (fight a few kinds, eat, level up).

## Log
