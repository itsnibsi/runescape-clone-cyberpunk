---
status: playtest
milestone: m4
depends: [2026-12-16-grainlands.md]
updated: 2026-12-17
---
# The way in: two shots of the west

Status: approved by the user (option 1 of three: two shots, about 25 seconds, skippable). Built; waits for their playtest.

## Goal
A new character's first half minute: the cart comes out of the tunnel under the Western Range and the wheat opens up;
cut; the cart passes Grainhold's elevator; fade; and they arrive at the junction exactly as they do today. `Space` or
`Esc` skips to the arrival.

## Steps
1. Server: the ride in is up to three legs of the same ride. Each shot is a stretch of track between two anchors; a map
   without them gets today's ride. `CartStarted` says which shot it is (0 is the ride into town), and a new `SkipArrival`
   goes straight to the last leg. Protocol version bumps. Tests: legs in order, skip, skip when not riding in, leaving
   mid-shot is saved as arrived, a map with no shots is unchanged.
2. Client: a camera move for each shot, black fades over the cuts, letterbox bars and a skip hint, interface hidden
   until the arrival. Judged from frames, then by the user in play.

## Risks
- A cut loads new map squares: the screen stays black while the cart stands its usual second.
- Protocol change: an old client is refused by the handshake, as for any bump.

## Out of scope
Music, a title card, voiceover, showing Grainhold's people reacting.

## Checking
Tests first for step 1, full `studio check`, one review of the diff. `::arrive` plays it again.

## Log
- 2026-12-17: built as planned (protocol 37). The shots are the anchors `intro1`/`intro1end` and `intro2`/`intro2end`; the
  camera moves are `INTRO_SHOTS` in `world_view.gd`. Watched in frames from the running game, including a skip.
- 2026-12-20: user playtest: shot 2's fade into the Grainhold farm replaced by the solar field (anchors moved to
  Array Halt, x -225 to -165); the plain-shape cart replaced by a full-size tram car with its doors held open.
