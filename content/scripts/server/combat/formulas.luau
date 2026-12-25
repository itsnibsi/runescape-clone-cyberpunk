--!strict
-- The answers the engine asks for at once, from Rust: who is dangerous enough to be worth an aggressive creature's
-- notice, what a clinic charges (both by combat level), and the numbers a damage lab wants. Same maths as an attack.
local Combat = require("../shared/combat")

on_formula("combat_level", Combat.combat_level)
on_formula("hit_chance", Combat.hit_chance)
on_formula("max_hit", Combat.max_hit)
on_formula("kill_credit", Combat.kill_credit)
on_formula("style_bonus", Combat.style_bonus)
on_formula("triangle", Combat.triangle)
