# 0032: The engine contract: generic primitives, rules in TOML and Luau

Status: accepted 2026-12-21 (step 2 of `docs/plans/2026-12-21-rework.md`). Supersedes the "what scripts own" list in
`docs/design/scripting.md`. Keeps ADR 0013 and the spirit of 0014. Compared with `../last-neon` (same stack, same model).

## Decision
**The engine knows primitives. Everything with a game word in it is data or a script.** Test: a new item, NPC, skill,
quest, shop, spell or boss must ship as TOML + Luau with no Rust change. When it cannot, add the missing verb, then ship
the content.

### 1. One script model (ADR 0013, kept)
A handler is a Luau coroutine. Every call yields a request; the world carries it out between ticks and resumes the
script with `(ok, reason, code)` (`reason` for people, `code` a stable name to branch on). Scripts hold no reference to
the world. One resume per script per tick; scripts run in id order; handlers of one event run in file order.
Both repos already work this way; nothing about it changes.

### 2. Events and bindings
Handlers bind to event keys; the engine owns the vocabulary. Resolution is exact, then category, then `*`.
| Key | Event table |
|---|---|
| `npc:<def or category>:<option>`, `object:...`, `ground_item:...` | `{ actor, target, option }` |
| `item:<item>:<kind>:<target def or category or *>` | `{ actor, item, target }` |
| `area:<id or category>:enter\|leave` | `{ actor, area }` |
| `login`, `logout`, `death` | `{ actor }` |
| `stat_up:<stat>` | `{ actor, stat, level }` |
| `hit:<def or category>` (taken) , `spawn:<def>` | `{ target, source, amount }`, `{ target }` |
| `interrupt` (the owner walked away, was hit, started something else) | `{ actor, reason }` |
Helpers `on_npc`, `on_object`, `on_item`, `on_area`, `on_event` are sugar over keys. Handlers take **one event table**;
entities in it are **handles** `{ id, kind, def, name }` with methods that mirror the verbs. Keys and every def key a
script quotes are audited at startup and by `content-check`, so an unbound or misspelt key fails loudly.

### 3. Time
`wait_ticks(n)` suspends the script; `wait_until(fn)` is built on it in the prelude. A waiting script has an **owner**
(a player or an NPC) and ends, running its `interrupt` handler if it has one, when the owner moves away, dies, logs out
or starts something new. Cap one wait chain at 600 ticks; longer behaviour uses a timer (ADR 0014) or vars.
**Scripts are never saved.** A restart drops every running script. What must survive lives in vars, containers and
entity state, which are saved. (Rule kept from today: set the var before the line that announces it.)

### 4. Generic state, declared in TOML
- **Stats** (`content/data/stats.toml`): id, curve, caps, whether it shows. Skills, hit points, run energy and prayer
  are stats. The engine stores and saves `(stat, xp)` and derives the level; it knows no skill by name.
- **Containers** (`containers.toml`): id, slot count, stacking rule, who may see it. Inventory, bank, equipment, a
  shop's shelf and a gravestone are containers. Moves between them are the engine's transactional, audited operation.
- **Defs** (items, NPCs, objects, recipes, shops, abilities, quests): typed engine fields (name, model, size, options,
  blocking) plus **free fields** a script reads with `def(key).field`. `attack = 12` on a sword is a free field.
- **Vars**: per-player `bool|int|string` as today, plus entity-scoped vars for NPCs and objects.

### 5. Verbs by group (the contract)
Control: `say`, `message`, `wait_ticks`, `wait_until`, `random`, `chance`. Entity: `tile`, `walk_to`, `teleport`,
`face`, `animate`, `spawn`, `despawn`, `overhead`. Container: `count`, `add`, `remove`, `exchange` (all or nothing),
`move`, `open`. Stat: `level`, `xp`, `add_xp`, `boost`, `hp.strike`, `hp.heal`. World: `object.spawn|remove|replace`,
`ground_item.spawn`, `effect`. UI: `dialogue.ask`, `options`, `window.open(id, data)`, `shop.open`. Data: `def`, `all`.
Adding a verb means: one Rust function, one prelude line, one row in this table. A test compares the table, the
prelude and the generated `server.d.luau`, so none can drift.

### 6. Rules move to the world as scripts
Combat formulas, the work loop (gather, make), banks, shops, equipment bonuses, abilities, death and trams become
`content/scripts/` modules reading defs. The engine keeps *busy until interrupted* only as `wait_ticks` plus
`interrupt`. Moves follow `docs/tech/rework-audit.md`; each deletes its Rust in the same commit.

### 7. Safety and speed
Sandboxed Luau, no `os`, `io`, `math.random`; 100,000 interrupts per resume, 100 requests per wait, 32 MiB, 500
characters per line (today's limits). New: a per-tick script budget (500 resumes; it was 4 ms of wall clock until 2026-12-22,
which let a busy machine change what a seeded tick did; a tick over it defers the
remaining resumes to the next tick and logs `script_deferred`) and a visible profile per script in `::trace`.
Hot reload of scripts between ticks as today; **defs reload too** (needed for the data editor), also between ticks, with
a content-check pass first and the old defs kept when it fails.

### 8. Client
No client scripting. Windows are data-described (UI editor, plan piece 4); a script opens one with `window.open` and
the server sends the data it shows. Client code cannot change authoritative state.

## Why not last-neon's endless coroutines for ambient behaviour
Its `while true do wait_ticks(n)` loops keep state inside Luau where the world digest and a reload cannot see it
(our ADR 0014). Timers stay for ambient behaviour; waits are for short sequences.

## Costs
- Per-verb round trips through the world are slower than inline Rust; the per-tick budget and the thin slice measure it.
- Free-form def fields lose compile-time checks; `content-check` takes optional per-kind field schemas to get them back.
- Rebuilding combat, gathering and banks as scripts is the bulk of the work (step 4), and their Rust tests become
  scenario tests of the scripts.

## Acceptance (step 4)
A second resource, NPC, shop and enemy are added with no Rust change; `studio check` is green; the tick stays under
50 ms with the scripts on.
