# Server scripting

> Being replaced: the engine contract is `tech/decisions/0032-engine-contract-and-scripting.md` (2026-12-21); this page is rewritten when step 4 of `plans/2026-12-21-rework.md` lands.

Behaviour that data cannot express. Code: `server/src/script/` (the VM), `server/src/world/dialogue.rs` (what scripts
may do), `server/src/world/vars.rs`. Why it works this way: ADR 0013.

## Writing a script
Files are `content/scripts/server/**/*.luau`. Each registers handlers while loading; a handler runs when a player
reaches the NPC and picks that option, and replaces the built-in reply.

Folders are by kind: `quests/`, `npcs/`, `objects/`, `skills/`, and `shared/`. A file in `shared/` is a module, not a
script: it runs only when another file calls `require("shared/name")` (or `require("../shared/name")` from a subfolder, which is how `luau-lsp` reads it), once, and must return a table. `shared/quest.luau` is the quest helper: `Quest.bind(var)` gives `get`, `set`, `advance(from, to)` and `on_talk(npc, handlers_by_stage, fallback)`; use it with `Stage.<quest>.<name>`. Every caller gets
the same read-only table. Modules cannot require themselves in a loop, and nothing outside `shared/` resolves, so
`require` cannot reach the disk.

```lua
on_npc("npc.dockhand_mara", "Talk to", function(event)
    say("Forty-one. It was forty-one yesterday.")
    if options("Forty-one what?", "I'll leave you to it.") == 1 then
        say("Crates. Paid for. Not collected.")
    end
end)
```

| Call | Does |
|---|---|
| `say(text)` | The NPC says a line; waits for the player to read on |
| `options(a, b, ...)` | Offers 1 to 5 choices; waits, then returns the number picked, from 1. A choice may be `{ text = "...", locked = "Needs Smithing 20" }`: it is shown dim with the reason and cannot be picked; the numbering does not change |
| `def(key)` | A read-only table for an item, NPC, object or stat: `key`, `name` and every field of its `[<key>.data]` table (whole numbers, flags, text, lists, tables). `def("item.sword").attack`. An unknown key ends the script |
| `all(kind)` | The keys of one kind in order: `all("item")` |
| `wait_until(check)` | Looks at `check()` once a tick (it waits one tick between looks) until it is true; returns false after 600 ticks. Built on `wait_ticks` |
| `on_event(key, run)` | Binds a handler to an event key: `npc:<npc>:<option>`, `object:<object>:<option>` or `interrupt`. `on_npc` and `on_object` are the same call spelled out; `on_npc("*", option, run)` and `on_object("*", ...)` take that option of any kind of thing that has no handler of its own. `work:<key>` takes `object.` and `npc.` keys, `make:<key>` `object.` keys. An unknown key, def or option fails the file at load |
| `wait_ticks(n)` | Pauses the script for `n` ticks (a whole number, 1 to 600), then goes on. Closing the window, walking away or being moved ends the script during the pause, like any other. Nothing is saved: a restart drops it |
| `animate("work")` | In a `work` or `make` run (it also closes the Make window): shows the player working at the run's target (the `Working` message) until the run ends |
| `room(item)`, `tool(item)` | Whether the pack can take one more of the item; whether it is carried or worn |
| `fits(trade)` | Whether `exchange(trade)` would go through; nothing changes |
| `message(text)` | A line in the Messages window, from the game |
| `has(item, count, container)` | Whether that container holds that many (`count` defaults to 1, `container` to `container.inventory`; the bank, equipment and implants answer too) |
| `exchange({ take = { [item] = n }, give = { [item] = n }, container = key })` | All of it or nothing in the pack (or `container.bank`); returns which. Saved and audited at once; in a `work` or `make` run, when the run next waits or ends, so a turn's items, XP and vars are saved together |
| `var(key)`, `set_var(key, value)` | Read and write a character's var (the `[var.*]` tables (`data/core/vars.toml`, or the quest's own file in `data/quests/`)); saved at once |
| `fit_implant(item)`, `remove_implant(item)` | Move one between the inventory and its implant slot; return whether they could. Saved and audited at once |
| `charge()`, `recharge()` | The implant charge (0-100); fill it (false if full). Whether something is fitted: `has(item, 1, "container.implants")` |
| `level_of(stat)` | The character's level in a stat (`"stat.salvaging"`), for skill checks |

A handler takes **one event table**: `{ actor, target, option, key }`. `actor` and `target` are **handles**, which name a
thing and are never the thing: `{ id, kind, def, name }`. The actor (`kind = "player"`) also holds `x`, `y` and `level`
where the player stands when the handler starts, and methods that act on that player: `actor:message(text)`,
`actor:has(item, count, container)`, `actor:level_of(stat)`, `actor:var(key)`, `actor:set_var(key, value)`. The target of
an NPC option is the NPC's handle (`id` is its entity id, `def` its key). Resolution is by exact key; categories and `*`
wait for defs to have categories.

## Interrupt
`on_event("interrupt", function(event) ... end)` runs once when the world ends a script that was waiting on its owner (a
conversation or a `wait_ticks`). `event` is `{ actor, reason, key }`: `reason` is `moved` (walked away, teleported,
knocked out), `target_lost` (what was worked at has gone or moved on), `started` (set off to do something else) or `closed` (closed the window); `key` is the event key of the
script that was ended. The handler runs at the start of the next tick and may use any call that answers at once
(`message`, `has`, `exchange`, `var`, `set_var`...), but not `say`, `options` or `wait_ticks`: it ends there. A script
that finished is not interrupted, a reload ends conversations without it, and a logout does not run it (the player is
gone). There is one handler for the whole game; branch on `event.key`.

## Engine events and creatures (swing, hit, work)
The engine raises events of its own, bound with `on_event`:

| Key | Raised when | Event table |
|---|---|---|
| `swing:<npc>`, `swing:player`, `swing:*` | an attacker's swing timer is up and it can reach its target | `{ actor, target, option, key }` (`option` is empty for an ordinary swing, an ability's number as text for an ability) |
| `hit:<npc>`, `hit:player`, `hit:*` | damage landed and the one hit is still standing (a killing blow raises none) | `{ target, source, amount, key }` |
| `deal:player`, `deal:*` | a player's blow took hit points off, felling blow included | `{ actor, target, amount, tick, key }` |
| `eat:player` | a player ate food (the engine has taken it and set the delay) | `{ actor, food, heal, key }` |
| `make:<object key>`, `make:*` | a player asked for something to be made at a station; the run is a work run, ended by the same things | `{ actor, target, recipe, amount, direct, key }` (`recipe` is the recipe's key, for `def`; `amount` is nil for all there is; `direct` means an ingredient was used on the station and the window is about to open, so a refusal is not spoken) |
| `work:<object or npc key>`, `work:*` | a player reached something with a work option (`Salvage`, `Fish`) and a handler is bound; the key names what is worked at, not who works | `{ actor, target, option, key }` (`target` is the object's handle with its place, or the creature's) |

The exact key beats `*`. A creature with a `swing` handler swings through it: the engine still keeps the timer
(`next_swing`, from the weapon or the NPC's `speed`), the reach test, the ammunition and the adrenaline; the handler
decides the blow. With no handler a creature does not swing: the rules of a fight are scripts (`combat/swing.luau` binds `swing:*` for everyone; a creature with its own way of fighting binds `swing:<npc key>`, which wins).

A handler is a **run** owned by the creature: it may `wait_ticks` (a wind-up, then the blow), and while it waits that
creature starts no second swing. A run ends, running the `interrupt` handler with `reason` `stunned` or
`target_lost` (the owner turned away, lost its target or entered a safe zone), when its owner is stunned or loses its
target; if its owner is gone (fell, left) it just ends. In a creature's run `message`, `has`, `var` and the other
player verbs fail the script, since there is no player; a player's own run may use them. Runs raised by a run (a `hit`
handler that strikes back) start once the raising run has finished asking, and a chain of them stops after 4 links
(counted in `chain_dropped`, not an error). Replacing the scripts drops every run.

| Call | Does |
|---|---|
| `hp.get(target)`, `hp.max(target)` | Hit points now and at most of a creature (a handle or its `id`); 0 if it is not there |
| `hp.strike(target, amount, kind)` | The owner hits `target` for `amount` (0 to 1,000,000). `kind` is `"hit"` (default), `"miss"` (nothing lands, shown as a miss) or `"sure"`. It counts as fighting, the target turns on the owner if it was free, a guard takes its share off, XP is paid and a fall follows. Returns the damage dealt (0 if the target is gone) |
| `combat_stat(target, name)` | One of the numbers a swing is made of for a creature: `attack`, `strength`, `defence` (levels; a gun's wielder uses Ranged for the first two), `accuracy`, `damage`, `armour` (what gear or its kind adds), `speed` (beats), `boost` (percent on the chance to hit), `range` (0 fights hand to hand). 0 for anything that is not a fighter |
| `take_sure()` | True once if the owner had a hit that cannot miss waiting (an ability sets it); asking uses it up |
| `take_shot(target)` | Fires one shot at the target if the owner is a player with a gun: ammunition taken, shot shown. False when the gun is empty, true for everyone else |
| `ability(option, name, index?)` | A number of the ability a swing's `option` names (its number as text): `accuracy`, `hits`, `hit` (percent of the largest hit of swing `index`, from 1), `bleed_percent`, `bleed_beats`, `stun`. 0 if none |
| `afflict(target, "bleed", amount, beats)`, `afflict(target, "stun", beats)` | Leave a bleed (hit points to come out over the beats) or a stun on the target |
| `hp.heal(target, amount)` | Gives back up to `amount`, never above the maximum; returns how much came back |
| `random(n)`, `random(low, high)` | A whole number from the world's seeded generator (1 to `n`, or `low` to `high`; each within 1,000,000), so a replay rolls the same |
| `chance(permille)` | `random(1000) <= permille` |
| `add_xp(stat, amount)` | Gives the player who owns the run (or conversation) experience; amount 1 to 1,000,000 |

These verbs also work in conversations and timers (`hp.*` and `random`; `add_xp` needs a player).

## Formulas (the engine asks, a script answers)
Some answers Rust needs at once, not by event: who is dangerous enough to wake an aggressive creature, what a clinic
charges. A **formula** is a pure function the engine names (`FORMULAS` in `server/src/script/mod.rs`) and a script
binds while loading: `on_formula("combat_level", Combat.combat_level)`. It takes whole numbers and returns one; it
may not wait, ask or roll (`random`, `message` and the rest are verbs, and a verb in a formula ends it); it runs in a
coroutine of its own under the usual budget, and the engine remembers the answer for the same arguments. Today:
`combat_level(attack, strength, defence, constitution, ranged)`, `hit_chance(attack, accuracy, defence, armour)` (in
thousandths) and `max_hit(strength, damage)`; `sim` asks the last two. Shipped scripts bind every one (a server test
checks); the client has display copies of `max_hit` and `combat_level` in `shared::combat` and a test that they agree.

## Budget
Resumes of scripts (conversation steps, timers and runs) share **4 ms of wall-clock time per tick**. Past that, the rest wait
for the next tick, in the same order, and the server logs `script_deferred` with how many. One resume always runs, so a
tick can only be slowed by one script (itself capped at 100,000 interrupts). Player-started handlers run at once and are
not counted against it, only their later steps.

## Objects
```lua
on_object("object.ladder_down", "Climb-down", function(event)
    local object = event.target
    if move_to(object.x, object.y - 1, object.level - 1) then
        message("You climb down into the dark.")
    end
end)
```

| Call | Does |
|---|---|
| `on_object(object, option, run)` | Answers that option of every placed object of that kind, once the player has reached it |
| `move_to(x, y, level)` | Stands the player on that tile at once, on any level; false (and nothing moves) if it is blocked or not mapped. Ends any walk or work, like `::tele` |

The target (`event.target`) of an object option is a handle with `id` 0 and also holds the placed object's anchor `x`, `y` and `level`, its quarter turns `rot` (counter-clockwise; unturned it
faces north), and the `width` and `length` it covers once turned. `say` and `options` in an object's handler are the
player's own lines. Ladders, hatches, manholes and stairs are all in `objects/climbing.luau`: a new one needs placing
only (`docs/design/maps.md`).

## Rules
- **Set vars before the line that announces them.** The player can walk away at any `say` or `options`, and the script
  is then dropped where it is.
- A variable declared at the top of a file is shared by every player and forgotten at a restart. Anything that belongs to
  a player goes in a var.
- Files do not see each other's globals.
- Absent: `os`, `io`, `require`, `loadstring`, `getfenv`, `setfenv`, `coroutine`, `collectgarbage`, `gcinfo`, `_G`,
  `math.random`, `math.randomseed`.

## Limits
- 100,000 interrupts (roughly loop turns and calls) between one request and the next.
- 100 requests before the script must wait for the player.
- 32 MiB for all scripts together.
- 500 characters in one line, message or choice.
- Past any of these, or on an error, that conversation ends and the server logs why. Everything else carries on.

## Checking
- The server will not start, and `content-check` fails, on a script that does not load, registers an unknown NPC or
  option, registers one twice, or quotes an `item.`, `npc.` or `var.` key that does not exist.
- `content/scripts/types/server.d.luau` is generated by `content-check --write`. With it `luau-lsp` (CI, and any editor
  using it: add the file as a definitions file) catches wrong calls, wrong var types and misspelled keys passed to
  functions. It does not check keys inside `exchange` tables; the loader does.
- A dev server rereads changed scripts within a second, or on `::reload`. New scripts wait until no conversation is open, then swap in (`World::script_revision` counts swaps); a later reload replaces one still waiting. A broken file leaves
  the old scripts running and says so in the Messages window. Content (`data/`) still needs a restart.

## NPC timers
A script can give a kind of NPC timers that run by themselves (ADR 0014):

```lua
on_npc_timer("npc.fishing_spot", "move", { 100, 300 }, function()
    relocate()
end)
```

| Call | Does |
|---|---|
| `on_npc_timer(npc, name, { shortest, longest }, run)` | Each NPC of that kind runs `run` every shortest-to-longest beats, drawn from the world's generator. An NPC may have several timers, each with its own name and pace |
| `relocate()` | Moves this NPC to another of its places that nobody is on; returns whether it went. Only for something in the water so far |

- The handler has no player: `say`, `options`, `exchange` and vars end that run, and so does `relocate` in a conversation.
- The timer is set again before the handler runs, so a failed run costs only that run. Limits are per run.
- Time left is the world's, not the script's: a reload keeps it, or shortens it to a new shorter interval; a timer taken out stops.
- Nothing is saved. After a restart every timer starts afresh.

## Direction: what scripts own (the user's call, 2026-12-09)
Content logic lives in scripts, as in RuneScape; the engine keeps primitives. Built in: the tick, pathing, collision,
item transactions, XP maths, persistence, the protocol, the work loop ("busy until interrupted"). Scripts: skills,
combat behaviour, quests, doors, ladders, NPC AI, interfaces, puzzles, minigames, area effects and world events.

- **Why:** numbers such as tool, level and chance must be tunable live. Data (TOML) needs a restart; scripts reload.
- **Gathering and making, the first conversion.** A script declares each source with a table the engine can read, so
  the unlock messages and skills window still work, and `content-check` still checks its keys:

  ```lua
  gather("npc.eel_run", {
      stat = "stat.fishing", level = 5, xp = 22, item = "item.raw_eel",
      tool = "item.eel_trap", chance = { 45, 85 },
      -- optional: replaces the default turn, for depletion, random events, a rare catch
      turn = function(player) ... end,
  })
  ```

  The engine keeps the loop and the audited item change; a script may take over the turn with calls like `roll`, `give`,
  `xp`, `level_of`, `has_tool` and `stop`. Recipes follow the same way.
- **First needs** (combat brings both): events that act on a player, and a seeded `random`.
- **Order:** combat part 1 builds those hooks, then gathering moves over as the proof, then recipes, then the rest of
  the list under "Server scripting to come" in `docs/backlog.md`.
- Data stays for what exists and is looked up by key: items, NPC and object definitions, shops, var declarations.
  Whether shop stock and drop tables move to scripts is open.
- Hot reload of content data is separate and still wanted (`docs/backlog.md`).

## Not yet
`wait_ticks`, `walk_to`, handlers for items and areas, world timers, varbits, client-side scripts. Each arrives with
the first content that needs it.

## Intended
From the project brief: what the game is meant to be. The rest of this file describes what exists.

### Scripting
Two script domains share one language and similar API conventions:

**Server scripts** (`content/scripts/server/**/*.luau`): quests, dialogue, NPC behavior hooks, item and object
interactions ("Search crate", "Use wrench on generator"), skill actions, area triggers, timers and events.

**Client scripts** (`content/scripts/client/**/*.luau`): interface logic (window behavior, tooltips, dynamic
labels, ability bar rendering rules), cutscene and camera sequences, client-side cosmetic effects. Client
scripts **cannot** change authoritative state. They can only read synced vars and send intents.

#### Requirements
- **Sandboxed.** No filesystem, OS or network access. Only the APIs we expose.
- **Budgeted.** Each script invocation has an instruction or time budget, enforced with Luau interrupts. When
  a script exceeds it, that script is killed and logged; the server keeps running.
- **Suspendable.** Quest and dialogue scripts use coroutines: `say(npc, "...")`, `local choice = options(...)`,
  `wait_ticks(3)` and `walk_to(tile)` suspend until the player responds or the ticks pass.
- **Typed.** Generate `.d.luau` type definition files for both APIs from Rust so `luau-lsp` type-checks content.
  Run type-checking in CI.
- **Hot reload in dev builds.** File change → recompile → swap handlers. Never in production.
- **Vars, RS varp/varbit-style.** Persistent per-player variables (quest progress, toggles, unlocks) and
  bit-packed sub-vars. Variables are declared in data files with a name, type, default, and whether they sync
  to the client. Client scripts read synced vars to drive the interface.

#### Data vs. script
- **Aim:** most game content scriptable over time, with core systems built in (`docs/backlog.md`).
- **Data** (TOML, validated by Rust structs + a `content-check` CLI): items, NPCs, objects, drop tables, shops,
  skill recipes, abilities, equipment stats, implants, var declarations, regions, music zones.
- **Scripts:** behavior that cannot be expressed as data.
- Content refers to things by **stable string keys** (`item.scrap_steel`, `npc.dockhand_mara`). Numeric IDs are
  generated and stored in a lock file so saves and protocol IDs stay stable.

## Quest markers
`content/data/quests/<name>.toml` says where each quest wants the player next: for values of its var (which must have
`sync = true`), optionally only while an item is carried, a few words and one or more `[x, y, level]` places. A quest's `start`
line tells the journal where to take it up while its var is 0; any other value with no step reads as complete. The client
marks the first place on the player's level (list the ladder or stairs that lead to the goal after the goal itself),
else the first, in the world and on the minimap. The first step that fits wins. This is presentation only: the script
still decides what happens.
