# Playtest

Two things wait on you: **combat** and **gathering and making**, now that their rules are Luau scripts
(`plans/2026-12-21-cut4-combat-to-luau.md`, `plans/2026-12-21-cut5-work-to-luau.md`). Tests hold the numbers to the
ones the game had; what only you can judge is whether they still feel the same.

Start: `studio build`, then F5 in Godot on `client/` (or `studio` per `docs/tech/commands.md`). Dev commands work on a
dev server.

## Combat

Try, in the east (feral dogs, slag rats) rather than the market, which is a safe zone:
1. **A fight start to finish.** Attack a feral dog. Swings should come on the beat, hits and misses show, XP drops
   appear for the style you chose, and the dog drops its bone. Does it feel the same as before the change?
2. **Styles.** Switch Attack, Strength, Defence and Controlled in the Character window and kill a few: the right
   skills get the XP.
3. **Eating.** Take damage, eat a fish: "You eat the fish. It heals N.", the next swing is delayed.
4. **Abilities.** Press an ability with a bleed or a stun (Gash, Hobble) and one that hits twice (One-Two). Effects
   show on the target.
5. **Being knocked out.** Let a few dogs take you down: the clinic wakes you and bills by combat level.
6. **A creature made of nothing but data.** `::spawn` works on any creature; the tests add a wolf and a halberd with
   one TOML file and no Rust. If you want to see that yourself, add them to a file under `content/data/`, run
   `cargo run -p content-check -- --write`, and `::spawn` the wolf.

## Gathering and making
`::item pry_bar` and `::item hand_line` give the tools.
1. **Salvage** a slag heap and **fish** a spot: the start line, the animation and progress, items and XP on the beat.
2. **Cook** the catch at a cookfire: the Make window, "all", and some fish burning at a low level.
3. **Fabricate** at a workbench, from the window and by using the ingredient straight on the bench.
4. **Walk away mid-turn**: work stops and nothing is given. A fight or a tram ride should stop it too.
5. **Fill your pack**: "Your inventory is full." and the work ends.

Tell me what feels off. Nothing else waits.
