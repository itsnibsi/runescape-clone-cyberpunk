# 0015. Combat numbers: health and damage in tens

Status: accepted, 2026-12-09.

## Decision
Health is 10 per Constitution level and damage is on the same scale: the largest hit is
`(Strength + 8) x (weapon damage + 64) / 64`, and a hit rolls 0 up to that. Hit chance is the ratio of
`(level + 8) x (bonus + 64)` on each side. XP is 4 per 10 damage (the classic 4 per hit point), a third more to
Constitution. The formulas are pure functions in `shared::combat`; every stat is data.

## Why
The plan fixed health at 10 x level. With the old small damage scale a level-1 fight against a 40-health dog would have
taken over ten minutes. Scaling damage with health keeps the classic feel (a few hits to a kill early, hundreds of
health late) and keeps XP per hit point where the curve expects it. The hit-chance ratio is a generic mechanic and needs
no tuning knobs until play shows a need.

## Consequences
Damage is rounded to whole points and XP is rounded to the nearest point per hit, so a 1 to 4 point hit pays nothing.
Changing the scale later means changing the content stats, not the code.
