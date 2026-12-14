# The Line trams: stations and cars that belong to the world

Status: **done** (approved and built 2026-12-13, judged in play 2026-12-13, moved to `done/` 2026-12-14). Your answers: yes to passing trams, attendants and
passengers, the platform places and the visible rider; no ticket inspector (travel stays quick and simple). Built as planned,
with: no `StationOpened` message (the board answers with `Departures`), `Ride` valid within 4 tiles of any board, the rider
steps onto the rail with the doors open, and the exit is a walk onto the platform. Drafts to change: the names and lines of
the cokeworks hand, the Acres warden and the passengers. Old status: **proposed**. Replaces the pod from `done/done/2026-12-13-line-drones.md` (its server rule, free, open, a tile a tick, stays).
Your answers: the four parts (station, vehicle, ride, staging), option C (a called car, staged), "Line tram", stations named
alike across regions with only the stop's name differing, no worry about overlapping cars, and a system that feels alive.
Mostly client art and choreography, plus one small protocol addition, so tests first for the server parts and one review.
Everything in quotes is a draft for you to change.

## The station (one build, a few variations)
- **Platform:** a raised strip beside the rail, 3 tiles wide and 10 long, with a canopy, a yellow-faded edge line, lamps,
  two benches and a bin. Each station dresses it: the junction in rust and corrugate, the cokeworks in soot and stacked
  coke, Pleasant Acres in clean paint and a planter.
- **Sign:** every station says "LINE" and the stop's name, in the same typeface, so you know where you are at a glance.
- **Departures board** (an object, option *Departures*): opens a station list panel. Each stop shows its name, distance
  and a Ride button; the one you stand at is greyed. It replaces the dialogue menu (and fixes the bug that hid it).
- Examine texts on each part, with the region's voice.

## The tram
- A **railcar** about 2 tiles wide and 6 long: patched panels in three paints, lit windows, a headlamp and doors, a
  number on the nose. One model, drawn at the platform when called and around the rider while riding.
- Standing on the platform with nobody on it, there is **no tram** (no empty track with a pod sitting on it): the rail
  looks idle until a car comes.

## The ride, in order
1. *Departures* > Ride > the car **pulls in** (client, about 3 s, from the end of the platform, braking).
2. Doors open; you **walk aboard** to the car's middle (a short scripted walk, input answered at once).
3. Doors close; it **accelerates**, runs at a tile a tick, and **brakes** into the stop. The server gives the first and
   last four tiles two ticks each, so the ease is real, not drawn.
4. A **ride overlay**: "Line tram to the cokeworks", a progress bar and the next stop's name; nothing else is clickable.
5. It stops, doors open, you **step out** onto the platform, the tram pulls away empty and is gone.

## Alive: what makes it a place (options, your call)
- **Always, cheap:** a stationmaster or attendant per station (Ostrik already stands on the junction's platform), two or
  three waiting passengers who wander and talk, litter and posters, the board's lamp flickering, a bell or announcement
  line in chat when the car arrives ("Line tram for the cokeworks. Mind the gap, which is a real gap.").
- **Recommended:** **passing trams**: a decorative car now and then runs the line between stations, so the track is seen
  in use from the road. Client only, on a timer; it never stops and cannot be boarded.
- **Later:** a fare, tram sounds, a ticket inspector with a rule to break, a tram that is late with a reason.

## Server and protocol
- The ride rule stays. Add: the first and last tiles take two ticks each; a `RideStarted { from, to, ticks }` message to
  the rider and onlookers (protocol 31) so clients can stage the arrival and the overlay; `Riding` stays.
- The *Departures* option reuses the shop-style open message: `StationOpened { stops }` lists stops and distances;
  the choice is a `Ride { stop }` intent, validated as today. The script menu in `drones.luau` goes.
- Tests first: stop list is correct per station; a ride refuses the current stop; the eased timing; unreachable stops
  are left off the list; protocol golden bytes.

## Content
`object.drone_*` become `object.station_*` (board plus platform pieces), a `tram` model, new props and platform pieces
(canopy, bench, lamp, sign, poster), a ride overlay and a station panel in the client. Old ids are retired.

## Order
Station list and ride intent (server), then the panel and overlay, then the tram and platform art, then staging, then
the alive parts. The junction first; the others follow.

## Decisions for you
1. Passing decorative trams: yes (recommended) or no.
2. Attendant and passengers at each station: yes (recommended), and who they are is yours to name.
3. Where the platform sits at each stop: the junction's existing platform, the cokeworks gate, Acres' south edge.
4. Is the player visible inside the car, or hidden under the overlay? (Visible, at a window, is recommended.)
