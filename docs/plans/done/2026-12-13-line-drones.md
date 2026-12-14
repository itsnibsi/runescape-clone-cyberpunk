# Line drones: stations instead of the handcar

Status: **superseded by `2026-12-13-line-trams.md`**; its rule (free, open, a tile a tick) stays. Was: approved and built. Your answers: show the ride, at two or three times running
speed in real time (built at three: a tile a tick), not a fixed 5 s, and no skip yet; the names stay; stations wherever a place
has enough value or purpose; free; the wreck goes. Localization is on the backlog. Built: no `Ride` intent (the pod is an
object whose option runs a station script and a dialogue choice), protocol 30 only removes `GetOff`, save schema 14.
Old status: **proposed**. Replaces the handcar and its cargo bed (`2026-12-13-handcar-and-reasons-to-go.md`, `2026-12-13-handcar-cargo.md`)
at your direction: no cargo, no quest, a self-driving vehicle, proper stations at places of interest. Risky (saves,
protocol), so tests first and one review of the diff. Names and wording are drafts for you to change.

## What the player sees
- A **station** at each stop: a platform with a small kiosk and a **Line drone** waiting (a low, self-driving rail pod,
  patched, one working lamp). Options on the pod: *Ride*, and *Examine*. Right-click on a kiosk or pod lists stops.
- *Ride* opens a short list of the other stations (name and distance). Pick one; the pod takes you there.
- No quest, no item, no level. Open from the start. No fare in M2 (a fare is a scrip sink; add it with the Exchange).
- Stations in M2: **the junction platform** (x 40), **the cokeworks** (x ~289), **Pleasant Acres** (x ~476). More stops are
  one content entry each. The Line chain in `travel.md` then gates *new stations* later, not the pod.

## Show the trip or teleport? Recommendation: show it, short and skippable
- A teleport breaks "the Line is the spine of the world" and the doc's own rule (no free teleports; you see the world
  pass). A real-time crawl along 200+ tiles is dull the tenth time.
- **The ride:** you sit in the pod and the camera follows it down the real rail at about 5 s whatever the distance
  (faster for longer trips). The server keeps you on the move for that many ticks. Any click or Esc skips to arrival.
- **Safe to do:** you cannot be attacked or act during the ride, and nothing in the world waits on you.
- If streaming the squares at that speed hitches, fall back to a fade to the pod's interior and a fade out at the stop.
  The server rule does not change either way, so the decision is cheap to revisit.

## Server rules
- A `Ride { station }` intent. Validated: you stand within reach of a pod, the station exists and is not this one, you
  are not busy or in combat. Then you are put in transit: no orders accepted, not targetable, for `n` ticks (distance
  scaled, capped at 50). On the last tick you stand at the destination platform.
- Transit state is saved as the destination and ticks left, so a logout in the pod resumes at the stop.
- Stations come from objects (`category = "station"`) with a key; destinations are looked up from the map, not the client.
- Remove: the `handcar` var, `Riding`, rail-only walking, cargo (`OpenCargo`, `CargoOpened`, the saved bed), the wreck and
  `line_cleared`, and the handcar quest script.
- **Migration:** anything in an old save's cargo bed moves to the bank, or the inventory if it has room, so nothing is
  lost. Old `riding` and `handcar` entries are dropped. Protocol 31 (wire changes: `Ride`, `RideStarted`, `RideEnded`;
  removals above).

## Client
- Pod and station models (reuse the handcar mesh work as a pod body; a roof and a lamp). Station list panel, using the
  same list style as the shop. The ride camera and skip input. Bank panel loses its cargo mode.

## Tests first
- Riding moves you to the chosen station and takes the set number of ticks; skip does not shorten the server's time.
- Refused: out of reach, unknown or current station, busy or in combat; no orders or damage in transit.
- A save during transit loads to the same arrival; an old save with cargo migrates with nothing lost or duplicated.
- Content: every station has a key and a position on walkable ground; `content-check` passes.

## Docs to change in the same commits
`travel.md` (the handcar section becomes the drones; the Line chain gates stations, not travel), `rust-belt.md`,
`persistence.md`, `protocol.md`, `tick-order.md`, `commands.md` (dev commands), `m2-roadmap.md` (the handcar box).

## Decisions for you
1. Show the ride (recommended, 5 s, skippable) or teleport with a fade.
2. Name: "Line drone" and "station" are drafts. The pod could be a *tram pod*, *shuttle*, or something with a joke in it.
3. Stations in M2: three (recommended), or add the salvage yard and the canal.
4. Free for now (recommended), or a small fare.
5. Does the wreck on the line stay as scenery, or go? Recommended: it goes with the blockage rule.
