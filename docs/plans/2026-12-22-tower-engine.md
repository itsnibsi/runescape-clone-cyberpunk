---
status: playtest
milestone: m3
depends: [2026-12-21-rework.md, 2026-12-22-cut6-bank-shop-equipment.md]
updated: 2026-12-23
---

# What the engine needs for the Dead Tower

Status: all five steps built; step 5 waits for the user's walk (`docs/playtest.md`, first section). Design: `docs/world/tower/pitch.md`.

## Goal
Resources run out so a run is a route, and the town visibly changes and fills as it is rebuilt. All of it declared in
data.

## Steps
1. **Done 2026-12-22**, with one change: instead of a count kept by the server, each item has a chance to be the last
   (`data.gather.runs_dry`, script verb `exhaust`), so the rule stays in Luau and the engine only knows what is empty. NPCs
   (fishing spots) do not run out; they drift. Nodes run out. An object or NPC that gives a resource declares how many it gives (a range) and how long it stays
   dead (beats). The server counts and rolls with the world's generator; work on it ends with a message; others at it
   end too; those in view see it dead and then back. Nothing declared: it never runs out, as today. Tests first
   (determinism, conservation, two players on one node).
2. **Done 2026-12-22** (`design/maps.md`, "Appears when"; no protocol change was needed). Things that come with progress. A placed object may say it is there only from a var's value, and until another
   (`cleared_by` is the one-sided form of this). Collision, reach, server options and the client's drawing all follow
   the var. Protocol and collision: tests first, a review of the diff.
3. **Done 2026-12-22**, with step 2. People who move in: the same condition on a placed NPC.
4. **Done 2026-12-23** (`design/maps.md`, "Sky and horizon"): the bands are placed objects that "appear when", and the horizon copies
   them, so no new format. A skyline: a client backdrop of the tower with window bands lit by a synced var.
5. **Built 2026-12-23**, waits for the user's walk. The town and floor 1 laid out in grey blocks, with stage 1 (Lights) and 2 (Water) as
   data and scripts. The user chose a town of its own on the causeway, with Brakeman's Cross left as it is. Plan:
   `world/tower/plan_grey.png`. Nothing is modelled before the walk.

Each step is one commit with its docs (`design/maps.md`, `content.md`, `protocol.md`, `guides/`).

## Choices made
- A node's state belongs to the world, not the player, and is not saved: a restart refills it.
- Progress conditions are per player, as `cleared_by` is, so single-player and a later second player both work.

## Risks
- Per-player collision (step 2): if it is costly, the slice places only things that block nothing behind a condition.

## Out of scope
Ranged drones, upper floors, a build-board window, floor resets.

## Checking
`studio check`, scenarios and Godot smokes per step; the user walks the grey town at step 5.

## Log
- 2026-12-23: step 5 built. No engine change; `content-check` now lets a room behind a door that goes away later count as reachable
  (without it no locked room could pass).
