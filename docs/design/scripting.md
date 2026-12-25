# Server scripting

The reference for the Luau layer: how scripts load, what starts them, what they may call and where they stop.
For the shipped files and how to add one, read `content/scripts/README.md`. Why it is built this way:
`tech/decisions/0032-engine-contract-and-scripting.md`, 0013 and 0014.

Code: `server/src/script/` (the VM: `mod.rs`, `prelude.luau`, `request.rs`, `reload.rs`; the API typings are `shared/src/content/typings.rs`, because the data editor writes them too), and in
`server/src/world/` what each verb does: `dialogue.rs` (conversations and player verbs), `runs.rs` (engine events),
`timers.rs`, `vars.rs`, `shelf.rs` (trades).

## The model

- A script file runs once, at load, and only **binds handlers**.
- The engine starts a handler when something happens. Each start is a coroutine.
- A verb (`say`, `has`, `hp.strike`...) does not touch the world. It **yields a request**; the engine checks it, carries
  it out and resumes the script with the answer. To the script it looks like an ordinary function call.
- The server has one VM, single-threaded. Dice come from the world's seeded generator, so replays repeat.
- Scripts exist only on the server. There are no client scripts.

## Kinds of handler

What a handler may call depends on how it was started. Calling a verb where it is not allowed ends the handler.

| Kind | Bound with | Runs for | May wait |
|---|---|---|---|
| Conversation | `on_npc`, `on_object` | a player | `say`, `options`, `wait_ticks` |
| Engine run | `on_event` (`attack`, `hit`, `deal`, `fell`, `eat`, `work`, `make`) | a player or a creature (the owner) | `wait_ticks` |
| NPC timer | `on_npc_timer` | one placed NPC | no |
| Trade | `on_event` (`buy`, `sell`) | the player asking | no |
| At once | `on_event` (`death`, `ability`) | the player it happened to | no |
| Interrupt | `on_event("interrupt", ...)` | the owner of what was stopped | no |
| Formula | `on_formula` | nobody; the engine wants a number | no |

| Verbs | Conversation | Player's run | Creature's run | Timer | Interrupt |
|---|---|---|---|---|---|
| `say`, `options` | yes | no | no | no | no |
| `wait_ticks`, `wait_until` | yes | yes | yes | no | no |
| Player verbs (messages, items, vars, XP, implants, `move_to`) | yes | yes | no | no | player's only |
| Creature verbs (`hp.*`, `combat_stat`, `random`, `chance`...) | yes | yes | yes | no | yes |
| `open_bank`, `open_shop` | yes | yes | no | no | player's only |
| `animate` | no | yes (shows in `work`/`make`) | does nothing | no | no |
| `relocate` | no | no | no | yes | no |

A trade, `death` or `ability` handler may call what an interrupt handler may for a player. `trade` works only in the first,
`drop_pack` and `bill` only in the second.

`def`, `all` and plain Luau work everywhere, including at load. Formulas may use only those.

## Events

### Picked options: `on_npc`, `on_object`

```lua
on_npc("npc.dockhand_mara", "Talk to", function(event) ... end)
on_object("object.ladder_down", "Climb-down", function(event) ... end)
```

The handler runs when the player has walked up to the thing and picked that option. The key must exist and list that
option in its data, or the load fails. `on_npc("*", option, run)` and `on_object("*", option, run)` answer that option
for every kind with no handler of its own.

When a player reaches a thing, the engine takes the first of these that applies: gathering work (`work:`), `Attack` on a
fighter, a station's Make window (the option a recipe names), an NPC handler, an object handler, then a canned
reply. `Bank`, `Trade` and `Departures` are ordinary handlers bound to `*` (`objects/bank.luau`, `shops/trade.luau`,
`objects/trams.luau`), so a thing with its own handler replaces them; a script cannot replace `Attack` on a fighter or a
recipe option.

### Engine events: `on_event(key, run)`

| Key | Raised when | Event type and fields |
|---|---|---|
| `attack:<npc>`, `attack:player`, `attack:*` | the attacker's attack is due and in reach, or a player's ability fires | `AttackEvent`: `actor`, `target`, `option`, `nth`, `key` |
| `hit:<npc>`, `hit:player`, `hit:*` | damage landed and the one hit is still standing | `HitEvent`: `target`, `source`, `amount`, `key` |
| `deal:player`, `deal:*` | a player's blow took hit points off, the felling blow included | `DealEvent`: `actor`, `target`, `amount`, `tick`, `key` |
| `fell:<npc>`, `fell:*` | a creature went down and its drops are a player's (not when guards did most of the work, nor when that player has left) | `FellEvent`: `actor` (the player), `target` (what fell), `key` |
| `eat:player`, `eat:*` | a player ate food (already taken, delay already set) | `EatEvent`: `actor`, `food` (its name), `heal`, `key` |
| `work:<object or npc>`, `work:*` | a player reached something with `data.gather` and picked its gathering option | `WorkEvent`: `actor`, `target`, `option`, `key` |
| `make:<object>`, `make:*` | a player asked for a recipe at a station | `MakeEvent`: `actor`, `target`, `recipe`, `amount`, `direct`, `key` |
| `death:player`, `death:*` | a player's hit points ran out; they are still where they fell | `DeathEvent`: `actor`, `key` |
| `ability:player`, `ability:*` | a player used an ability with a guard, a heal or a sure hit; its adrenaline, charge and waits are spent | `AbilityEvent`: `actor`, `option` (the ability's number, as in `attack`), `key` |
| `interrupt` | the engine stopped a waiting handler | `InterruptEvent`: `actor`, `reason`, `key` |
| `buy:<shop>`, `buy:*` | a player with a shop open asked to buy | `TradeEvent`: `actor`, `shop`, `keeper`, `item`, `amount`, `value`, `tradeable`, `stock`, `buy_back`, `key` |
| `sell:<shop>`, `sell:*` | a player with a shop open offered to sell | the same |

`on_event("npc:<npc>:<option>", ...)` and `on_event("object:<object>:<option>", ...)` are the long spelling of `on_npc`
and `on_object`.

- The exact key beats `*`. One key takes one handler; a second is a load error.
- `attack`: `nth` counts the attacker's attacks from 1. `option` is `""` for an ordinary attack, or the ability's number as text. The engine keeps the timer, reach and
  adrenaline, and **for an ordinary attack has already spent the shot**; for an ability the script calls `take_shot` per
  blow. A creature with no `attack` handler does not fight.
- `make`: `recipe` is a key for `def`. `amount` is `nil` for "all". `direct` means an ingredient was used on the station
  and the window is opening, so a refusal need not be spoken.
- `work`, `make` and `fell` keys name what is worked **at** or fell, not the player.
- `fell` comes after the `deal` of the same blow, and the player is saved after it. A second kill while it waits raises nothing, so do not wait in it.
- `key` is `kind:who` with the real name (`work:object.slag_heap`), even when a `*` handler runs.
- `deal` and `eat` are only ever raised for players, so `deal:npc.x` loads but never fires.

- `death` and `ability` run to the end at once and are never put off. After `death` the engine wakes the player at the nearest
  clinic with full hit points, and saves that together with everything the handler moved. With no handler nothing is lost.

**One run per owner and kind.** While an owner's `hit` run is waiting, further hits on it raise nothing: the new event is
dropped. `work` and `make` share one slot. So do not wait in a handler that must see every event, such as `deal`.

**Chains.** An event raised from inside a run (a `hit` handler that strikes back) starts after that run stops asking. A
chain stops after 4 links; `World::script_chain_dropped` counts the rest.

### Interrupt

One handler for the whole game. Branch on `event.key`, the key of what was stopped (`npc:npc.x:Talk to`,
`work:object.y`, `attack:npc.z`). No shipped script binds it.

| `reason` | Meaning | Ends |
|---|---|---|
| `closed` | the player closed the window | conversations |
| `moved` | walked off, teleported, rode or was moved | conversations, work |
| `started` | set off to do something else, or began a fight | conversations, work |
| `target_lost` | what was worked at, talked to or fought is gone, moved, or out of bounds (safe zone) | work, attack runs; conversations when `::reload maps` took it away |
| `stunned` | the attacker was stunned | attack runs |

`event.actor` is the owner, which for an attack run can be a creature. A handler that finished or failed is not
interrupted. A script reload and a logout do not run the handler.

### Buying and selling

The handler decides the price and what is refused; the engine does the trade. It has already checked that the request
matches what the player is looking at (a stale click raises nothing; a buy-back counter is told of any offer).
`amount` is `nil` for "all", `stock` is what the shelf holds or what the counter holds for this player, and `buy_back`
is above 0 at a counter. It runs to the end at once.

`trade(price, currency)` does what was asked at `price` each, as many as fit: goods and money change together or not at
all, saved and audited at once. It works once per event and returns what stopped it:

| Word | Meaning |
|---|---|
| `ok` | all that was asked |
| `stock` | the shelf has fewer |
| `money` | the player cannot pay for more |
| `room` | no room in the pack (buying, or for the pay) |
| `purse` | the pack can hold no more of the currency |
| `shelf` | the shelf cannot take it, or it is the currency itself |

The currency must be an item that stacks, or the handler ends with an error. A trade handler counts as a script run of
its tick: with the script time spent, the request is dropped and nothing changes.

With several, the last of `stock`, `money`, `room` wins when buying. `trade` is the commit: an error after it does not
undo it, an error before it changes nothing. With no handler bound, nothing is traded.

### NPC timers

```lua
on_npc_timer("npc.fishing_spot", "move", { 100, 300 }, function()
    relocate()
end)
```

Every placed NPC of that kind runs the handler every 100 to 300 beats (6 ticks each; at most 200,000), drawn from the
world's generator. An NPC kind may have several timers with different names. The handler gets no arguments, and
`relocate` is **the only verb it may call** (not even `random`). Timers are not saved.

`relocate()` moves the NPC to another of its listed places that no NPC is on and returns whether it went. Whoever was
working it stops.

### Formulas

Some numbers Rust needs immediately. `on_formula(name, fn)` binds a pure function: whole numbers in, one whole number
out. It cannot call a verb, and answers are cached by name and arguments, so it must not depend on anything else.

| Name | Arguments | Returns |
|---|---|---|
| `gather_chance` | low, high, level, needed level | percent |
| `burn_chance` | chance, stop level, level, needed level | percent |
| `combat_level` | attack, strength, defence, constitution, ranged | level |
| `hit_chance` | attack level, accuracy, defence level, armour | thousandths |
| `max_hit` | strength level, weapon damage | hit points |
| `buy_price`, `sell_price` | an item's value | Scrip for one |
| `implant_capacity` | Constitution level | the most implant load that fits |
| `style_bonus` | style, how far the weapon shoots, what is asked (0 Attack or Ranged, 1 Strength, 2 Defence, 3 beats faster, 4 tiles further) | what the style adds |
| `kill_credit` | damage somebody did, the creature's health, tiles from where it fell | 1 if the kill counts for them |
| `buy_back_price` | value, the counter's `buy_back` | Scrip for one |

The names are fixed in `FORMULAS` (`shared/src/content/typings.rs`); shipped scripts must bind all of them or a server test fails.
Scripts do not call formulas: they call the same plain function from `shared/`. `shared::combat` keeps client display
copies of `max_hit`, `combat_level` and the three prices, `shared::implant` one of `implant_capacity`; tests compare the prices
and the capacity.

## Event tables and handles

A handler takes one table. `actor`, `target` and `source` are **handles**: they name a thing and are never the thing.

| Handle of | Fields |
|---|---|
| A player or creature in an engine event, or `actor` anywhere | `id`, `kind` (`"player"` or `"npc"`), `name`, `x`, `y`, `level`; `def` for an NPC |
| The NPC `target` of `on_npc` | `id`, `kind`, `def`, `name` (no position) |
| A placed object | `id` = 0, `kind` = `"object"`, `def`, `name`, `x`, `y`, `level`, `rot`, `width`, `length` |

Positions are as they were when the handler started. `rot` is counter-clockwise quarter turns (0 faces north); `width`
and `length` are the tiles covered once turned.

A player who owns the run also has methods: `actor:message(text)`, `actor:has(item, count, container)`,
`actor:level_of(stat)`, `actor:var(key)`, `actor:set_var(key, value)`. (In a `hit` event the owner is `target`.) Each is
the plain verb of the same name.

## Verbs

Content is named by key (`item.plank`, `stat.fishing`, `var.crossing`). A bad key or argument ends the handler, and
`pcall` cannot catch it.

### Talking

| Call | Does |
|---|---|
| `say(text)` | Shows a line and waits for the player to continue |
| `options(a, b, ...)` | 1 to 5 choices; returns the picked number, from 1. A choice is text or `{ text = "...", locked = "why" }`: shown dim, cannot be picked, numbering unchanged |
| `message(text)` | A line in the Messages window; does not wait |

In `on_npc` the NPC speaks `say`; in `on_object` the lines are the player's own.

### Items

`container` is `container.inventory` (default), `container.bank`, `container.equipment` or `container.implants`.

| Call | Does |
|---|---|
| `has(item, count?, container?)` | Whether that container holds at least `count` (default 1) |
| `owns(item)` | Whether the player has one anywhere: pack, worn, bank, lost or in a death cache |
| `room(item)` | Whether the pack can take one more |
| `tool(item)` | Whether it is carried or worn |
| `exchange({ take = {[item]=n}, give = {[item]=n}, container = ... })` | All of it or nothing; returns whether it happened. Pack or bank only |
| `drop_pack(ticks)` | In `death`: leaves everything carried in a recovery cache where they fell; `false` if nothing was carried |
| `bill(amount, currency)` | In `death`: takes up to that much out of the bank; returns what it took |
| `fits(trade)` | Whether that `exchange` would succeed; changes nothing |

**Saving.** In a conversation an exchange is saved and audited at once. In a `work` or `make` run it is saved when the
run next waits or ends, so a turn is written together.

### Windows

| Call | Does |
|---|---|
| `open_bank()` | Shows the player's bank |
| `open_departures()` | Shows where the trams go from the board they stand by; `false` if there is none |
| `open_shop(shop?)` | Shows that shop, or the one kept by whoever is being talked to; `false` if there is none |

### Vars, stats and movement

| Call | Does |
|---|---|
| `var(key)`, `set_var(key, value)` | Read or write a character var; a changed value is saved at once. Int and bool vars keep their type |
| `level_of(stat)` | The player's level |
| `add_xp(stat, amount)` | 1 to 1,000,000 |
| `move_to(x, y, level)` | Stands the player there at once; `false` if blocked or unmapped |
| `enter_instance(key)`, `leave_instance()` | Into the group's own copy of a place: `"ok"`, `"full"` or `"shut"`; out by its door, `false` if in none (`maps.md`, "Instances") |
| `fit_implant(item)`, `remove_implant(item)` | Move between pack and implant slot; return whether it worked |
| `charge()`, `recharge()` | Implant charge (0 to 100); fill it (`false` if already full) |

### Creatures and fights

`target` is a handle or its `id`.

| Call | Does |
|---|---|
| `hp.get(target)`, `hp.max(target)` | Hit points; 0 if it is gone |
| `hp.heal(target, amount)` | Heals up to the maximum (amount at least 1); returns how much |
| `hp.strike(target, amount, kind?)` | The owner hits it. `"hit"` (default), `"miss"` or `"sure"`. Provokes, applies guards, pays XP, fells. Returns the damage |
| `combat_stat(target, name)` | `attack`, `strength`, `defence`, `accuracy`, `damage`, `armour`, `speed` (beats), `boost` (percent), `range` (0 is melee), `open` (1 while it reels) |
| `ability(option, name, index?)` | A number of the ability an attack's `option` names: `accuracy`, `hits`, `hit` (percent, needs `index`), `bleed_percent`, `bleed_beats`, `stun`, `guard_percent`, `guard_beats`, `heal` (percent), `sure` (beats). 0 if none |
| `afflict(target, "bleed", amount, beats)`, `afflict(target, "stun", beats)` | Leaves a bleed or stun |
| `take_shot(target)` | Fires one shot if the owner has a gun; `false` if it is empty, `true` for everyone else |
| `guard(percent, beats)` | The owner turns aside that share of what hits it |
| `sure(beats)` | The owner's next hit within that time cannot miss |
| `mark(target, beats, reach?)`, `on_mark(target)` | A wind-up: shows a mark on the target's tile, and `reach` tiles each way of it, and roots the owner; after `wait_ticks(beats * 6)`, whether the target is still on it. Strike on that same tick: the engine turns an aimed blow (`reach` 0) that is parried |
| `players_near(tiles)`, `players_marked()` | Ids of the players that near the owner, nearest first; of those under the blow it is winding up (ask before `on_mark`) |
| `go_for(target)` | The creature turns on that player; `false` if they are gone |
| `call_in(npc, count)` | So many appear beside the creature, only in a copy of an instance and at most 8 alive; returns how many |
| `noise(tiles)` | Creatures that start fights, that near the owner, come for them (`combat.md`); returns how many |
| `take_sure()` | Whether a cannot-miss hit was waiting; asking uses it up |

### Dice, data and the rest

| Call | Does |
|---|---|
| `random(n)`, `random(low, high)` | A whole number, 1 to `n` or `low` to `high`, within ±1,000,000 |
| `chance(permille)` | `random(1000) <= permille` |
| `animate("work")` | Shows the player working at the run's target until the run ends; closes the Make window |
| `exhaust(ticks)` | The placed object the run is at has nothing left to give, for anyone, for that long; `false` if it is not one. Clients draw its `<model>_spent.glb` |
| `exhausted()` | Whether what the run is at is picked clean |
| `relocate()` | Timers only, see above |
| `def(key)` | Read-only table for an item, NPC, object, recipe or stat: `key`, `name` (recipes have none) and the fields of its `data` table. Engine fields such as `value` are not in it |
| `all(kind)` | Every key of a kind in order: `all("item")` |
| `Stage.<quest>.<name>` | The named values of a quest's var, from `[quest.<quest>.stages]`. Quests without stages are not listed |

## Waiting

- `wait_ticks(n)`: 1 to 600 ticks (100 ms each). `wait_until(check)` calls `check()` once a tick and returns `true` when
  it does, or `false` after 600 ticks.
- A waiting script lives in memory only. A restart, or the end of its run, drops it where it stands.
- A player can leave at any `say`, `options` or `wait_ticks`, and nothing after it runs. **Do the exchange and set the
  var first, then say the line that announces them.**
- A local at the top of a file is shared by every player and forgotten at a restart. Anything that belongs to a player
  goes in a var.

## Limits and errors

| Limit | Value |
|---|---|
| Work between two verbs | 100,000 interrupts (roughly loop turns and calls) |
| Verbs before the script must wait or finish | 100 |
| Memory for all scripts | 32 MiB |
| One line, message or choice | 500 characters |
| Choices | 5 |

**Scripts per tick.** A tick resumes at most 500 scripts. After that, waiting conversations, runs and due timers are left for the next tick, an attack or ability is
tried again next tick, and the server logs `script_deferred`. The first run of any other new handler, and interrupts,
are never put off. It is a count, not a time, so it behaves the same on any machine.

**Errors.** A runtime error, a bad argument, a verb in the wrong place or a broken limit ends that handler: its window
closes or its run is dropped, and the server logs why. Everything else carries on. `pcall` cannot save a script that is
over budget. One gap: an engine run or interrupt that passes the 100-verb limit is dropped without a log line.

## Loading and the sandbox

- Files are `content/scripts/server/**/*.luau`, run in path order, each with its own globals.
- A file under `shared/` is a module: it runs only when required (`require("shared/name")` or
  `require("../shared/name")`), once, must return a table, and every caller gets that table read-only. Only `shared/`
  resolves; cycles are errors.
- Verbs cannot be called while loading.
- Gone from Luau: `os`, `io`, `loadstring`, `getfenv`, `setfenv`, `coroutine`, `collectgarbage`, `gcinfo`, `_G`,
  `math.random`, `math.randomseed`. `require` is the module one above.
- The load fails on a syntax or runtime error, an unknown binding, a duplicate binding, or a quoted `item.`, `npc.`,
  `object.`, `shop.` or `var.` key that does not exist (comments and modules included). `stat.` and `recipe.` keys are not
  scanned.
- A server with scripts that do not load does not start. `content-check` fails on them too.

## Reload on a dev server

With `--dev` the server rereads changed scripts within a second, or on `::reload`. The new set waits until no
conversation is open, then replaces the old one; engine runs (gathering, wind-ups) are dropped. A broken set leaves the
old one running and says so in the Messages window. NPC timers keep their time left, shortened if the new interval is
shorter. Edited definitions (`content/data`) and maps are taken up too, once their files have been left alone for a
second, or on `::reload data`, which the data editor sends when it saves (`data-editor.md`).

## Typings

`content/scripts/types/server.d.luau` is generated from `shared/src/content/typings.rs` and the content by
`cargo run -p content-check -- --write`. Do not edit it. It spells out item, NPC, object, stat and var keys, so
`luau-lsp` flags a misspelled one passed to most verbs. Files are checked in strict mode (`content/scripts/.luaurc`).

Exported types: `Actor` (`Player`), `Handle`, `Placed`, `Option`, `Event`, `ObjectEvent`, `AttackEvent`, `HitEvent`,
`DealEvent`, `FellEvent`, `EatEvent`, `WorkEvent`, `MakeEvent`, `TradeEvent`, `DeathEvent`, `AbilityEvent`, `InterruptEvent`, `Gather`, `Recipe`. `on_event` takes any function,
so annotate the event yourself. `def` returns `any` fields.

## Quest data

A quest's var and journal are data, `content/data/quests/<name>.toml` (`design/content.md`); the script decides what
happens.

- The var is a synced int. `[quest.<name>.stages]` names its values for `Stage.<name>`.
- `steps` say where to go for given values (optionally only `having` an item): the first that fits is shown, marked in
  the world and on the minimap, preferring a place on the player's level.
- `start` is the journal's line while the var is 0; `done` lists the rewards shown at each ending. The script grants them.

## Changing the API

A new verb needs: a row in `VERBS` (`script/mod.rs`), a function in `prelude.luau`, a line in `shared/src/content/typings.rs`, a `Request`
variant with its parsing in `request.rs`, and its effect in the world (`simple_request` in `dialogue.rs` for a player
verb, `entity_request` in `runs.rs` for a creature verb). A test compares the first four. Then regenerate the typings.
