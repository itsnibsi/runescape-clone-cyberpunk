# Playthrough: try what is built

Status: **done 2026-12-11.** Everything passed in play. One note: no click mark on a tile you cannot reach (fixed the same day).

Before starting: close the game, `cargo build -p server -p client-ext`. `::tele`, `::setlevel`, `::item`,
`::adrenaline`, `::var` and `::die` set things up.

## Abilities and combat style (`2026-12-10-abilities.md`, `2026-12-10-combat-style.md`)
- [x] Fight a feral dog using the bar (keys 1 to =). Presses answer at once; queued and armed ones read clearly.
- [x] Drag abilities from the book to the bar; the layout is still there after logging in again.
- [x] Adrenaline builds, drains and is spent as expected; locked abilities show their level.
- [x] "Fights train" changes which skill gains XP.

## Health, notices, facing, shores (`2026-12-09-health-and-feedback.md`, `-polish-facing-notes-water.md`)
- [x] Health orb, eating, healing out of combat and in the junction's safe zone.
- [x] Notices and the XP pill are readable and out of the way.
- [x] You and the people you talk to face each other; the canal bank looks right.

## World (`2026-12-09-world-build.md`, `-world-landscape.md`, `-terrain-height.md`)
- [x] Walk from the junction east to Pleasant Acres: no stutter, and the quest marker is enough to find the way.
- [x] Ladders and stairs go down to the rail yard and up in the clubhouse; walls drop when you are indoors.
- [x] The hill, the pit and the quarry walk and click correctly.

## Quests
- [x] Mara's errand, start to end.
- [x] The level crossing, start to end (`::var crossing 0`), at the levels a new character would really have.

## Milestone boxes already built
- [x] Log in, move, menus and examine, bank and shop, the four skills, death and the recovery cache.
- [x] Log out and back in: position, items, gear, skills, quests and layout are all there.
