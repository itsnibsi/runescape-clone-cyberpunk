# How long the grind is

Measured with `studio sim progression <skill> --from 1 --to 99` (best XP method open at each level, no walking or banking, so
real play is slower). **Before** is 2026-12-16 on commit `68a7b75`; **after** is the ladders in `progression-ladders.md`
(2026-12-21). The sim costs a gather at the chance it has where it opens, so feed figures are the slow case.

| Skill | | to 20 | to 30 | to 50 | to 70 | to 90 | to 99 | New things at |
|---|---|---|---|---|---|---|---|---|
| Salvaging | before | 12 min | 24 min | 2.1 h | 14.2 h | 102 h | 249 h | 1, 5, 10, 15 |
| | after | 9 min | 18 min | 1.6 h | 9.0 h | 53 h | 118 h | 1, 5, 10, 15, 20, 30 ... 90, 99 |
| Fishing | before | 14 min | 30 min | 2.5 h | 16.6 h | 119 h | 290 h | 1, 5, 15 |
| | after | 10 min | 19 min | 1.6 h | 9.1 h | 53 h | 118 h | 1, 5, 15, 20, 30 ... 90, 99 |
| Cooking | before | 7 min | 14 min | 1.3 h | 9.3 h | 67 h | 163 h | 1, 5, 15 |
| | after | 6 min | 11 min | 49 min | 4.5 h | 26 h | 59 h | 1, 5, 10, 15, 20, 25, 30, 40, 45, 50, 60, 65, 70, 80, 85, 90, 99 |
| Fabrication | before | 2 min | 6 min | 38 min | 4.5 h | 32 h | 79 h | 1, 3, 5, 12, 15 |
| | after | 3 min | 6 min | 35 min | 3.6 h | 22 h | 50 h | 1, 3, 5, 10, 12, 15, 20, 25, 30, 40, 50, 55, 60, 70, 80, 90, 99 |

## What a skill asks of the ones that feed it (hours of the feeder, and as a multiple of the skill's own time)
| | Fed by | before | after |
|---|---|---|---|
| Cooking (own 163 h → 59 h) | Fishing | 621 h (3.8) | 98 h (1.7) |
| | Salvaging, Fabrication (tins) | none | 4 h and 3 h (0.1) |
| Fabrication (own 79 h → 50 h) | Salvaging | 746 h (9.4) | 133 h (2.65) |
| | Cooking, Fishing (oil) | none | under 1 h |

## What changed, in terms of the four problems
1. **Skills ran out of new things at 15.** Now a source, recipe, tool or dish opens at least every 10 levels in each skill.
   (Sources above Salvaging 20 and Fishing 15 are not on any map yet: `progression-ladders.md`, Placement.)
2. **The start is very fast.** Unchanged in time (to 20 in 2 to 10 min); the first rungs are the same, so the first ten minutes are
   not lengthened. Fabrication 15 now takes the welding mask from half the parts, so it is not slower.
3. **Fabrication was slow to feed.** Recipes take about two gathered units, from sources that work 70% or more of the time. 9.4 → 2.65.
4. **Dead methods.** Each is either the XP pick over a band of levels, or kept for an item (list in `progression-ladders.md`).

## Caveats
- Gathering 99 is 118 h, down from 249 and 290. That is deliberate: the old figure was one 35-XP-a-turn method for 84 levels. XP
  per turn now climbs from 38 to 95. If it feels short, raise the XP column of the tiers (or lower the chances); every 10% of XP is 10% of time.
- Fabrication and Cooking are shorter than the gathering skills that feed them, as before; the real time is the feeder's.
- Not measured: tools and the supplier's own level, walking, banking, burnt food.
