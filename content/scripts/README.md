# Content scripts

The game's rules, in Luau. This page says where things are and how to add to them. Every verb, event and limit is in
`docs/design/scripting.md`.

## Layout

| Path | What it is |
|---|---|
| `server/` | Everything the server loads |
| `server/shared/` | Modules. They run only when required and bind nothing by themselves |
| `types/server.d.luau` | Generated typings. Do not edit |
| `.luaurc` | Strict type checking |

The folders under `server/` are only for people: the loader runs every `.luau` outside `shared/`, in path order.

## Files

| File | What it does |
|---|---|
| `combat/attack.luau` | `attack:*`: every ordinary blow and ability, through `shared/combat` |
| `combat/xp.luau` | `deal:player`: XP by combat style (Ranged for guns) plus Constitution |
| `combat/eat.luau` | `eat:player`: heals and says so |
| `combat/formulas.luau` | Binds `combat_level`, `hit_chance`, `max_hit` |
| `skills/gather.luau` | `work:*`: the whole gathering loop, from a source's `data.gather` and the stat's lines |
| `skills/make.luau` | `make:*`: the whole making loop, from the recipe's `data` |
| `skills/chances.luau` | Binds `gather_chance`, `burn_chance` |
| `skills/fishing_spots.luau` | Timers that move the fishing spots |
| `quests/crossing.luau` | The level crossing: Marjorie (`npc.acres_chair`) and the filing cabinet |
| `quests/mara_errand.luau` | Mara's errand (`quest.errand`) |
| `quests/model_home.luau` | The model home: Gus and the Hostess |
| `quests/foreman_odum.luau` | Repeatable jobs at the cokeworks |
| `npcs/lask.luau` | Dr. Lask: sells, fits, charges and removes the grip brace |
| `objects/climbing.luau` | Ladders, manhole, stairs |
| `objects/street_tech.luau` | Terminals, vending machines, ad screens (what they say depends on `x`) |
| `objects/city.luau` | The City's terminal and vending machine |
| `objects/bank.luau` | `"Bank"` on any NPC or object: opens the bank |
| `shops/trade.luau` | `"Trade"`, `buy:*` and `sell:*`: every shop, its money, prices and refusals |
| `shared/combat.luau` | Fight maths, one blow, abilities, XP shares, combat level |
| `shared/chances.luau` | Gather and burn percentages |
| `shared/words.luau` | "scrap_steel" to "scrap steel", "an eel" |
| `shared/quest.luau` | `Quest.bind(var)` |
| `shared/prices.luau` | What shops ask and pay; the client's copy is `shared/src/shop.rs` |

## How the pieces call each other

```
engine ── picked option ──> quests/  npcs/  objects/
       ── attack ──────────> combat/attack ──> shared/combat ── hp.strike
       <── hp.strike raises deal and hit
       ── deal ───────────> combat/xp ──> shared/combat
       ── eat ────────────> combat/eat
       ── work, make ─────> skills/gather, skills/make ──> shared/chances, shared/words
       ── NPC timer ──────> skills/fishing_spots
       ── buy, sell ──────> shops/trade ──> shared/prices ── trade
       ── formula ────────> shared/combat, shared/chances (bound in formulas.luau, chances.luau)
```

Files never see each other's globals. To share code, put it in `shared/`, return a table, and
`local X = require("../shared/x")`. Handlers talk to each other only through the world: vars, items, events.

## Adding things

Every key a script names must exist in `content/data`, and an option must be listed on the thing, or the server will not
start.

### Something that needs no script

- **A gathering source:** give the object or NPC `data.gather = { stat, level, xp, item, tool?, chance = { low, high } }`
  and the stat's gathering option (`Salvage`, `Fish`). `gather.luau` does the rest.
- **A recipe:** add `[recipe.<name>.data]` with `stat`, `level`, `xp`, `station`, `inputs`, `output`, and optionally
  `count` and `burns`. `make.luau` does the rest.
- **A ladder or stair:** place `object.ladder_up`, `ladder_down`, `manhole`, `stairs_up` or `stairs_down`
  (`docs/design/maps.md`).

- **A shop:** add `[shop.<name>]` with its `stock` to `content/data/shops.toml`, and give an NPC `shop` and the `Trade`
  option (`docs/guides/shop.md`). One with rules of its own binds `buy:shop.<name>` or `sell:shop.<name>`.
  What a shop refuses (untradeable things, the money, anything worth nothing) and what it charges are checked only in
  `shops/trade.luau`: the engine does what `trade` asks, so a shop with its own `buy:` or `sell:` handler must check them.
- **A bank booth or clerk:** give the object or NPC the `Bank` option.

### A line or choice on an NPC or object

In `server/npcs/` or `server/objects/`:

```lua
--!strict
on_npc("npc.shopkeeper_bel", "Talk to", function(event: Event)
    say("Buying or looking?")
    if options("Buying.", "Looking.") == 1 then
        message("Bel points at the stall.")
    end
end)
```

One handler per key and option across all files.

### A quest

1. `cargo run -q -p studio -- new quest <name>` writes `content/data/quests/<name>.toml`,
   `server/quests/<name>.luau` (comments only) and a starting scenario.
2. Name the var's values under `[quest.<name>.stages]` (every value the log, steps and endings use), then `cargo run -p content-check -- --write`.
3. Write the script:

```lua
--!strict
local Quest = require("../shared/quest")
local quest = Quest.bind("var.lost_dog")

local function offer()
    say("Have you seen a dog?")
    if options("I'll look.", "No.") == 1 then
        quest.set(Stage.lost_dog.asked) -- before the next line: the player may walk off
        say("Good.")
    end
end

quest.on_talk("npc.dockhand_mara", { [Stage.lost_dog.not_started] = offer }, function()
    say("Still looking?")
end)
```

(Illustration only: Mara's "Talk to" is already taken by her errand.) `on_talk` picks the handler by the var's value;
`advance(from, to)` moves it only from `from`. Plain `on_npc` with `var`/`set_var` works as well.

Take and give in **one** `exchange`, then set the var, then speak:

```lua
if not exchange({ take = { ["item.plank"] = 1 }, give = { ["item.scrip"] = 10 } }) then
    say("Come back with a plank and a free slot.")
    return
end
```

### A creature that fights its own way

Bind `on_event("attack:npc.<key>", function(e: AttackEvent) ... end)`; it wins over `attack:*`. Use `wait_ticks` for a
wind-up and `Combat.blow(e.actor, e.target, power, bonus)` to strike.

### A timer

`on_npc_timer("npc.<key>", "<name>", { shortest, longest }, run)` in beats. The handler may only call `relocate()`.

### A new rule with a number the engine asks for, a verb or an event

These need Rust: see "Formulas" and "Changing the API" in `docs/design/scripting.md`.

## Checking

| Check | Command (repo root) |
|---|---|
| Scripts load, keys and typings are current | `cargo run -p content-check` (`-- --write` regenerates) |
| Types | `luau-lsp analyze --definitions=@server=content/scripts/types/server.d.luau content/scripts/server` |
| Format | `stylua --check content/scripts/server` (drop `--check` to fix) |
| Behaviour | `cargo test -p server <name>`; `cargo run -q -p studio -- test --scenarios` |
| All of the above that your diff touches | `cargo run -q -p studio -- check --changed` |

`studio check` skips StyLua and `luau-lsp` if they are not installed; CI runs both. Script API tests are in
`server/src/script/tests.rs`; what verbs do in the world is tested in `server/src/world/*_tests.rs`; player-level
scenarios are in `server/tests/scenarios/`.

In a `--dev` server, saved scripts reload within a second (or `::reload`) once no conversation is open. `::var <name>
[value]`, `::item <name> [count]` and `::tele` help you reach the line you are testing.
