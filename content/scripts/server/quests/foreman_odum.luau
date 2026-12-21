-- The cokeworks job board (working text): Foreman Odum buys what the works needs, any time, as often as you like.
-- var.coke_jobs counts jobs done; only his talk reads it.

type Job = { name: string, take: { [ItemKey]: number }, pay: number, level: number }

local JOBS: { Job } = {
    { name = "Slag run: 5 scrap steel", take = { ["item.scrap_steel"] = 5 }, pay = 30, level = 0 },
    { name = "Wire loom: 6 copper wire", take = { ["item.copper_wire"] = 6 }, pay = 24, level = 0 },
    { name = "Pipe run: 3 pipe lengths", take = { ["item.pipe_length"] = 3 }, pay = 66, level = 12 },
}

local function remark(done)
    if done == 0 then
        say("First job? Everyone's first job is the one they can carry.")
    elseif done < 5 then
        say("Good. The ovens don't care who fed them.")
    elseif done < 15 then
        say("You're on the tally. Three members and a stamp, and the stamp likes you.")
    else
        say("Fifteen and counting. I'd put you on the roster, if there were a roster.")
    end
end

local function job(j: Job)
    if not exchange({ take = j.take, give = { ["item.scrip"] = j.pay } }) then
        say("Not all of it. I count; it's most of the job.")
        return
    end
    local done = var("var.coke_jobs") + 1
    set_var("var.coke_jobs", done)
    message("Odum counts out " .. j.pay .. " Scrip.")
    remark(done - 1)
end

on_npc("npc.coke_foreman", "Talk to", function()
    say("Jobs are on the board. The board is me. What are you carrying?")
    while true do
        local choices: { string | Option } = {}
        for _, j in JOBS do
            if level_of("stat.fabrication") < j.level then
                table.insert(choices, { text = j.name, locked = "Needs Fabrication " .. j.level })
            else
                table.insert(choices, j.name .. " (" .. j.pay .. " Scrip)")
            end
        end
        table.insert(choices, "Not today.")
        local pick = options(table.unpack(choices))
        if pick > #JOBS then
            say("The ovens will still be here.")
            return
        end
        job(JOBS[pick])
    end
end)
