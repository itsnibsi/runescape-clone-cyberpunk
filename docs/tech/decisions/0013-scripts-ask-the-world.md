# 0013: Scripts ask the world to act

**Decision.** A script handler runs as a Luau coroutine. Every API call yields a request; the world carries it out and
resumes the script, at once or when the player answers. Scripts hold no reference to the world.

**Why.** A borrow of the world cannot live across a pause, so direct functions would still have needed this for
conversations. With one path, every change a script makes is checked in one Rust `match`, the world stays plain and
deterministic, and tick-stepped tests need nothing special.

**Costs.** A script cannot call the API from inside a metamethod or a `table.sort` comparator. Because each resume gets a
fresh instruction budget, the world also caps requests between waits.

**Also.** `mlua`'s `send` feature, so the VM can move to the tick thread with the world.
