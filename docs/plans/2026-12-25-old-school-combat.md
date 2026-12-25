---
status: playtest
milestone: m4
depends: []
updated: 2026-12-25
---
# Old School combat: no abilities, weapon and style decide

Status: asked for by the user, 2026-12-25 ("remove all the abilities and change the combat to be like it is in oldschool runescape instead"). Approved 2026-12-25 with the first of each choice.

## Goal
Click an enemy and you trade blows by yourself, on the weapon's timer, until one falls or you walk off. What you decide is the weapon, the armour, the style, when to eat and
when to leave. It undoes most of `2026-12-24` active combat (in git), whose playtest was "fine for now".

## What changes
| | Now | After |
|---|---|---|
| Attacking | swings, 13 abilities, adrenaline, two waits | swings only |
| Answers | parry, dodge, openings, marks on every creature | none; creatures only swing (the boss: choice 1) |
| Style | picks the XP | also helps: Accurate +3 Attack, Aggressive +3 Strength, Defensive +3 Defence, Controlled +1 each; a gun has Accurate, Rapid (a beat faster), Long range |
| Walking off | the fight goes on | ends it; click the enemy to go back |
| Hit while idle or working | not pulled in while working | Auto retaliate, on or off |
| Eating | next swing 2 beats later | 3 beats |
| Keys | `1` to `=`, `C`, `Space`, `V` | free; click, `F` and `Tab` fight |

Already Old School's way and kept: the accuracy and hit rolls (`level + 8`, `bonus + 64`), a bare fist every 4 beats, 4 XP a hit point and a third to Constitution, ammunition, drops, food.

## Choices (recommendation first; approving takes the first of each)
1. **The caretaker boss** keeps its slam shown on the floor, to be walked off, as Old School's own bosses do. *Or* it only swings, and needs new ideas to be worth five people.
2. **Special attacks** (a weapon's own strong blow, from a bar that refills) stay out: you said all abilities. *Or* the vibro blade gets the first one.
3. **Creatures walk after you**, so running gets you away. *Or* they keep running you down; with no dodge, only food or a door saves you then.
4. **Healing by itself** falls to 1% of your health every 10 beats, so food matters. *Or* it stays at 1% a beat once a fight is over. Safe zones stay quick.
5. **Hits stay in tens** (100 health at the start). *Or* Old School's small numbers (10 health): every weapon, food and creature is written again.

## Steps (one commit each)
1. **The rules.** *Risky: protocol; tests first, one review.* Styles that help, auto retaliate, walking off ends it, eating, pace, healing; creatures and boss without tells but the slam.
   Tests: each style moves its number by the right amount, retaliate on and off, walking off, replays give the same digest. Docs: `combat.md`.
2. **The Combat window** in place of Abilities: the weapon, its styles, auto retaliate, combat level. Ability bar, adrenaline and dodge marks no longer shown. Tests: UI and world smokes.
3. **Balance.** A table of every creature at even level: time to win, health lost, food eaten; kept by a test. The boss: five beat it and one cannot. Docs: `grind.md`.
   **You play here, 10 minutes, before step 4 deletes anything.**
4. **Take the rest out.** *Risky: protocol, one review.* Abilities (data, scripts, engine, book, bar, icons, editor, guide), adrenaline, stuns, bleeds, parry, openings, dodge and with it the
   server's steering, since nothing else uses it; films walk by order instead. The Grip Brace keeps its accuracy and loses Clamp and its charge; Dr. Lask's lines follow.
   ADR 0041; ADR 0037 and 0040 amended; `design/`, `playtest.md`, `STATUS.md`.

## Risks
- **Fights get quieter.** On 2026-12-24 you asked for combat "more reactive and active"; this is the opposite. The play before step 4 is there to notice.
- **Defence and Strength lose their unlocks** (Brace, Hobble, Shove, Sledge, Sweep): levels then only move numbers, until there are weapons and armour to unlock.
- **Few weapons.** Gear is the main choice in this kind of combat, and there are a shiv, a pry bar, a vibro blade and a nail gun. More are content work after this.

## Out of scope (to `backlog.md`)
Prayer's counterpart (Firmware), stab, slash and crush, the combat triangle, magic's counterpart, run energy, levels needed for gear, creatures that shoot.

## Checking
`studio check` and the Godot smokes at each commit, full before the play. You: a trip for scrap past the dogs, then a scavenger and the yard shunter with food.

## Log
- 2026-12-25: written from `combat.md`, the fight scripts and the Old School RuneScape wiki (maximum hit, special attacks, food). The +3 and +1 for styles are from memory, to be checked in step 1.
- 2026-12-25: step 1 built, protocol 47. The bonuses are the wiki's; Long range is also +3 Defence and 2 tiles, and shares its XP. Without the old openings and automatic Haymaker five people could
  not out-hit the boss's mending: it has 2000 health and mends 3 (from 4500 and 10); five of level 15 take about 200 s. Rip now pays a new fighter too, for more health lost.
- 2026-12-25: step 2 built. Health and the padlock are a small bar of their own where the ability bar was. Ability files stay until step 4 but nothing shows them; the plays of the
  parry and the sweeper's heavy blow are replaced by `slam.txt`.
- 2026-12-25: step 3 built: no creature needed new numbers (table in `grind.md`). Steps 1 to 3 wait for the play in `playtest.md`.
