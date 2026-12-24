---
status: playtest
milestone: m4
depends: [2026-12-21-cut4-combat-to-luau.md, 2026-12-21-cut5-work-to-luau.md]
updated: 2026-12-24
---
# Two new skills: Excavation and Bounty Hunting

Status: all five steps built 2026-12-24; waits for your play (`docs/playtest.md`, "Digging" and "Bounties").

## Goal
Something to do besides standing at a source: a find you put back together, and a contract that sends you across the map. Each skill gets
a first slice to level 15 that takes about 10 minutes to judge. It lives in the old world, since the Dead Tower's slice keeps its nine skills.

## What you would play
**Excavation** (redesigned 2026-12-24 after play: "Feels like scavenging", "Make it more like Archaeology"). Hotspots that you uncover over
several turns until a broken find comes out; your survey drone marks the best spot and moves, so you follow it; materials and spoil come up
on the way, and a sieve turns spoil into materials. Restoring takes materials from several sites and gives most of the XP. Collectors
take sets of them and pay in chits that buy digging upgrades. Tables: `docs/design/skills.md`, "Digging".

**Bounty Hunting.** A fixer gives one contract at a time, picked at random from those your level allows. Each counted kill gives Bounty Hunting XP on top of combat
XP; finishing pays scrip and **markers**, which the fixer trades for rewards. Dropping a contract costs a marker, or is free with none.

| Level | Contract | Count |
|---|---|---|
| 1 | Slag rats | 8 |
| 1 | Feral dogs | 8 |
| 5 | Feral dogs, a longer list | 15 |
| 10 | Scavengers | 6 |
| 15 | The yard shunter | 1 |

## Steps (one commit each)
1. **Excavation, the skill.** Stat (order 9), brush, three sites, finds, sorting table, recipes, map placements. TOML only. Tests: the shipped-stats and
   recipe-level tests updated, `studio sim progression`. Docs: `skills.md`, `progression-ladders.md`.
2. **Collections.** Collectors who want a set of restored finds, once each and then again; a currency for upgrades (a better pick, a surer drone).
   Dialogue shown in chat first. Tests: a set is taken and paid once; too little room changes nothing. *Economy: one review.*
3. **`fell:<npc>` event.** Raised for the player who gets the drop, once per kill, and not when guards did most of the work. Tests first: killer, guard-helped, bleed, a
   logged-out owner; combat goldens unchanged. Docs: `scripting.md`.
4. **Bounty Hunting.** Stat (order 10), contract vars, fixer script, contracts as data. Tests: only the target counts, it survives a relog, it pays
   once, a full pack loses nothing. *Saves and economy: tests first, one review.*
5. **Finish.** Skill pictures, contract progress in Messages, `docs/playtest.md`, system map, content counts, full `studio check` and Godot smokes.

Steps 1 and 2 can be played without 3 and 4. Steps 1 and 3 share no files, so they could run as parallel sessions.

## Decisions for you (recommendation first)
- **Where.** (a) Dig sites along the Line near the junction, the fixer in Brakeman's Cross. (b) All in the Cross, less walking, less reason to travel.
- **Rewards for markers.** (a) One useful item, a pack-sized convenience, and a cosmetic. (b) Cosmetics only. (c) Stronger gear, which competes with Fabrication.
- **Parties.** (a) A kill counts only for whoever gets the drop, until shared credit in stage 4 of the online plan. (b) Counts for the whole party now.
- **Names and voices.** Skill names are from `skills.md`; finds, fixer and collector are placeholders. I show the dialogue in chat before building it.

## Risks
- **Paying twice or losing a reward:** pay and contract state change in one run with no wait; tests in steps 2 and 4.
- **Money from nothing:** rewards are set against what the same time earns now, checked with the shop-profit test and measured before merging.
- **Few creatures:** four kinds, and one yard shunter in the world, so its contract may mean waiting for a respawn when others hunt it.
- **Borrowed models:** new things use existing art until you like the activity.
- **A third active plan** beside online and tower engine, over the limit of two. I would pause online stage 2 while this is built.

## Out of scope (to `backlog.md`)
Levels 16 to 99, Infiltration, Farming, new creatures, boss contracts, a contract window, a marker shop window (the client shows shop prices in scrip), new models.

## Checking
`studio check --changed` per commit, then you: 10 minutes per skill from level 1. Is digging different enough from salvaging? Does a contract make you want another?

## Log
- 2026-12-24: step 1 built. The handset takes scrap steel, not wire: wire needs Salvaging 5 and this must work from level 1.
- 2026-12-24: step 3 built before step 2, which waits for the dialogue to be read. The event is `fell:<npc>`, keyed by what fell.
- 2026-12-24: step 1 rebuilt on Archaeology's mechanics after the user played it. Mysteries, research and passive powers are left for later (`backlog.md`).
- 2026-12-24: step 4 built: five contracts, the fixer Halka in the Cross, markers and three things they buy.
- 2026-12-24: step 2 built: two collectors, four sets, finder's chits, two drone upgrades and the survey pick.
