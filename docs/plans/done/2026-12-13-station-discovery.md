# Stations are discovered on foot

Status: **done** (approved and built 2026-12-13, judged in play, moved to `done/` 2026-12-14) (range 4 tiles; the board is a map, unfound stops hollow, by your answer). Your answer: no quest needed to use the trams, but each station must be visited before it can be
a destination, like lodestones, so nobody skips the world. This replaces the handcar quest (dropped).
Risky class (saves and protocol): tests first, one review of the diff.

## The rule
- Every station starts **unknown**, except the junction (where new characters begin).
- A station becomes **known** the first time you are within 4 tiles of its board on foot (not riding). The server
  decides; the client only shows it.
- The departures board lists every stop. Unknown stops are shown dim, named "Unvisited stop", with no Ride button and
  the hint "Visit it on foot first". Known stops work as today. (Showing them keeps a reason to go; hiding them
  would hide the network.)
- Riding does not discover a station, and arriving by tram at a known stop changes nothing. You cannot ride to a
  stop you have not walked to, so the first trip to each is always by foot or a road.
- First discovery: a banner "Line station found: the cokeworks" and a line in Messages.

## Server
- A set of known stop keys per character, saved. Snapshot schema bump with a migration (old characters get the
  junction plus any stop within 4 tiles of where they were saved, plus every stop they already had a quest
  flag for: the level crossing and the cokeworks job board), and a fixture test with a hand-written old save.
- The check runs in the tick after movement, only for players near a board (cheap: stops are few).
- `Ride { stop }` is refused for an unknown stop (a reply the client shows, never a silent drop).
- `Departures` gains a `known` flag per stop (protocol 33), golden bytes updated.
- Tests first: start state; discovery in range, not out of range, not while riding; refusal; save and reload;
  migration from an old save; order is deterministic.

## Client
Departures panel: dim rows, the hint, and the banner. No new window.

## Docs
`docs/design/` travel rules, `protocol.md`, `persistence.md`, the M2 roadmap (a new line for this). An ADR is not
needed: it follows from the user's decision above.

## Not included
Fares, a tram story quest, and more stations (each new one just needs placing; it is discoverable from day one).

## Decisions for you
1. The discovery range of 4 tiles, the same as riding range: fine?
2. Show unknown stops dim (recommended), or hide them until found?
