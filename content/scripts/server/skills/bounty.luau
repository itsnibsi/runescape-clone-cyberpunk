--!strict
-- Counting a contract's kills (docs/design/skills.md, "Contracts"). `fell` is raised for everyone the kill
-- counts for (`kill_credit`), so a party hunts together, and not when guards did most of the work.

local Contracts = require("../shared/contracts")

local function count(e: FellEvent)
    local contract = Contracts.LIST[var("var.bounty_contract")]
    if contract == nil or contract.npc ~= e.target.def then
        return
    end
    local done = var("var.bounty_done")
    if done >= contract.count then
        return
    end
    done += 1
    set_var("var.bounty_done", done)
    add_xp("stat.bounty_hunting", contract.xp)
    if done < contract.count then
        message(`Contract: {Contracts.standing(contract, done)}.`)
    else
        message(`Contract done: {Contracts.standing(contract, done)}. Halka in the Cross has your pay.`)
    end
end

-- One handler for each creature any contract names.
local bound: { [string]: boolean } = {}
for _, contract in Contracts.LIST do
    if not bound[contract.npc] then
        bound[contract.npc] = true
        on_event("fell:" .. contract.npc, count)
    end
end
