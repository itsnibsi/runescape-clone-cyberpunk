--!strict
-- The fixer in Brakeman's Cross: one contract at a time from `shared/contracts.luau`, the pay when it is done, and what
-- markers buy (docs/design/skills.md, "Contracts"). Names and lines are working text.

local Contracts = require("../shared/contracts")

local MARKER = "item.marker"
local SCRIP = "item.scrip"
local STAT = "stat.bounty_hunting"

-- What dropping a contract costs, when there is one to pay with.
local DROP_COST = 1

local function markers(count: number): string
    return `{count} marker{if count == 1 then "" else "s"}`
end

local function give_contract()
    local open = Contracts.open_to(level_of(STAT))
    local index = open[random(#open)]
    local contract = Contracts.LIST[index]
    set_var("var.bounty_contract", index)
    set_var("var.bounty_done", 0)
    message(`New contract: {contract.count} {contract.spoken}.`)
    say(`{contract.count} {contract.spoken}. Put them down yourself. I don't pay for what somebody else finished.`)
    say(contract.where)
end

-- Pay and the cleared contract go together, with no wait between them: paid once, or not at all.
local function claim(contract: Contracts.Contract)
    local paid = exchange({ take = {}, give = { [SCRIP] = contract.scrip, [MARKER] = contract.markers } })
    if not paid then
        say("Your pockets are full. It'll keep. Come back with room.")
        return
    end
    set_var("var.bounty_contract", 0)
    set_var("var.bounty_done", 0)
    message(`You are paid {contract.scrip} scrip and {markers(contract.markers)}.`)
    say("Counted. The board's got room for your name again.")
end

-- A marker from the pack, else from the bank. With none anywhere it costs nothing.
local function drop()
    local where: "container.inventory" | "container.bank" = if has(MARKER, DROP_COST)
        then "container.inventory"
        else "container.bank"
    local costs = has(MARKER, DROP_COST, where)
    local price = if costs then markers(DROP_COST) else "free, you have none"
    if options(`Drop it. ({price})`, "No. I'll finish it.") == 2 then
        return
    end
    if costs and not exchange({ take = { [MARKER] = DROP_COST }, give = {}, container = where }) then
        return
    end
    set_var("var.bounty_contract", 0)
    set_var("var.bounty_done", 0)
    message("You drop the contract.")
    say("Wiped. Somebody hungrier will have it by dark.")
end

-- What markers buy. Paid from the pack, and only with room for what comes back.
local function buy(item: ItemKey, count: number, price: number, line: string)
    if exchange({ take = { [MARKER] = price }, give = { [item] = count } }) then
        say(line)
    elseif has(MARKER, price) then
        say("Make some room first.")
    else
        say(`{markers(price)}. In your pocket, not in your stories.`)
    end
end

local function counter()
    local pick = options(
        "Handler's gauntlets (12 markers)",
        "Jerky, five strips (2 markers)",
        "Hunter's mask (20 markers)",
        "Nothing today."
    )
    if pick == 1 then
        buy("item.handler_gauntlets", 1, 12, "Somebody else's arms wore those home. Mostly home.")
    elseif pick == 2 then
        buy("item.jerky", 5, 2, "Don't ask. Chew.")
    elseif pick == 3 then
        buy("item.hunters_mask", 1, 20, "It stops nothing. It does make people step aside.")
    end
end

on_npc("npc.fixer_halka", "Talk to", function()
    local contract = Contracts.LIST[var("var.bounty_contract")]
    if contract == nil then
        say("Names on the board, tags in the tin. Want one?")
        local pick = options("Give me a contract.", "What do markers buy?", "How does this work?", "Not today.")
        if pick == 1 then
            give_contract()
        elseif pick == 2 then
            counter()
        elseif pick == 3 then
            say("I name it, you put it down, I pay. One at a time, and you don't pick.")
            say("Every job pays scrip and markers. Markers are good here and nowhere else.")
        end
        return
    end
    local done = var("var.bounty_done")
    if done >= contract.count then
        say("Heard already. News gets here before you do.")
        local take = `Take the pay. ({contract.scrip} scrip, {markers(contract.markers)})`
        local pick = options(take, "What do markers buy?", "Later.")
        if pick == 1 then
            claim(contract)
        elseif pick == 2 then
            counter()
        end
        return
    end
    say("Still breathing. You, I mean.")
    local pick = options("How does it stand?", "I want out of it.", "What do markers buy?", "Not now.")
    if pick == 1 then
        message(`Contract: {Contracts.standing(contract, done)}.`)
        say(`{Contracts.standing(contract, done)}. {contract.where}`)
    elseif pick == 2 then
        drop()
    elseif pick == 3 then
        counter()
    end
end)
