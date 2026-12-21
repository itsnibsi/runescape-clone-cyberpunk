# How long the grind is

Measured with `studio sim progression <skill> --from 1 --to 99` on the ladders in `progression-ladders.md` (2026-12-21):
best XP method open at each level, no walking or banking, so real play is slower. The sim costs a gather at the chance it
has where it opens, so feed figures are the slow case.

| Skill | to 20 | to 30 | to 50 | to 70 | to 90 | to 99 | New things at |
|---|---|---|---|---|---|---|---|
| Salvaging | 9 min | 18 min | 1.6 h | 9.0 h | 53 h | 118 h | 1, 5, 10, 15, 20, 30 ... 90, 99 |
| Fishing | 10 min | 19 min | 1.6 h | 9.1 h | 53 h | 118 h | 1, 5, 15, 20, 30 ... 90, 99 |
| Cooking | 6 min | 11 min | 49 min | 4.5 h | 26 h | 59 h | 1, 5, 10, 15, 20, 25, 30, 40, 45, 50, 60, 65, 70, 80, 85, 90, 99 |
| Fabrication | 3 min | 6 min | 35 min | 3.6 h | 22 h | 50 h | 1, 3, 5, 10, 12, 15, 20, 25, 30, 40, 50, 55, 60, 70, 80, 90, 99 |

## What a skill asks of the ones that feed it
| Skill (own time) | Fed by | Hours of the feeder (multiple of own time) |
|---|---|---|
| Cooking (59 h) | Fishing | 98 h (1.7) |
| | Salvaging, Fabrication (tins) | 4 h and 3 h (0.1) |
| Fabrication (50 h) | Salvaging | 133 h (2.65) |
| | Cooking, Fishing (oil) | under 1 h |

## Caveats
- Gathering 99 at 118 h is deliberate: XP per turn climbs from 38 to 105 up the tiers. If it feels short, raise the XP
  column of the tiers (or lower the chances); every 10% of XP is 10% of time.
- Fabrication and Cooking are shorter than the gathering skills that feed them; the real time is the feeder's.
- Not measured: tools and the supplier's own level, walking, banking, burnt food.
- Map positions of the higher sources are placeholders (`progression-ladders.md`, Placement).
