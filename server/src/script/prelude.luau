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

function message(text)
    yield("message", text)
end

function has(item, count)
    return yield("has", item, count or 1)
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

function level_of(skill)
    return yield("level_of", skill)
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

function fitted(item)
    return yield("fitted", item)
end

function recharge()
    return yield("recharge")
end

function charge()
    return yield("charge")
end
