---
status: done
milestone: m4
depends: [2026-12-21-rework.md]
updated: 2026-12-21
---
# Cut 3: stats and containers, declared in TOML

Status: approved 2026-12-21 (all seven steps in one go). In progress. Cut 3 of `2026-12-21-rework.md`, following ADR 0032 section 4. **No save
compatibility is kept** (user, 2026-12-21: the only player is the user): old saves are dropped, the 16-step snapshot
migration chain goes, and the schema restarts at 1.

## Goal
The engine stops knowing the words skill, inventory, bank, equipment and implant. It knows **stats** (a key, an XP total,
a level curve) and **containers** (a key, slots, a stacking rule). Both are declared in TOML; scripts and later cuts
build every rule on them.

## What it replaces (measured)
`enum Skill` (9 skills, 39 files, 177 uses), `GearSlot` (19 files, 91), `ImplantSlot` (8 files, 34), fixed
`INVENTORY_SLOTS` and `BANK_SLOTS` (12 files, 35), a `Skills` protocol message, separate inventory, bank and equipment
messages and panels, and 16 save migrations in `persist/snapshot.rs`.

## Design
- `content/data/stats.toml`: `[stat.salvaging]` with `name`, `start_level` (1), `curve` (`classic`), `shown`, `group`.
  Numeric ids come from `ids.lock` as today. A stat flagged `pool = true` also has a current value the engine tracks
  and saves (hit points are `stat.constitution`'s pool); run energy stays movement, not a stat.
- `content/data/containers.toml`: `[container.inventory]` (28 slots, stack only stackable items), `bank` (240, all
  stack), `equipment` and `implants` (named slots: `slots = ["head", "body", ...]`, an item def says which it fits).
  The engine keeps its transactional, audited moves; a container is a config of that one type.
- The player holds `stats: map<stat id, xp>` and `containers: map<container id, slots>`; protocol sends one generic
  `Stats` and one generic `Container { id, slots }` message. The client reads names and slot counts from the content
  library it already loads.
- Item and NPC defs gain free fields (`attack = 12`), read by scripts with `def(key).field` (needed by cut 4).
- Interim: Rust combat and skills (moved in cuts 4 and 5) look up stats by key through the registry, so nothing is
  hard-coded to an enum while they still exist.

## Steps (each its own commit, light checks per `docs/tech/commands.md`: nextest on the crate, Godot smokes where the client changes)
1. **Declare them.** Loader, schema, ids and `content-check` for `stats.toml` and `containers.toml`; `Content` exposes both
   registries. Tests first: load, duplicate and unknown key refused, ids stable, bad curve refused. No behaviour change.
2. **Free def fields** and the `def(key)` / `all(kind)` verbs. Tests: a script reads a field; an unknown field or key
   errors; typings generated.
3. **Stats.** `StatId` and a `Stats` table replace `Skill`; the protocol and save carry generic stats; callers move file
   by file with the compiler as the list; delete the enum last. Tests: the existing xp, skills, gather, make and
   combat tests keep passing unchanged in meaning. Client: skills panel and XP drops read stat names from defs.
   Godot smokes.
4. **Containers.** Generic `Container` config from defs; inventory, bank, equipment and implants become instances;
   `GearSlot` and `ImplantSlot` become slot names; one protocol message; client panels read the container id.
   Tests: bank, items, equipment, implants, conservation (no item created or lost) pass. Godot smokes.
5. **Hit points as a pool** on the flagged stat; `health` leaves the save as a loose field. Tests: combat and death.
6. **Saves reset.** Delete the migration chain and its tests, restart the schema at 1, delete old databases and fixtures.
   Update `docs/design/persistence.md` and `CLAUDE.md`.
7. **Scripts on the generics.** `level_of` and friends take stat keys; `has` and `exchange` take an optional container.
   The 12 scripts keep working. Typings regenerated.

## Risks
- The largest mechanical change so far (about 70 files). Mitigation: one step per commit, compiler-driven, no
  behaviour change, the world-digest scenario replays as the safety net.
- A generic container loses compile-time slot checks. Mitigation: `content-check` validates slot names against defs.
- Client panels are many; each changes in step 3 or 4 only enough to read generic data. Their redesign is the UI editor.

## Out of scope (to `backlog.md`)
Shop shelves and gravestones as containers (cut 6 and 7), equipment bonuses and abilities (scripts), run energy as a
pool, save compatibility.

## Checking
Tests first in steps 1 and 2. Steps 3 to 5 keep every existing test green. `cargo nextest run` per step (about 80 s),
`studio check --changed` and, for steps 3 and 4, `studio check --godot` once at the end of each.

## Log
- step 1 done (stats/containers declared); step 2 done (`data` tables and `def`/`all` verbs; tests first).
- step 3 done: `StatId`/`StatTable` (shared/src/stats.rs, built from stats.toml via `order`) replace `enum Skill`; recipes, gathers and abilities name a `stat` key; per-stat work data (`turn_beats`, `gather`, `make`, `verb`, `counted`) lives in the stat's `data`; protocol `Skills`→`Stats`; saves list every stat (no more diff against start). Rust still names the nine by constant until cuts 4 and 5.
- step 4 done: `shared::containers::Layout` (from containers.toml) replaces `GearSlot`, `ImplantSlot`, `INVENTORY_SLOTS`, `BANK_SLOTS`; items name `wear.slot` / `implant.slot` by slot name, checked against the container; the loader's wear rules read the slot's `shown` flag. Rust still names `main_hand` and `ammo` (combat, cut 4). **Not done, moved to cut 8:** one generic protocol container message and container-id panels: the four messages (inventory, worn, bank, implants) stay until the panels become data-described windows, which rebuilds them anyway.
- step 6 done (done before step 5): migration chain, its tests and the old fixtures deleted, schema restarts at 1, local rustbloom.db deleted (it was schema 16 and would be refused).
- step 5 done: the save holds `pools` (stat number, current value) instead of a `health` field; the engine still backs the one pool with `creature.health` and names it Constitution until combat is script (cut 4).
- step 7 done: `has` takes an optional container key and `exchange` a `container` (pack or bank); `fitted` is gone (`has(item, 1, 'container.implants')`); `level_of` took stat keys in step 3.
