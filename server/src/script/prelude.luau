-- The script API. Every call hands a request to the world and waits for its answer.
local yield = coroutine.yield

function say(text)
    yield("say", text)
end

function options(...)
    return yield("options", ...)
end

-- Pause this script for that many ticks (1 to 600). The owner walking away or closing the window ends it.
function wait_ticks(ticks)
    yield("wait_ticks", ticks)
end

-- Pause until `check()` is true, looking once a tick; false after 600 ticks (the cap of one wait chain).
function wait_until(check)
    for _ = 1, 600 do
        if check() then
            return true
        end
        wait_ticks(1)
    end
    return false
end

-- A whole number from the world's seeded generator: `random(6)` is 1 to 6, `random(-2, 3)` is -2 to 3.
function random(low, high)
    if high == nil then
        low, high = 1, low
    end
    return yield("random", low, high)
end

-- True with a chance of `permille` in a thousand.
function chance(permille)
    return random(1000) <= permille
end

function message(text)
    yield("message", text)
end

function has(item, count, container)
    return yield("has", item, count or 1, container)
end

-- Whether the pack can take one more of `item`.
function room(item)
    return yield("room", item)
end

-- Whether `exchange(trade)` would go through; nothing changes.
function fits(trade)
    return yield("fits", trade)
end

-- Whether `item` is carried or worn: what a task needs in hand.
function tool(item)
    return yield("tool", item)
end

-- Show the player at work on the target of this run ("work"), until the run ends.
function animate(kind)
    yield("animate", kind)
end

-- The placed object this run is at has nothing left to give anyone for this many ticks.
function exhaust(ticks)
    return yield("exhaust", ticks)
end

-- Whether what this run is at has been picked clean, by anyone.
function exhausted()
    return yield("exhausted")
end

function exchange(trade)
    return yield("exchange", trade)
end

-- In a `buy:` or `sell:` handler: do what the player asked at `price` each, in `currency`, as many as fit, all of one
-- step or nothing. Once per handler. Says what stopped it: "ok", "stock" (the shelf has fewer), "money" (cannot pay),
-- "room" (no room in the pack), "purse" (the pack can hold no more money) or "shelf" (the shop cannot take it).
function trade(price, currency)
    return yield("trade", price, currency)
end

-- In a `death:` handler: leave everything carried in a recovery cache where they fell, for `ticks` in the world. False if
-- nothing was carried; an earlier cache then stays as it is.
function drop_pack(ticks)
    return yield("drop_pack", ticks)
end

-- In a `death:` handler: take up to `amount` of `currency` out of the bank. Returns how much there was to take.
function bill(amount, currency)
    return yield("bill", amount, currency)
end

function open_bank()
    yield("open_bank")
end

-- Open `shop`'s window, or that of whoever is being talked to. False if there is none.
function open_shop(shop)
    return yield("open_shop", shop)
end

-- Open the Exchange, where offers are left. False if this server has none.
function open_exchange()
    return yield("open_exchange")
end

-- Show where the trams go from the board the player stands by. False if there is no board.
function open_departures()
    return yield("open_departures")
end

function var(key)
    return yield("var", key)
end

function set_var(key, value)
    yield("set_var", key, value)
end

function level_of(stat)
    return yield("level_of", stat)
end

function add_xp(stat, amount)
    yield("add_xp", stat, amount)
end

-- Verbs on creatures take a handle from an event, or an entity id.
local function entity(value)
    if type(value) == "table" then
        return value.id
    end
    return value
end

hp = {}

function hp.get(target)
    return yield("hp_get", entity(target))
end

function hp.max(target)
    return yield("hp_max", entity(target))
end

-- Give back up to `amount`; returns how much came back.
function hp.heal(target, amount)
    return yield("hp_heal", entity(target), amount)
end

-- The run's owner hits `target`; `kind` is "hit" (the default), "miss" or "sure". Returns the damage dealt.
function hp.strike(target, amount, kind)
    return yield("hp_strike", entity(target), amount, kind or "hit")
end

-- One of the numbers an attack is made of for a creature: "attack", "strength", "defence", "accuracy", "damage",
-- "armour", "speed" (beats between attacks), "boost" (percent on the chance to hit) or "range" (0 fights hand to hand).
function combat_stat(target, stat)
    return yield("combat_stat", entity(target), stat)
end

-- True once if the run's owner had a hit that cannot miss waiting; asking uses it up.
function take_sure()
    return yield("take_sure")
end

-- Fire one shot at `target` if the run's owner is a player with a gun (its ammunition goes, the shot is shown). False if
-- the gun is empty; true for everyone else.
function take_shot(target)
    return yield("take_shot", entity(target))
end

-- One number of an ability, named by the attack's `option`: "accuracy", "hits", "hit" (with an index from 1: percent of
-- the largest hit), "bleed_percent", "bleed_beats", "stun", "guard_percent", "guard_beats", "heal" or "sure". 0 when there is none.
function ability(option, name, index)
    return yield("ability", option, name, index)
end

-- The run's owner turns aside `percent` of what hits them for `beats`.
function guard(percent, beats)
    yield("guard", percent, beats)
end

-- The owner's next hit cannot miss, if it comes within `beats`.
function sure(beats)
    yield("sure", beats)
end

-- Leave a bleed ("bleed", hit points, beats) or a stun ("stun", beats) on `target`.
function afflict(target, kind, first, second)
    if kind == "stun" then
        return yield("afflict", entity(target), kind, first)
    end
    return yield("afflict", entity(target), kind, first, second)
end

function relocate()
    return yield("relocate")
end

-- The run's owner winds up at the tile `target` is on: everyone who sees it is shown, and it stands still for `beats`.
-- With `reach` it takes in that many tiles each way too, and cannot be parried.
-- Follow it with `wait_ticks(beats * 6)`, then ask `on_mark`.
function mark(target, beats, reach)
    yield("mark", entity(target), beats, if reach == nil then 0 else reach)
end

-- The wind-up is over: whether `target` is still where it lands. Strike them on the same tick: a parry is the
-- engine's to see to.
function on_mark(target)
    return yield("on_mark", entity(target))
end

-- Creatures that start fights, within `tiles` of the run's owner, come for them. Returns how many did.
function noise(tiles)
    return yield("noise", tiles)
end

-- Ask for the first, the second and so on until there is no more.
local function everyone(ask)
    local ids = {}
    while true do
        local id = ask(#ids + 1)
        if id == 0 then
            return ids
        end
        table.insert(ids, id)
    end
end

-- The ids of the players within `tiles` of the run's owner, nearest first.
function players_near(tiles)
    return everyone(function(nth)
        return yield("near", tiles, nth)
    end)
end

-- The ids of the players under the blow the owner is winding up. Ask before `on_mark`, which ends it.
function players_marked()
    return everyone(function(nth)
        return yield("marked", nth)
    end)
end

-- The creature whose run it is turns on another player. False if they are gone.
function go_for(target)
    return yield("go_for", entity(target))
end

-- `count` of a creature appear beside the one whose run it is; only in a copy of an instance. Returns how many.
function call_in(npc, count)
    return yield("call_in", npc, count)
end

-- Take the player into their group's own copy of an instance (`content/zones.toml`): "ok", "full" or "shut".
function enter_instance(key)
    return yield("enter_instance", key)
end

-- Take the player out by its door. False if they are in none.
function leave_instance()
    return yield("leave_instance")
end

function move_to(x, y, level)
    return yield("move_to", x, y, level)
end

function fit_implant(item)
    return yield("fit_implant", item)
end

function remove_implant(item)
    return yield("remove_implant", item)
end

function owns(item)
    return yield("owns", item)
end

function recharge()
    return yield("recharge")
end

function charge()
    return yield("charge")
end

-- Handlers bind to event keys: `npc:<def>:<option>`, `object:<def>:<option>`, `interrupt`. `on_npc` and `on_object`
-- are the same thing spelled out.
function on_event(key, run)
    if key == "interrupt" then
        return on_interrupt(run)
    end
    local kind, def, option = string.match(key, "^(%a+):([^:]+):(.+)$")
    if kind == "npc" then
        return on_npc(def, option, run)
    elseif kind == "object" then
        return on_object(def, option, run)
    end
    -- What the engine raises: `attack:<npc>`, `attack:player`, `hit:*`, `work:<object or npc>`, `make:<object>`...
    local event, who = string.match(key, "^(%a+):(.+)$")
    if event == "attack" or event == "hit" or event == "deal" or event == "fell" or event == "eat" or event == "work" or event == "make" or event == "buy" or event == "sell" or event == "death" or event == "ability" then
        return on_engine_event(event, who, run)
    end
    error("unknown event key " .. key)
end

-- Methods of the actor handle in an event. They act on the player the script runs for.
Actor = {}
function Actor.message(_, text)
    message(text)
end
function Actor.has(_, item, count, container)
    return has(item, count, container)
end
function Actor.level_of(_, stat)
    return level_of(stat)
end
function Actor.var(_, key)
    return var(key)
end
function Actor.set_var(_, key, value)
    set_var(key, value)
end
