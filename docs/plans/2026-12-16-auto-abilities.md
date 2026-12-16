---
status: playtest
milestone: m4
depends: []
updated: 2026-12-16
---

# Auto and manual abilities on one bar

Status: built, waits for the user to fight with it. Asked for by the user in the vision talk ("some auto and some manual, like RuneScape, without overcomplicating it").

## Goal
Any attack on the bar can be set to fire by itself. A normal fight is comfortable to half-watch; a press always comes first.

## Steps
1. **Server and protocol.** `SetAutoAbilities { abilities }` (protocol 35, appended). When nothing pressed is ready, the first
   listed ability that hits, is unlocked, suits what is held, is off its wait and is paid for is used in place of the plain swing.
   While something is armed, auto spends no adrenaline. Not saved on the server. Tests first in `ability_tests.rs`.
2. **Client.** Right-click a slot: Use automatically / Use by hand. An auto slot shows a small A. Kept with the interface layout
   and sent on login and on change. Tests: UI smoke for the bar. Docs: `design/combat.md`.

## Risks
- Protocol change: full `studio check`, review of the diff.
- Balance: auto basics make fights faster than plain swings. Nothing is auto until the player sets it; revisit after play.

## Out of scope
Auto for heals and guards, conditions ("only under half health"), several bars, a dividing line on the bar (the other shape in `vision.md`).

## Checking
`studio check`, `studio godot scripts|ui|gallery|world`, then the user fights a dog with two slots on auto.

## Log
- 2026-12-16 both steps built: 5 server tests, UI smoke test, full check, diff reviewed (auto is in the world digest, nothing saved server-side).
