--!strict
-- The fixer's contracts (`npcs/fixer.luau` hands them out, `skills/bounty.luau` counts them), one row each
-- (docs/design/skills.md, "Contracts"). A character's running contract is saved as its place in this table, so add at
-- the end and do not reorder.

export type Contract = {
    level: number,
    npc: NpcKey,
    -- What is hunted, as a count of it is spoken of.
    spoken: string,
    -- What the fixer says of where to find them.
    where: string,
    count: number,
    -- Bounty Hunting XP for each counted kill.
    xp: number,
    scrip: number,
    markers: number,
}

local Contracts = {}

Contracts.LIST = {
    {
        level = 1,
        npc = "npc.slag_rat",
        spoken = "slag rats",
        where = "The Cokeworks has them, and so does the yard under its manhole.",
        count = 8,
        xp = 20,
        scrip = 30,
        markers = 2,
    },
    {
        level = 1,
        npc = "npc.feral_dog",
        spoken = "feral dogs",
        where = "Out past the Cross, either way along the Line.",
        count = 8,
        xp = 22,
        scrip = 30,
        markers = 2,
    },
    {
        level = 5,
        npc = "npc.feral_dog",
        spoken = "feral dogs",
        where = "They run in pairs. Walk the Line until you hear them.",
        count = 15,
        xp = 30,
        scrip = 80,
        markers = 4,
    },
    {
        level = 10,
        npc = "npc.scavenger",
        spoken = "scavengers",
        where = "East of the Cokeworks, among the dead cars.",
        count = 6,
        xp = 70,
        scrip = 70,
        markers = 4,
    },
    {
        level = 15,
        npc = "npc.yard_shunter",
        spoken = "yard shunter",
        where = "Down the manhole at the Cokeworks. You will hear it first.",
        count = 1,
        xp = 500,
        scrip = 80,
        markers = 6,
    },
} :: { Contract }

-- The places of the contracts a hunter of `level` may be given.
function Contracts.open_to(level: number): { number }
    local open = {}
    for index, contract in Contracts.LIST do
        if level >= contract.level then
            table.insert(open, index)
        end
    end
    return open
end

-- "3 of 8 slag rats".
function Contracts.standing(contract: Contract, done: number): string
    return `{done} of {contract.count} {contract.spoken}`
end

return Contracts
