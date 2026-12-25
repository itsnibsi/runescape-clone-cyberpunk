# Tick order

Code: `World::tick` in `server/src/world/mod.rs`. One tick is 100 ms (`shared::constants::TICK_MS`); a **beat** is 6 ticks
(`TICKS_PER_BEAT`, ADR 0010). A tick is deterministic for a given world state and input list: players are processed in
`PlayerId` order, collections are ordered (`BTreeMap`), and one seeded RNG (`WorldConfig::seed`) is drawn in a fixed
order. The script budget is a count of resumes (500 a tick), so it does not depend on the machine.

## Stages, in order

1. **Input** (`stage_input`, `input.rs`). `Join` / `Intent` / `Leave` / `Lost` / `TakeOver` / `Order` (from the desk, `orders.rs`) in arrival order; at most 4 messages per connection
   (`DEFAULT_MAX_INTENTS_PER_TICK`), the rest are dropped. `Steer` is apart from that: up to 32
   a tick are heard as they are read, so a burst after a stall counts (`steering.rs`, ADR 0037). Walks and actions are checked, the latest valid one per player is
   kept and pathfound once after the queue. Everything else (chat, `/` and `::` commands, inventory, equipment, bank, shop,
   make and dialogue messages, `Ride`, `SetRun`, ...) takes effect as it is read. Orders from a tram rider are refused.
   Ability presses are heard after the orders, so one sent with an attack has a target.
   Then: close conversations ended by the new orders, run `interrupt` handlers, apply reloaded scripts, send notices.
2. **Scripts and actions.**
   - `stage_exhaustion`: objects that were picked clean and whose time is up can be worked again.
   - `stage_timers`: NPC timers count down, in entity-id then name order, and due ones run (ADR 0014). Before actions, so
     nobody works at something that has just moved.
   - `stage_actions`: paths follow a moving target; a player in reach with no step under way gets the answer (and `Facing`):
     pick up, bank, shop, make window, departures, a fight, a conversation or object script, or a `work:` handler, which
     runs to its first wait at once. One with no path left is told it cannot be reached.
   - `stage_dialogue`: conversations whose answer arrived or whose `wait_ticks` is over resume, in player-id order.
   - `stage_runs`: script runs owned by a creature (swings, work): end those that must (with `interrupt`), resume the rest
     in owner order (ADR 0032).
   - `stage_jumps`: jumps announced by `Departing` whose tick has come.

   The three kinds of script share the tick's budget; deferred ones go first next tick and are logged (`script_deferred`).
3. **Movement** (`stage_movement`, `end_rides`, `stage_stations`). A player whose last step is finished takes the next tile:
   6 ticks walking, 3 running (`step_ticks`); one at rest starts on the tick its intent arrived. Tram riders move and are let off; walking near a departures board finds that stop.
4. **Combat** (`stage_combat`, `combat.rs`). Due bleeds, then every creature with a target, in entity-id order: a waiting
   ability replaces the ordinary swing; otherwise, when the swing timer is up, the engine raises `attack` and the script
   decides the blow. A player follows a target that moved away; fights end in safe zones. Once a beat, quiet players
   lose adrenaline and heal.
5. **NPC AI** (`stage_npcs`, `npc.rs`), in entity-id order (who stands where is noted by 16-tile place when the stage starts): an NPC with sight picks a target; one with a target closes in or
   gives up past its leash; one without heals, walks home, or takes a wandering or route step.
   Then `stage_trades`: a trade whose two are no longer near, free and at peace is off, and offers shrink to what is
   still carried. A swap itself happens in stage 1, on the last `TradeAccept`, which checks the same things first.
6. **Upkeep:** ground items (`stage_items`), absent players whose time is up leave (`stage_away`), once a minute old lines kept for `/report` are dropped (`stage_forget`), recovery caches, respawns, copies nobody is in end (`stage_copies`), shop restock and clearing (`stage_shops`), then once a minute the
   Exchange forgets purchases that no longer count against a buying limit and matches again (`stage_exchange`), playtime.
   Offers placed by players match in stage 1, as the intent is handled.
7. **Autosave** (`stage_autosave`): one save per player every 600 ticks, staggered by connection id; leaves queue one too.
   The world only collects `SaveRequest`s; the runner hands them to the persistence actor with `try_save`, so the tick
   never waits on the database. All of a tick's saves go in one call (`try_save_all`), so that the two of a trade, which
   name each other (`SaveRequest::with`), are written in one transaction.
8. **Views** (`stage_progress` first: whoever's vars changed gets the world of their new stage, `stages.rs`; then
   `stage_combat_views`, `stage_views` and one `stage_*_views` per system): combat events go first, so a
   death is seen by those who watched; then each recipient's `Visibility` and `Sync`, then what changed for them
   (their own `Steered`, others' `Strides`, inventory, ground items, cache, abilities, implants, bank, shop, trade, Exchange, make window, stats, vars), then `Chat` last, so a
   speaker is announced before being heard.

## The runner

`World::tick(inputs) -> Vec<Outbound>` is synchronous. `TickRunner` (`server/src/tick.rs`, its own thread; sockets are in
`net.rs`, ADR 0004) owns the world and paces it:

- Slots are multiples of the interval, so there is no drift. A tick that overruns its slot is logged and the schedule
  resets; missed ticks are not run back to back.
- Before each tick it takes up to `MAX_EVENTS_PER_TICK` (8192) `NetEvent`s without blocking.
- On a dev server `::tick pause | step [n] | resume` is answered by the runner and never reaches the world. While held,
  nothing ticks, each connection keeps its newest 4 messages, and anyone leaving ends the pause.
- After the tick: whoever the world put off is told and then cut, and what operators asked for goes to the desk with `try_send`.
- All a connection gets in a tick is one entry of its queue, sent with `try_send`; a full or closed queue drops that connection (the world gets a `Lost` next
  tick).
- After the tick, before anything is sent: a connection whose character was taken over is cut off, the claim on the name moves to the new
  one, and that one is answered (`hand_over`). A claim is let go once its character is out of the world and its save is queued.
- A tick over 50 ms is logged as `warn`, over 100 ms as `error`. A `dev` server also sends `DevStats` once a second.
- Shutdown stops after the current tick and disconnects everyone with `ServerShutdown`.

`::trace stages` (dev server) reports the time spent in seven groups (`world/clock.rs`): input, interaction, movement,
combat, npcs, upkeep and views.

## Interest management

`server/src/world/interest.rs` holds the rule, `Player::known` the per-recipient state. Distance is Chebyshev on the same
level. An unknown entity **enters** at distance <= `INTEREST_RADIUS` (40); a known one **leaves** beyond
`INTEREST_RADIUS + INTEREST_HYSTERESIS` (41), or when it leaves the world, changes level or jumps. A recipient never
knows itself, and visibility can be asymmetric inside the hysteresis band.

- An entering entity is announced at its post-move position and its move that tick is not sent; a leaving one gets a
  `left` entry and no move.
- `Sync` carries the recipient's own move plus moves of entities known before this tick and still known after.
- A joining player gets `Welcome`, then `Visibility` with everyone in range, who see the newcomer in the same tick.
- On an online server (`WorldConfig::crowd`, 200) a player in a crowd sees other players less far: 28, 20, 14, 10 or 7 tiles, the widest that
  shows no more than that many, and wider again only at four fifths of it. Party members are always shown (ADR 0036).
- Candidates come from a 64-tile cell grid (`interest::EntityGrid`, ADR 0030), so cost follows how many are near. A crowd
  that all sees each other is still O(players squared) in what is sent (`performance.md`).

`World::digest()` hashes the simulation state (FNV-1a) so tests can assert that two runs end the same.
