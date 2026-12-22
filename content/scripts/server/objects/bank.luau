--!strict
-- Anything with a "Bank" option, a booth or a clerk, opens the player's bank. What it holds is in
-- `content/data/core/containers.toml`.

local function open()
    open_bank()
end

on_object("*", "Bank", open)
on_npc("*", "Bank", open)
