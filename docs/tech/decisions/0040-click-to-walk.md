# 0040: A click walks, the keys turn the camera

2026-12-25. Status: accepted, but the dodge, the server's steering and keeping a fight on a walk went with ADR 0041. Replaces most of ADR 0037. How it works in play: `docs/design/interaction.md`; fights: `docs/design/combat.md`.

## Context
Click-to-walk was replaced on 2026-12-24 by steering with the keys (ADR 0037), and a day later a view from overhead was built beside it. The user wanted neither
and chose RuneScape 3's controls, brought up to date: "Keep click to walk". The world, its content and its rules think in tiles and beats, and so do these.

## Decision
- **One set of controls**, no setting: the left button walks or acts, held on the ground it goes on walking, the right one opens the menu, the keys turn the camera.
- **The dodge stays, and with it the server's steering** (`Steer`, `Spot`, the budget, `PutBack`, `Strides`): the client throws its own body at once and the server
  checks it, as 0037 describes. It is the only move a client makes by itself.
- **A walk ordered in a fight keeps the fight** (`Steering::holds_until`). Out of a blow being wound up it is a sidestep, and we go back in once it has landed; any
  other holds its ground.
- **What is meant is what the pointer is near:** the dodge, `Tab` and an ability with nobody picked out go by it, never by which way we face. `F` alone does.
- **Running stays free**, and creatures keep the speeds they got under 0037.

## Consequences
- ~~The server still accepts free running from a client that sends it.~~ It accepts only orders since ADR 0041.
- Walking starts on the server's tick, so a click is slower off the mark than a key was; the parry and the dodge do not depend on it.
- The jump, side steps, running backwards and autorun are gone; git has them (before the commit that adds this file).

## Revisit if
Fights ask for finer footwork than a tile, or a gamepad is wanted: both need steering back.
