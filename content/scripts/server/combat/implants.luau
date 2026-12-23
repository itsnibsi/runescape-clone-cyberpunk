--!strict
-- How much implant load a body can carry. `shared/src/implant.rs` keeps a copy for the client to show.
on_formula("implant_capacity", function(constitution: number): number
    return 5 + constitution // 3
end)
