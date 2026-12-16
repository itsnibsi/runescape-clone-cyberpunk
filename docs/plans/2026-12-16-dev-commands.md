---
status: playtest
milestone: m3
depends: []
updated: 2026-12-16
---
# Dev commands for testing while playing

Status: All six steps built and tested (2026-12-16); waiting for the user to try them.

## Goal
Get into any situation, try the thing and get back again from the chat box, without a restart, a new character or the
database. Today's 25 commands are good at moving and looking; they are weak at undoing, repeating and finding names.
All dev server only, in `COMMANDS` (so `::help`, F2 and Tab know them). No protocol or save-schema change.

## Steps (one commit each, most useful first)
1. **Typing less.** Up/Down in the chat box walks through what you sent. `;` chains commands in one line, as `--cmd`
   does. `::find <word>` lists items, creatures, vars and places whose name holds the word. Add `::xp` to `COMMANDS`
   (it works today but `::help` and Tab don't know it). Tests: server for `::find`; `studio godot scripts`.
2. **Reset (risky: items).** `::reset skills | items | quests | all`; bare `::reset` explains them. `skills` also
   refills health; `items` empties bag, worn, bank, implants, cache and buy-back; `quests` puts every var back to its
   default; `all` is a new character's state, at home (`::arrive` for the cart). Also `::setlevel all <n>`.
   Destroyed items are audited as `command`. Tests first: each scope, what it must not touch, survives a relog.
3. **Savestates (risky: items).** `::save <name>`, `::load <name>`, `::saves`: the whole character, position included,
   in `dev/states/` beside the database like bookmarks. Load goes through the normal save migrations and audits the
   difference. Every `::reset` and `::load` first saves `undo`, so `::load undo` takes back a mistake.
   Tests first: round trip, old-schema file, bad file changes nothing. One review of steps 2 and 3 together.
4. **Fighting.** `::god` (take no damage, until logout), `::kill` (your target dies the real way: drops, XP, respawn),
   `::drops <creature> [rolls]` (roll its table 1000 times and print the rates; makes nothing, own RNG).
   Tests: each, and that `::drops` leaves the world digest unchanged.
5. **The world.** `::goto <creature|npc>` (beside the nearest one), `::bank` (open it anywhere), `::stops` (know every
   Line stop), `::respawn` (depleted nodes, dead creatures and ground spawns back now). Tests: one each.
6. **Fast forward.** `::speed <1-20>` runs the ticks that many times faster, for respawns, long crafts and grinding.
   It lives in the tick runner beside `::tick`; the simulation stays identical. Tests: in `tick.rs`, with `::tick`.

Each step updates `docs/tech/godot-tools.md` > Playing. After steps 3 and 6 I launch the game for you to try them.

## Risks
- `::reset` and `::load` create and destroy items: transactional and audited, or not at all.
- `::load` mid-fight, mid-ride or with a bank or shop open: end all of those first, as a knockout does.
- At high `::speed` the client may not keep up with interpolation. If it looks broken, cap it lower.

## Out of scope (backlog)
`::cam`, `::time` (light), `::kit` (savestates cover most of it), spawning objects or nodes, editing NPC stats live,
a clickable dev panel.

## Checking
Server tests as named, `studio check` for steps 2 and 3, `studio check --changed` for the rest. Playtest by you.

## Log
- 2026-12-16: approved and built. `::respawn` has no nodes to bring back: gathering spots do not deplete yet.
