---
status: playtest
milestone: m4
depends: []
updated: 2026-12-16
---

# Settings rework, with graphics quality

Status: playtest. Built as planned: docked left, High by default. Waiting for the user to play with it.

## Goal
A settings menu you can find things in, where changing a graphics setting shows you what it does at once. The effects
from the F10 experiment become ordinary settings.

## Today
A 900x600 window over the middle of the screen, mostly empty, hiding the very thing a graphics setting changes. Camera
speed is under Graphics, the F1 figures under Display, keys are one long ungrouped list, explanations are tooltips only.

## New shape
A slim panel docked to one side, the game live beside it. Four pages:
- **Graphics**: preset (Low, Medium, High, Ultra; Custom once you touch anything), then
  - Lighting: bounced light, lamp shadows (off / few / many), sun shadows (off / normal / soft), ambient occlusion
  - Atmosphere: light in the air, bloom, film colours
  - Image: reflective puddles, anti-aliasing, render resolution
  - Screen: full screen, VSync, frame limit, and the live fps
- **Interface**: scale, window opacity, click-through messages.
- **Controls**: camera speed, then keys grouped as Movement, Camera, Abilities.
- **Accessibility**: as today. **Developer** stays for dev builds and takes the F1 figures.

## Steps
1. **Quality as data.** `ultra.gd` becomes a quality applier: each effect on and off by itself, presets as tables of
   values. Tests: every preset applies and fully restores, old `settings.cfg` loads (shadows off stays off). Docs: `maps.md`.
2. **The panel.** Docked shell and the four pages, existing settings moved over unchanged. Tests: UI smoke for every
   page and control, at 100% and 150% interface scale. Docs: `interface.md`.
3. **The Graphics page.** Presets and toggles, saved per computer, one line of explanation under each and a cost mark
   (light / medium / heavy). F10 becomes "flip between your preset and Ultra". Tests: UI smoke, Custom detection.
4. **Honest costs and presets.** Measure each effect alone on the GTX 1070 and set the cost marks and what Medium and
   High contain from the numbers. Docs: the table in `design/maps.md`.
5. **Your pass.** Screenshots of each page, then you play with it.

## Your calls (my recommendation first)
- **Where the panel sits.** (a) Docked left, game live beside it. (b) Docked right. (c) Stays a centred window.
- **What a new player gets.** (a) High: today's look plus the cheap extras (film colours, bloom), if step 4 confirms
  they hold 60 fps. (b) Exactly today's look, everything new is opt-in.

## Risks
- Some effects cost a short hitch the first time they are switched on (shaders compiling). Acceptable in a menu.
- Film colours change the palette of the whole game, so it goes in a preset only after you have seen it in daylight areas too.
- No saves, protocol or game logic touched.

## Out of scope
Sound settings, colour-blind palettes, gamepad, per-character settings.

## Checking
`studio godot scripts`, `ui`, `world`; `studio check --changed`; a screenshot of every page.

## Log
- 2026-12-16 Approved and built. Measured: puddles and anti-aliasing 2x are nearly free and went into High; film colours and light in the air are cheap too but change the look everywhere, so they wait for the user's eye.
