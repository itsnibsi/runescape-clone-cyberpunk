---
status: playtest
milestone: m4
depends: [2026-12-21-rework.md]
updated: 2026-12-22
---
# Cut 4: combat to Luau

Status: all steps done, waiting for your play check (`docs/playtest.md`). Approved 2026-12-21 with two decisions: abilities raise the same `swing` event, and `swing` handlers may take
several ticks (wind-up, then hit) so the "tick combat with an action layer" direction (telegraphed tile attacks, dodging
by position) is a content experiment on top, not a rewrite. Cut 4 of `2026-12-21-rework.md`, ADR 0032 section 6. No save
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
  (option = style or ability id). The handler decides the outcome and **may wait** (`wait_ticks` for a wind-up, then
  strike); the engine runs it as a script owned by the attacker, ended by `interrupt` when the attacker dies, is
  stunned or loses its target. The timer length comes from a free field. Later experiment (not this cut): verbs that
  mark tiles and hit what stands on them when the wind-up ends.
- New verbs (ADR table): `hp.strike(target, amount, kind)` (clamps, credits the attacker, triggers `fell` in Rust),
  `hp.heal`, `hp(target)`, `max_hp(target)`, `random(n)` and `chance(p)` from the world RNG, `add_xp(stat, amount)`,
  `set_combat_style`. Event `hit:<def>` `{ target, source, amount }` after damage lands.
- `content/scripts/server/shared/combat.luau`: the formulas, as plain functions. `skills.luau`-style helpers
  (`combat_level`) live beside it. Numbers (accuracy, damage, armour, speed) are free fields on items and NPCs.
- Decided: abilities raise the same `swing` event with their id, so one script owns all damage and no formula is left in
  Rust. `tools/sim` loads the script host and calls `combat.luau`: no second copy of the maths.

## Steps (one commit each; `studio check --changed`, scenarios at the end)
1. **Golden tests first** (risky: balance and RNG order). Pin today's results as numbers, not as calls to the Rust
   formulas: a hit-chance and max-hit table, XP per damage and the style split, combat levels, and three seeded fights
   (player vs two NPC kinds, with and without a ranged weapon) recorded as final hp, ticks and XP. Must pass before and
   after every later step. Docs: none.
2. **Verbs, events and entity-owned runs.** A generic run owned by an entity (player or NPC), with `wait_ticks`,
   `interrupt` and the tick budget, beside conversations. `hp.strike`, `hp.heal`, `hp`, `max_hp`, `random`, `chance`, `add_xp`, `swing`, `hit`;
   prelude, typings, verb-table test, `scripting.md`. Tests: each verb, a `swing` handler that strikes for a fixed
   amount, seeded `random` replays the same, the per-tick budget still holds with 50 fighters.
3. **Formulas to Luau.** `combat.luau` plus the `swing` handlers for the player and NPCs; Rust `strike`/`hurt` shrink to
   the verb. Golden tests unchanged. Free fields added to the item and NPC TOML by a script (`content-check`
   verifies). Review of the diff by a second reader (economy).
4. **XP, styles, eating, combat level** to script (`credit`, `combat_skills`, `eat`); combat level asked of the module
   (the HUD message keeps its shape). Golden tests unchanged.
5. **Abilities on the same event.** `ability_tests` stay green.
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
- 2026-12-21 step 1: goldens in `server/src/world/combat_golden_tests.rs` (hit-chance, max-hit, XP, combat-level and share tables, a 1,080-cell hit-chance grid as one hash, three seeded dog fights, a controlled-style fight, a knock-out fight). They pass on the Rust formulas; they are the fixed point for steps 3 to 6.
- 2026-12-21 step 2: runs and verbs (`world/runs.rs`, `runs_tests.rs`). `swing:<npc>|player|*` and `hit:...` events (exact key, then `*`) start a run owned by the creature when a handler is bound; unbound creatures keep the Rust swing, so the goldens still pass unchanged and creatures can be moved one at a time. Runs may `wait_ticks`, end with `interrupt` (`stunned`, `target_lost`), share the 4 ms budget, are in the digest and are dropped on reload; chains of runs stop at 4. Verbs `hp.get|max|heal|strike`, `random`, `chance`, `add_xp` (also usable in conversations and timers). Entity handles gained `x, y, level`. Checked with 4 players under a zero budget; the 50-fighter tick measurement moves to step 7, where real handlers exist.

- 2026-12-21 step 3: `content/scripts/server/shared/combat.luau` (hit chance, max hit, `blow`) and `combat/swing.luau` (`swing:*`) now decide every ordinary swing of players and creatures. Two read verbs, `combat_stat(target, name)` and `take_sure()`, hand the script both sides' numbers; **deviation:** the numbers still come from the typed `gear` and `fight` fields through Rust's `stats_of`, not from free fields, because gear sums and the ranged swap are the equipment-bonus cut's job (moving them now would cost a second formula in TOML). The goldens run twice, with and without the shipped scripts, and agree to the digest (loading scripts rolls dice for timers, so the test restores the RNG). Rust `strike`/`hurt` stay for abilities until step 5, the unbound fallback goes in step 6.
- 2026-12-21 step 4: events `deal:player` (a player's blow took hit points off: `{actor, target, amount, tick}`) and `eat:player` (`{actor, food, heal}`), bound in `combat/xp.luau` and `combat/eat.luau`; `combat.luau` gained `xp_for_damage`, `style_skills`, `share`, `combat_level`. Rust keeps taking the food, setting the delay, the audit line and the kill; with no handler bound the old Rust path runs, so the goldens run both ways (a new golden compares scripted and unscripted meals; the golden world now gives the style variable the shipped id). **Deviation:** `combat_level` exists in Luau but Rust's three callers (aggression filter, clinic bill, HUD) still use the Rust formula: they need a synchronous call from Rust into a module, which the event model has no way to make. It goes with step 6 (or a small `call` facility if the HUD cut wants it first). Heal still comes from the typed `heal` field.
- 2026-12-21 step 5: abilities raise `swing` with the ability's number as `option`; `Combat.ability` (in `combat.luau`) rolls each blow, then the bleed and stun. New verbs `take_shot(target)` (ammunition and the shot, as the ordinary swing takes it), `ability(option, name, index?)` (reads the def) and `afflict(target, kind, ...)`. Rust keeps the bleed tick and the stun timer; with no handler bound or the tick's script time spent, `use_ability` takes the old Rust path (goes in step 6). `ability_tests` pass unscripted; a new parity test runs two-hit, bleed, stun and threshold abilities both ways and compares blows, health and effects. A target that a blow leaves at 0 hit points now gets no bleed (before: only if it was gone from the world).
- 2026-12-21 step 6: the Rust rules are gone. Deleted: `strike`, the unbound swing, XP for damage, the meal fallback and the ability fallback in `world/`; `hit_chance_permille`, `xp_for_damage`, `share`, `style_skills`, the style table and their tests in `shared::combat`. A creature with no `swing` handler does not swing, so **every test world now loads the shipped combat scripts** (`harness::install_combat_scripts`: `combat/*` and `shared/combat.luau` only, dice and style variable kept as they were), and a pre-existing bug the fallbacks had hidden was fixed: events raised during a run were started after the blow that raised them, so a **killing blow paid no XP**; a raised event now carries who is in it as written down at the time (`Raised` holds `ScriptEntity` snapshots). New: **formulas** (`on_formula`, `ScriptHost::formula`, `FORMULAS`: `combat_level`, `hit_chance`, `max_hit`; pure, whole-number, budgeted, memoised, typed per arity), used by the aggression filter and the clinic bill (the last callers of `combat_level`) and by `tools/sim`, which now asks the scripts and prints the same numbers as before. The goldens now ask the scripts for their tables and play the fights scripted (they pass unchanged, so the numbers are the Rust ones), the XP table is read off the real `deal` event, and one test keeps the client's display copies of `max_hit` and `combat_level` (still in `shared::combat`, because the client runs no scripts: cut 8) equal to the scripts. A damaging ability now waits whole while its swing script is busy or the tick's script time is spent, instead of being spent on nothing. Deviation: the plan's "`combat_tests` ported to scenario tests" is not done: they already are scenario tests of the scripts, since the fallbacks went and the harness runs the shipped ones.
- 2026-12-21 step 7: acceptance. `world/acceptance_tests.rs`: a copy of the shipped data plus one TOML file (a halberd with `gear` and a wolf with a `fight` table, ids assigned as `content-check --write` does, no script touched) is spawned with `::spawn` and fights by the rules: the halberd's blows never pass the 17 its numbers allow and exceed unarmed 9, the wolf's reach 28 and exceed 17, the wolf swings every 18 ticks and the halberd every 30, as the data says. `server/tests/tick_budget.rs` gained fifty fights (ten players on open ground, five feral dogs each, through the shipped scripts in the real world with 318 creatures): mean 8.1 ms, worst 29.4 ms on the test profile (the 10 ms mean and 50 ms worst limits apply to release builds, as in the other cases), 3,418 blows sent in 300 ticks, nothing deferred. Left for you: the play check (fight a few kinds, eat, use an ability, level up) and, if it feels right, `done` for this plan.

