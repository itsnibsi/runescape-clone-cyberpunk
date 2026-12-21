--!strict
local Chances = require("../shared/chances")

on_formula("gather_chance", Chances.gather)
on_formula("burn_chance", Chances.burn)
