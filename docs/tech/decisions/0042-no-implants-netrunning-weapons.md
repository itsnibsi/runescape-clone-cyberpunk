# 0042: No implant system; netrunning is a weapon leg

2026-12-25. Status: accepted. Replaces the implant half of ADR 0041 ("Implants give numbers only") and the
proposed implant-suites plan of the same day. How a fight works: `docs/design/combat.md`.

## Context
Implants were a second worn layer (eight slots, a load budget, fitting scripts, an Equipment tab) carrying one
item: the Grip Brace at +6% to hit. The user proposed replacing the system with netrunning-type weapons.

## Decision
- **There is no implant system.** No container, slots, load, fitting verbs, tab or `implant` content field. The
  Grip Brace is ordinary hands gear (`gear.accuracy`, worn like the gloves it replaces); Dr. Lask sells it
  outright. An old save with a fitted brace finds it worn in the hands slot on joining, else carried or banked,
  so nothing is lost; saves write the old field empty from now on.
- **A weapon's leg carries the identity.** `leg` on gear (`striker`, `lancer`, `runner`; a shot defaults to
  lancer, anything else striker) and on a creature's fight. Striker beats lancer beats runner beats striker for
  ±10% hit chance (`Combat.triangle`), only between legged fighters; the Superintendent is a striker.
- **The signal jack** is the first runner weapon: melee reach, slow and hard, training with the melee styles
  until a Netrunning skill exists. No ammo, abilities or charge (ADR 0041 stands).
- `ServerMessage::Implants` stays in the protocol, never sent, as with ADR 0041's retired messages.

## Consequences
- One worn layer again: what you hold is how you fight. The Equipment window is gear only.
- Customisation that implants promised waits for weapon modifications (backlog); Cybernetics in `skills.md`
  becomes their intended maker skill.
- The Tower Clinic keeps its wake-up and bill roles; fitting nothing there is no loss.
