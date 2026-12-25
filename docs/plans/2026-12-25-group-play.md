---
status: playtest
milestone: m3
depends: [2026-12-24-online.md, 2026-12-24-running-a-realm.md]
updated: 2026-12-25
---

# Group play: stage 4 of the online road

Status: built, waits for the user's play. The user asked for the plan and the build together (2026-12-25); choices are Claude's, logged, reversible.

## Goal
Five people do something together that none of them can do alone, each is paid for it, and no other group can get in the way.
Alone, everything there is today plays as before.

## What you would play
Behind the core door on floor 1 of the Dead Tower is the lift shaft, and in it Concord's **Superintendent**, a machine that still runs the
building. The door takes your party into a shaft of its own. It mends itself faster than one person can break it, slams wide, picks on
others than whoever stands in front, and calls sweepers. Beaten, it leaves something for every one of you. Leave, and next time it is whole again.

## Rules
- **Credit.** The server remembers what each player did to a creature. When it falls, everyone in the winning group who hurt it and is still near is
  credited: contracts and quests count for each. The winning group is the party (or the one alone) with the most damage. Who counts is a formula in Luau.
- **Loot.** An ordinary creature's drop is rolled once and is the group's in turn, private to that member as now. A creature marked `each` in
  its data rolls for everyone credited, privately. XP stays by one's own damage. Guards taking most of the work still leaves nothing.
- **Copies.** A place marked as an instance in the maps exists once for each group. Whoever goes in joins the copy a party member is in, or one of
  their own; it takes five. A copy lasts until nobody and nothing of anybody's is in it.
- **Nothing is lost there.** Knocked out inside, your recovery cache waits outside the door. Log out, or the server stops, and you are outside
  the door next time. A dropped line keeps your place, as anywhere.
- Leaving the party inside does not throw you out. No lockouts, no daily limits, no key to buy.

## How
- A copy is a plane of its own on the server (its number times 64 above the real one), so whatever compares planes already keeps copies apart;
  what is sent or saved carries the real plane, and the client never knows. ADR 0039.
- Scripts get verbs for going in and out, for who is near, and for whom a creature goes for. The boss is data and Luau.

## Steps
1. Credit and loot, with the rule in Luau. Tests first: one alone as before, a party of two, two groups, a guard, somebody who left.
2. Copies. Tests first: two groups never meet, hit, hear or loot each other; caches, logging out, taking over a line, the copy closing.
3. The shaft (modelled from kit that exists), its door, the Superintendent and what it leaves.
4. Proof: five players of level 15 driven by script beat it, one of the same level cannot, three cannot by standing still. A Godot smoke goes in and out.
5. Docs: combat, maps, scripting, tick order, ADR, playtest.

## Out of scope (to `backlog.md`)
Finding a group for you, roles and healing, harder versions, lockouts, need-or-greed rolls, raid groups, more bosses.

## Risks
- Items: a drop, a cache or a trade ending up in a copy that closes. Conservation tests run inside one.
- A place that forgets the copy's plane. It then sees a different plane and refuses, which is safe.

## Checking
`studio check`, Godot smokes. Whether it is fun with five real people cannot be shown here and stays open.

## Log
- 2026-12-25: steps 1 to 5 built. Five level-15 bots beat the Superintendent in 155 to 166 s; one alone had 99% of it left after 291 s; three standing still
  lose. The world smoke goes in and out (`instance`). Below ground the camera now stops at big walls. Not tried by five people.
