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

function message(text)
    yield("message", text)
end

function has(item, count, container)
    return yield("has", item, count or 1, container)
end

function exchange(trade)
    return yield("exchange", trade)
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

function relocate()
    return yield("relocate")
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
