# Tick order

Code: `server/src/world/mod.rs` (`World::tick`). One tick = 100 ms (`shared::constants::TICK_MS`); a **beat** is 6 ticks (`TICKS_PER_BEAT`,
ADR 0010). Everything inside a
tick is deterministic for a given input list and world state: players are processed in `PlayerId` order, containers
are ordered (`BTreeMap`), and there is no wall clock. The one RNG is seeded
(`WorldConfig::seed`) and drawn in entity-id order.

| # | Stage | Status | Notes |
|---|---|---|---|
| 1 | Input queue | **implemented** | Drained `Join(conn, profile)` / `Intent` / `Leave` in arrival order. At most 4 messages per connection are handled per tick (`max_intents_per_player_per_tick`); the rest are dropped. Walks and actions are checked, the latest valid one per player is kept, and one pathfind per player runs after the queue. The target plane always comes from the server. `Say` is checked here too (2 ticks apart per player) and held for stage 8. Moving, dropping and using one carried item on another, equipping and unequipping, using a charge cell, banking, buying and selling, choosing what to make and `::` commands take effect here; every order from someone riding a Line tram is refused with a message. `Ride { stop }` (`World::ride`) gives the rider the whole rail path from their board's rail tile to the destination's, after `RIDE_BOARD_TICKS` of waiting for the tram; stage 3 moves them at `ride_step_ticks` a tile; `World::end_rides` holds them `RIDE_ALIGHT_TICKS` after the last step and then walks them off onto the platform. Ability presses are heard after this tick's walks and actions, so one sent with an attack has a target |
| 2 | Scripts and timers | **partly implemented** | Work first (`World::stage_work`): a turn, in player-id order, for everyone whose wait is over, so work started this tick waits its whole turn. Then pending actions (`World::stage_actions`): anyone whose target NPC has moved gets a new path first; then a player in reach of their target, with no step still under way, gets its answer; one with no path left is told it cannot be reached. An answered action also sends `Facing` for the actor, and for an NPC target, to everyone who sees them (`turn_towards`). A scripted option starts a conversation here, and then `World::stage_dialogue` resumes, in player-id order, every script whose answer arrived in stage 1, and every script whose `wait_ticks` pause is over (ADR 0032), until the tick's 4 ms script budget is spent (one resume always runs); the rest stay due and go first next tick, logged as `script_deferred`. `interrupt` handlers for scripts the world ended run right after the stage-1 close messages. Then `World::stage_runs`: runs whose owner is stunned or has lost its target end (with their `interrupt`), and those whose `wait_ticks` is over go on, in owner order, inside the same budget. A swing handler starts inside the combat stage, when the swing is due, and runs to its first wait at once. A `work` handler (cut 5) starts inside the action stage, when the player reaches a gatherable with a bound script, and runs to its first wait at once; walking away, a new order or a fight ends it (`end_work`, with its `interrupt`) before the pending action is read. Then `World::stage_jumps`, in player-id order: a jump announced with `Departing` whose tick has come is made as `::tele` is (`move_player`, then `Teleported`); one that can no longer be made is called off and the player told. Conversations ended by a new walk or action are announced between stages 1 and 2. Before work, `World::stage_timers`: each NPC timer counts down, in entity-id and then name order, and a due one runs its handler (ADR 0014). World timers are planned |
| 3 | Movement | **implemented** | A player whose last step is finished takes the next tile of its path: 6 ticks walking, 3 running (`step_ticks`). A character at rest starts on the tick its intent arrived; one mid-step finishes first. Run energy drains or returns here |
| 4 | Combat | **implemented** | `World::stage_combat`. First every bleed that is due bites (`stage_bleeds`), then, in entity-id order (players and NPCs alike): a waiting ability that needs no target is used; whoever has a target next to it and is not stunned uses its waiting ability if it can, which holds back the ordinary swing, else swings if ready (hit roll, damage roll, health, XP, retaliation, a kill's drops and respawn queue, a player's knock-out). A player whose target has moved off goes after it again. Fights end when either side stands in a safe zone; at the end of the stage, once a beat, quiet players lose adrenaline and heal (1%, 10% in a safe zone) Events (`Hit`, `Health`) are held for `stage_combat_views`, which runs before visibility so a kill is seen |
| 5 | NPC AI | **partly implemented** | `World::stage_npcs`, in entity-id order: an NPC with a `sight` and no target picks the nearest it can see (`look_around`: players, or for a guard creatures that have a sight); then one with a target closes in at a run, or gives up past its leash and walks home (`fight_ai`); one without heals and walks home if out of place (`rest_ai`); otherwise a step (a tile per beat) for each NPC that is wandering or on a route and not held by a player. |
| 6 | World updates | **partly implemented** | Visibility: each player's `known` set is updated from positions after movement (see below). Ground items time out and spawned ones return (`World::stage_items`); shop shelves restock and clear (`World::stage_shops`). Each recovery cache's clock runs while its owner is in the world (`World::stage_caches`). Dead NPCs return at home (`World::stage_respawns`). Object changes are planned |
| 7 | Persistence flush scheduling | **implemented** | `World::stage_autosave` queues one save per player every `autosave_ticks` (600) ticks, offset by connection id so saves spread out; leaves queue a save too. The world only collects `SaveRequest`s (`drain_saves`); the tick runner hands them to the persistence actor with a non-blocking `try_save`, so the tick never waits on the database |
| 8 | Outbound sync | **implemented** | Per recipient, in player-id order: `Visibility` (if anything entered or left), then `Appearance` for players who arrived dressed or changed, then `Sync` with the visible moves, then `RunEnergy` if it changed; with `Working` beside `Appearance`; then each player's `Inventory`, `Equipment` and `GroundItems` changes (`World::stage_item_views`), then the recovery cache if it changed (`stage_cache_views`), then adrenaline, ability waits and the waiting ability (`stage_ability_views`), then fitted implants and charge (`stage_implant_views`), then the bank and shop (`stage_bank_views`, `stage_shop_views`), the make window (`stage_make_views`), then XP (`stage_skill_views`); after every recipient, the tick's `Chat` lines (`World::stage_chat`), so a speaker is always announced before being heard. NPCs go through the same interest rule. Stages 6 and 8 run in one pass (`World::stage_views`) |

`World::tick(inputs) -> Vec<Outbound>` is pure and synchronous. The tick thread (`server/src/tick.rs`, `TickRunner`; sockets in `server/src/net.rs`, see ADR 0004) owns
the world and paces it:

- Fixed schedule (`Schedule`): slots are multiples of the interval, so there is no drift. A tick that finishes after the
  next slot is logged (`warn`, "overran its slot") and the schedule resets to now; missed ticks are **not** run back to
  back.
- Before each tick the runner drains up to `MAX_EVENTS_PER_TICK` (8192) `NetEvent`s with `try_recv`; that list, in
  arrival order, is the input queue. Connections it dropped last tick are added as `Leave`s first.
- On a dev server, `::tick pause | step [n] | resume` is answered by the runner and never reaches the world. While
  held, events are still read, nothing ticks (no autosave either), each connection keeps its newest 4 messages for the
  next tick, and anyone leaving ends the pause.
- After the tick it routes `Outbound`s with `try_send`. A full or closed per-connection queue drops that connection
  (removing the sender closes the writer task, which closes the socket); the world gets a `Leave` next tick.
- Timing: every tick logs `drain_us`, `world_us`, `route_us`, `total_us` and the player count at `debug`; `warn` over
  the soft budget (50 ms), `error` over the hard one (100 ms).
- A world set up with `dev` also has the runner send each connection the average and worst tick time once a second
  (`DevStats`). The world never sees these wall-clock figures.
- Shutdown (`TickHandle::shutdown`, or dropping the handle) stops after the current tick; every live connection gets
  `Disconnect { ServerShutdown }`.

## Timing
`::trace stages` (dev server) reports the time spent in seven groups: input (joins, intents, scripts, notices), interaction
(timers, work, actions, dialogue), movement (with rides and stations), combat, npcs, upkeep (items, caches, respawns, shops,
playtime, autosave) and views (everything sent out).

## Interest management
`server/src/world/interest.rs` holds the pure rule; `Player::known` the per-recipient state. Distance is Chebyshev on the
same plane. An unknown entity **enters** at distance <= `INTEREST_RADIUS` (40); a known one **leaves** only beyond
`INTEREST_RADIUS + INTEREST_HYSTERESIS` (42), or when it leaves the world or changes plane, so walking along the edge does
not flap. A recipient never knows itself.

- Entered entities are announced at their post-move position, and their move that tick is **not** sent; entities that
  leave get a `left` entry and no move.
- `Sync` carries the recipient's own move plus moves of entities it knew before this tick and still knows after.
- A joining player gets `Welcome`, then `Visibility` with everyone already in range; those players get a `Visibility`
  with the newcomer in the same tick.
- Candidates come from a 64-tile cell grid (`interest::EntityGrid`, ADR 0030) and the known set is merged against them
  in id order, so cost follows how many are near, not how many exist. A crowd that all sees each other is still
  O(players squared) in what is sent. Numbers: `docs/tech/performance.md`.
- Visibility can be asymmetric (A knows B while B does not know A) because of the hysteresis band; each recipient decides
  independently.

`World::digest()` hashes the whole simulation state (FNV-1a) so tests can assert that two runs with the same inputs
end in the same state.
