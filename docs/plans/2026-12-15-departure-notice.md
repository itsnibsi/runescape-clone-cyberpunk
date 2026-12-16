---
status: playtest
milestone: m4
depends: [2026-12-15-client-performance.md]
updated: 2026-12-16
---

# Departure notice: the client builds the destination before a jump

Status: approved 2026-12-15 (::tele stays instant). Steps 1 to 4 built; the look is A, dissolve (picked 2026-12-16). Step 5 is measured (landings at about the 33 ms budget); waiting for the user to try `::jump` again for the freeze they saw. Follows the performance plan, whose last open problem is the 60 to 120 ms frame when you land
somewhere new (`docs/tech/decisions/0028-no-streaming-ring-yet.md`).

## Goal
A jump (a teleport today only as the `::tele` dev command; later the clinic "home" return, metro stations, ferries) is announced
by the server a few ticks before it happens. During that wait the client builds the destination's squares in slices and plays
a departure effect, so the arrival frame costs under 33 ms. The server stays authoritative: it decides when you move.

## Steps
1. **Client: `MapView.prepare(tile, plane)`.** Queues the destination's 3x3 as ordinary build jobs (same slices, same budget, near
   first), keeps them out of the stale list while the notice stands, and `show_around` there attaches them with no building.
   `cancel_prepare()` lets them go stale. Test: world smoke (prepare, wait, `show_around`: nothing is built in the call).
2. **Protocol and server (risky: protocol, so review).** `ServerMessage::Departing { to: TileCoord, ticks: u32 }` appended after
   the last message (bump `PROTOCOL_VERSION`; the codec test that pins message order is extended); `ticks == 0` cancels.
   `World::begin_jump(player, to, ticks)`: at the end of `ticks` the player is moved as `teleport` does and gets `Teleported`.
   Walking, a fight or any other action cancels it and sends the cancel. Tests first (seeded, `TestWorld`): lands exactly on the
   tick, is cancelled by walking, cannot start while riding, is dropped on logout. Docs: `tick-order.md`, `docs/tech/protocol` notes.
3. **Dev command `::jump <place|x y> [ticks]`** (default 6 ticks, one beat) uses the real path, so the whole chain can be played.
   `::tele` stays instant. Docs: `commands.md`, `godot-tools.md`, the one table in `shared/src/commands.rs`.
4. **Client: departure effect and handling.** On `Departing` call `prepare`, show the effect, on `Teleported` snap as today; on a
   cancel stop the effect and `cancel_prepare`. The look is your call (options below); a plain placeholder first.
5. **Measure.** `studio godot route` gets a "jump" arrival (`::jump` then wait) next to the instant one; the budget for a
   prepared arrival is no frame over 33 ms. Fix `docs/design/maps.md` ("after a teleport everything near is there at once").

## The look (yours to decide)
- **A. Dissolve:** the player breaks into scanline shards and the haze closes in a little; the arrival is the reverse.
  Grounded, uses what we have. **Recommended.**
- **B. Relay beam:** a column of light from the ground. Readable from afar for other players, but it leans neon.
- **C. Fade through haze:** the world dims to the fog colour and back. Cheapest, least character.

## Risks
- A destination square with no map data (`library.square` empty) simply is not prepared; the arrival then looks as today.
- Prepared squares must survive the "far from the player" cleanup while waiting, and be freed after a cancel.
- Wire change: old clients are refused by the handshake version, as for every protocol change.

## Out of scope (to `backlog.md`)
The clinic home return itself (last clinic used, long cooldown), metro and ferry jumps, sounds, other players seeing the
departure (a short effect at the origin), and anything about the trams, which already move tile by tile.

## Checking
Server tests and the codec test for step 2, world smoke for steps 1 and 4, `studio godot route` for step 5, `studio check`, and
one review of the protocol diff against `docs/tech/quality.md`.

## Log
- 2026-12-16 step 1: `MapView.prepare/cancel_prepare/prepared_left`; prepared squares kept from the cleanup, built near-first at 8 ms a frame, non-centre ones attach a frame each. World smoke: prepare Cokeworks from Junction, arrive, nothing built but attaches.
- 2026-12-16 steps 2 and 3: protocol 34 `Departing { to, ticks }`; `World::begin_jump`, `cancel_jump`, `stage_jumps` (stage 2, after dialogue); `::jump <place|x y [level]> [in=<ticks>]`, default one beat. Called off by walking or any order and by a ride; a second jump replaces the first. 8 server tests (`jump_tests.rs`), golden-bytes test, full `studio check`, diff reviewed against quality.md (not saved: no migration). Client side (`departing` event, effect) is step 4.
- 2026-12-16 step 4: `departure_effect.gd` + `departure.gdshader` (fade, climbing scan-line front, haze closing in; reverse on arrival; reduced motion drops the lines and the haze); world_view handles `departing` (prepare + start) and `teleported` (arrive); a mismatched arrival cancels the preparation. World smoke `_jumping`: announce, dissolve, land, restore, walking calls it off. The user tried `::jump` in play: works, but on later jumps the game freezes before the animation at the origin (the animation does show at the destination). Not yet looked into. Screenshots cannot catch it (the shot is taken before the command takes effect).
- 2026-12-16 step 5: `studio godot route` makes six announced jumps and prints notice and landing frames. The landing frame was 111 ms in Junction, 82 of them building 22 NPCs at once; NPCs now get 8 ms a frame and the landing frame is 35 to 58 ms (budget of 33 not met yet). The freeze before the animation on later jumps did not reproduce in the run (worst frame before the notice arrived 17 to 23 ms); it needs another try in play.
- 2026-12-16 squares attach two frames apart and 120 children a frame: worst landing frames 21 to 35 ms, one over 33 in six jumps.
