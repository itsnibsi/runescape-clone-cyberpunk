--!strict
-- Quest helpers. From a quest file: `local Quest = require("../shared/quest")`, then `Quest.bind(<the quest's var>)`.
-- Conventions: dialogue and progression stay apart (a handler says things, then moves the stage once, last); a
-- transition names the stage it leaves, so doing it twice cannot pay twice; the server checks everything (items,
-- levels), never the dialogue text.

type Handler = (player: Player, stage: number) -> ()

export type Bound = {
    -- The var's current value.
    get: () -> number,
    -- Move to `stage`, whatever it was.
    set: (stage: number) -> (),
    -- Move to `to` only if the quest is at `from`: true if it moved. The second of two quick calls does nothing.
    advance: (from: number, to: number) -> boolean,
    -- Answer "Talk to" on the NPC by the stage: `handlers[stage]`, else `fallback`.
    on_talk: (npc: NpcKey, handlers: { [number]: Handler }, fallback: Handler?) -> (),
}

local Quest = {}

function Quest.bind(key: any): Bound
    local bound = {} :: Bound
    bound.get = function(): number
        return var(key)
    end
    bound.set = function(stage: number)
        set_var(key, stage)
    end
    bound.advance = function(from: number, to: number): boolean
        if var(key) ~= from then
            return false
        end
        set_var(key, to)
        return true
    end
    bound.on_talk = function(npc: NpcKey, handlers: { [number]: Handler }, fallback: Handler?)
        on_npc(npc, "Talk to", function(event: Event)
            local player = event.actor
            local stage = var(key)
            local run = handlers[stage] or fallback
            if run then
                run(player, stage)
            end
        end)
    end
    return bound
end

return Quest
