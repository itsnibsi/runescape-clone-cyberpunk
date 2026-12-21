# Add a quest

A quest is a **var** (how far the player is), a **script** (what happens) and **journal text** (what the client shows).

`cargo run -q -p studio -- new quest lost_dog` writes `data/quests/lost_dog.toml` and `scripts/server/quests/lost_dog.luau`
(under `content/`), and `server/tests/scenarios/lost_dog_starts.toml`.

## Data (from `data/quests/mara_errand.toml`, shortened)
```toml
[quest.errand]
name = "Mara's count"
var = "var.mara_errand"
start = "Mara, on the square in Brakeman's Cross, is one short of something."
npc = "npc.dockhand_mara"          # wears the quest mark
[quest.errand.stages]
not_started = 0
asked = 1
done = 3
[[quest.errand.log]]             # journal lines
at = [1, 3]
text = "Mara counts forty-one crates: paid for, not collected."
[[quest.errand.steps]]
at = [1]
text = "Find Mara a plank"
places = [[18, 16, 0]]             # [x, y, level] for the map marker
[[quest.errand.done]]
at = [3]
rewards = ["10 Scrip"]             # text only: the script pays
[var.mara_errand]
type = "int"
sync = true                        # required
```
Also: `giver`, `region`, `difficulty`, `length`, `requires`; on a step, `having` (item carried) and `npc`.

## Script (same quest, shortened)
```lua
local Quest = require("../shared/quest")
local errand = Quest.bind("var.mara_errand")
errand.on_talk("npc.dockhand_mara", {
    [Stage.errand.not_started] = function()
        errand.set(Stage.errand.asked)
        say("Find me a plank.")
    end,
    [Stage.errand.asked] = function()
        if not exchange({ take = { ["item.plank"] = 1 }, give = { ["item.scrip"] = 10 } }) then
            say("A plank. Long, flat.")
            return
        end
        errand.set(Stage.errand.done)
    end,
}, function() say("Forty-one.") end)
```
`Stage.<quest name>.<stage>` comes from `[quest.<name>.stages]`. Items only this quest uses go in the quest's file.

## Check
```
cargo run -p content-check -- --write
cargo run -p content-check
cargo run -q -p studio -- test --scenarios errand_happy_path
cargo test -p server
```
Copy `server/tests/scenarios/errand_happy_path.toml` to test your own path. In game: `::var mara_errand 0` replays.

## Traps
- Change the var **before** the line that announces it: a player can walk away at any `say`.
- When stages are named, every value in `log`, `steps` and `done` needs a name. A `done` value has no step.
- `on_talk` takes the NPC's "Talk to" for itself. Two scripts cannot both have it.
