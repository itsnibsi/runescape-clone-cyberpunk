# Market town (prototype)

The next place, from `../vision.md`. **Status: a look test only, and the art-direction pilot** (2026-12-20): the
first place that must read as the neon salvage frontier, not a frontier village. Nothing here is in the game, and
names, story and layout are the user's to decide.

## See it
```powershell
& $env:GODOT --path client res://dev/street_corner.tscn
```
Click to walk (Shift runs, at the game's speeds), right-drag to look around, scroll to zoom, R toggles the rain, Esc quits.
Look up over the roofs for the landmark.

## What it tests
- **Real scale.** Two storeys at 3 m each, 7-10 m frontages, 8-9 m streets, 7.6 m lamps (see `review-2026-12-16.md`).
- **Enclosure.** Buildings face the street and make its walls. Streets meet off square and no two houses share an angle.
- **Repaired, not ruined.** Brick below, patched plaster above, tin where the plaster gave up, roofs of odd sheets.
- **Light does the work.** 7 pm in the rain: sodium lamps, lit windows, strung bulbs, and one cyan thing that works.
  Neon is an accent, not the base.
- **The landmark.** A broken arc of hull far off in the haze, with one light on in it that nobody can explain.

## The art-direction pass (2026-12-20)
From `art-direction.md` and `../plans/2026-12-20-art-direction.md`. Same camera and roughly the same building placement, so the pair is a direct before and after.
- **Three technology layers on one street:** something dead, something repaired, something still working and valuable.
- **The street-level landmark:** the old substation or transformer in the square, cables running from it to the stalls and houses, and at least one stall lit because of it. The broken arc stays the skyline landmark; this is the one you can walk up to.
- **Salvage, not fantasy market:** salvage and electronics vendors, containers, batteries, e-waste, fuel drums, a generator, floodlights on poles; wooden stalls only where they still make sense.
- **The palette:** amber human light, cyan working tech, red hazard; roughly 70/20/10.
- **Read it from a screenshot:** if it needs a caption to say cyberpunk, it is not done.

`pilot-street-before-after.png` is the composition study: the same camera and the same shells, before and after the salvage layer, with detail crops. It is a look study, not the game and not a layout decision; the point is the contrast between the warm human layer and the one working cyan machine.

## Pilot street, frame by frame (storyboard review, 2026-12-20)
Same camera, same shells as the §2 market frame. Order is priority: light and ground first, props second,
new models last. The pilot image's substation cyan spill washes a whole wall; pull it back to busbar seams
and a ground pool of about 3 m.

1. **Frame-wide (first):** kill uniform orange ambient for a cold base (`#2E3B47`); retint ground to cold
   asphalt `#2B3036` with puddle/oil decals; darken 30-50% of windows; warm interiors `#FFC98A` at about 60%
   with mullions, none blown white.
2. **Foreground:** move the centre wooden stall to the left edge, angled about 30 degrees; replace the string
   lights with caged work lights over the stalls. Bottom-right corner: generator + battery bank framing the
   shot, its cable leaving frame — the viewer's first answer to "why is it lit?"
3. **Midground:** substation at the left-mid edge of the square (cyan seams only); overhead cable bundles
   (three strands minimum) from substation to stalls and right-hand houses; terminal against the right
   shopfront wall; vending machine recessed in that doorway. People: technician at the generator, vendor
   with a prosthetic forearm at the one lit stall, one civilian with a visor band crossing the square.
4. **Background:** roof tech on every shell (AC box, dish, vent, small solar panel); comms mast silhouette
   above the roofline centre-left; a dead loco or crane silhouette far right; the broken arc kept, dimmer,
   one small cyan dot.
5. **Edges and signs (last):** kerb/drain line and cable-trench covers along the fronts; e-waste, spool and
   drums low in corners only; the holo sign gets cyan glyphs and an edge (one lit sign per street), a dead
   faded sign opposite. Centre stays clear so clickables read.

Pass bar: the five screenshot tests in `art-direction.md` > Screenshot tests, shot from this camera.

## The first live salvage pass (2026-12-20)
The market in `outskirts.tscn` now has 14 salvage objects from the new kit: the substation on the canal edge, a power pole, a terminal, a vending machine, a battery bank, a generator, a floodlight, a holo sign, an e-waste pile, a broken robot, a fuel drum, warning signs, a tarp stack and sandbags. The glowing ones have `.tscn` wrappers with coloured lights, so they light the ground they stand on. It is a first pass, not the full pilot: the layout around the stalls is unchanged, and the props are placed at the edges of the square. `market-salvage-pass.jpg` is the in-game square after it.

## The pilot pass (2026-12-20, Phase 2)
The frame-by-frame order above, applied to the pilot street (`street_corner.tscn`) with the same camera and the
same shells, in `client/dev/street_corner.gd`:
1. **Frame-wide:** sky and ambient are cold blue-grey (`#2E3B47`), the sun is a weak blue-grey key, the ground is
   asphalt `#2B3036` paving with puddles and oil, 42% of front windows get a dark pane (`#151A1F`), and every
   house/shop/lamp glow is dimmed to warm interior `#FFC98A` at about 60%. Only shopfronts spill a warm pool.
2. **Foreground:** the centre stall moved to the left edge, turned about 30 degrees; the string lights are gone,
   replaced by caged work lights (one over the moved stall, one over the red stall, one on the right shopfront);
   the generator + battery bank pair sits in the foreground right with a pilot light and a ground cable leaving frame.
3. **Midground:** the substation at the left-mid edge with cyan confined to busbar seams and a 3 m pool; three-strand
   overhead bundles from substation to stall and house, pole to shop; the terminal and vending machine on the right
   shopfront; the wrappers' lights retuned (`salvage_substation.tscn` 10 m wash to 3 m, the holo sign's magenta to cyan).
4. **Background and edges:** roof dish, roof AC, meter panel, junction box, solar on a background roof, comms mast
   with a red beacon above the roofline, one lit glyph sign and a dead faded one opposite.

`market-pilot-before.png`, `market-pilot-after.png` and the side-by-side `market-pilot-before-after.png` are the pair.
Verdict against the five screenshot tests: **1 pass (weakest)** - it reads as a cold settlement lit by salvaged
electrical tech, no village/cozy/desert cues left, but wood and rust still carry some shells; **2 pass** - the
substation, the powered stall and the vending/terminal are namable at distance; **3 pass** - dead (grey sign, unlit
lamp, dark windows), repaired (generator, stalls, cables), functioning (the substation's sealed seams, the terminal);
**4 pass with a caveat** - every pool has a visible fixture and the overhead cable lands on the shop, but the
generator's ground cable leaves frame before it lands; **5 pass** - amber practical light, cyan confined to
seams/screens, red only as dots, magenta zero.

## The layout re-plan (2026-12-20)
The first pilot pass was crowded and arbitrary (props scattered over the square). It is now planned on
`blueprints/market-square.svg`: the same shells and camera, but the street logic of a real corner first.
- **Streets:** a 6 m carriageway, a 5 m side lane meeting it, a market footway on the north frontage and a
  shallow south footway. Kerbs bound both roads; gullies sit on the kerb; a cable-trench line follows the frontage.
- **Market row:** three stalls on one line on the south edge between the two houses (x -4.5, -0.5, 3.5 at z 7.8),
  1 m apart, **facing the street** (their open front to the north), with a 3.3 m customer aisle to the cart route
  and 1 m of walk behind them to the houses. Only the hero stall is lit, by a caged fixture.
- **Utility compound:** a 6.5 x 4.0 m fenced yard with one gate in the north-west corner, holding the substation
  (cyan seams only, 3 m pool) and the comms mast with its beacon.
- **Generator + battery** stand behind the market row they feed, against the south houses; a short ground duct
  runs to the hero stall's post.
- **Power:** two short circuits, not one long span: the compound feeds the ochre shop wall, and the corner pole's
  crossarm feeds the teal shop and the south house. Every span is anchored at both ends on a structure; no
  bundle rests on a stall canopy or hangs unconnected.
- **Props against frontages:** terminal and vending at the right shopfront, one lit glyph sign and a dead one
  opposite, roof tech on the shells.
- **Lamps only at the square's edges and up the lane** (never in the market strip or in front of a stall),
  arm over the road.
- **Clutter in service corners only:** under the stalls, by the compound, against the south wall.
- Section A-A and the planning notes are on the sheet; the numbers come from standard market-street guidance
  (2.4-3 m clear path, stalls in the furniture zone, a vendor back zone).

## Checked, not eyeballed (2026-12-20)
After a round of notes on the first re-plan (lamps in the street, elliptical puddles, smoke off the chimney,
stalls over shopfronts, cables lying on stalls), the pilot scene now validates itself instead of relying on a
screenshot:
- **`--check`** runs 21 clearance rules on the built layout and prints PASS/FAIL for each: frontage walk (3 m
  minimum per stall), customer aisle (2.4 m), lamp placement (out of the market strip, 2.5 m off a stall),
  overhead cable ends anchored within 1.5 m of a structure, ground ducts continuous and on the ground,
  generator off the cart route and 1.8-6 m from the stall it serves, stall gaps 0.8-1.2 m.
  `PLAN_CHECK: OK (21 rules, 0 failed)` is the current state. A rule that cannot apply says so ("no shop in
  front of it") rather than passing on a sentinel number.
- **`--plan`** renders an orthographic, evenly lit top-down view with an overlay on it
  (`docs/world/market-pilot-plan.png`): a 5 m grid with coordinates, the street zones tinted (market square,
  frontage walk, cart route, utility compound, side lane), the numbered stalls with their open fronts,
  the overhead bundles and ground ducts, cable supports, lamps, the generator/battery, a north arrow, a scale
  bar and a legend. It is meant to be held against the blueprint.
- **The fixes behind it:** lamps left the market strip; puddles and oil are irregular meshes, not scaled discs;
  smoke starts at each house kit's real chimney cap (local `w*0.45, ridge+1.5, -d*0.35`); the stall row moved off
  the frontage; overhead cable spans are anchored on walls, the pole and the compound. The plan overlay now
  veils the paving back so the zones read, and the paving flags themselves have low contrast, so the street
  reads as worn asphalt rather than a chequerboard.
- **The market row sits on the south edge, facing the street** (the user's call), so at the pilot camera it is
  cut by the bottom of the frame: the near edge is only a few metres from the lens. The plan view is where that
  row is judged; the camera frame judges the light and the kit.

The live market (`outskirts.tscn`) is **not** re-laid yet: it already keeps its props at the square's edges and its
traders are tied to their stalls, so moving them changes collision, paths and anchors. That step waits until you
have read this sheet.

## Phase B acceptance sheet (2026-12-21)
Written before the corner is built, so "that is our game" cannot drift (`plans/2026-12-21-phase-b-street-corner.md`
step 1). The corner passes when **all four fixed cameras pass all five tests and the numbers are inside their lines**, and the
user, standing in it, agrees. Every shot is a plain command with no hand work; the same four are taken after each later
step. Until step 2 fixes the corner's tiles they use `--at=market`; step 2 replaces that with the corner's tile.

### The four cameras
Default camera is yaw 0, pitch 52, distance 14 (`camera_rig.gd`). Take each with `studio godot shot <absolute.png> --at=...
--no-ui --wait=4 [--cam=yaw,pitch,distance]` (the game is at night and in rain already in the market). Name the files
`target/shots/phaseb-<step>-c<n>.png`.
| Cam | What it judges | Flags |
|---|---|---|
| C1 street | The gameplay view walking the street: scale, enclosure, light, people | default camera, `--at=<corner>` |
| C2 stall | Standing at the lit stall in the rain: test 2 and 4, the powered stall, the vendor | `--cam=20,28,8 --at=<stall>` |
| C3 house | The final-standard house, close: surfaces, layers, windows, smoke, roof tech | `--cam=35,30,18 --at=<house>` |
| C4 skyline | Pulled back and low: the landmark on the skyline, the corner's silhouette | `--cam=0,14,40 --at=<corner>` |
The angles for C2 to C4 are first guesses: fix them once in step 2, then never change them (a moved camera hides a
regression). Add a mark in the commit message when they change.

### The five tests, per camera
From `art-direction.md` > Screenshot tests. A "pass" needs the person judging to be the user; I judge only the numbered
checks, and say that is what they are.
1. **2-second test.** User shown C1 for 2 s says "a settlement on old technology". Fail: village, desert, cozy, generic sci-fi.
2. **20 m in rain at 7 pm.** In C2 and C4: the landmark, the powered stall and one interactable are namable by shape or light.
3. **Which layer is that.** In C1 or C3: one dead, one repaired and one functioning object, by surface and light alone.
4. **If it is lit, find out why.** Every pool of light in C1 to C3 traces to a fixture and a source (cable, generator,
   substation) within 3 s. Checked against the plan view and `--check`, then by eye.
5. **Accent budget.** Measured, not judged: in each shot, cyan at most 5% of pixels, magenta 0, red only as dots (at most
   about 1%). Pixels count when saturation is at least 0.5 and value at least 0.4; cyan is hue 170 to 200, magenta 290 to 335,
   red 352 to 8 degrees, on the shot at 480 x 270 (a ten-line Pillow script; keep it in the log, not in `tools/`).

### The numbers
| Line | Limit | Where it is read |
|---|---|---|
| Frame time at 1080p, the game camera, in the corner | 60 fps on a mid-range card (16.7 ms), no hitch over 100 ms | `[perf]` and `[hitch]` lines of a debug run; `studio godot shot` prints frame cost |
| Lights in the square | at most 45 (`square_check.gd`); the corner's share is for step 5 to set from a measurement | `map_export -- --check --report` |
| Triangles in the square | at most 500,000, objects 1,500 | the same |
| People in the corner at once | 12 | `--plan` list, the scenario |
| Models past their footprint | 0 allowances (`ALLOWED_SLACK` is empty) | `map_export -- --check` |
| Layout rules | `PLAN_CHECK: OK`, 0 failed; `content-check --layout` no ERROR | `street_corner.gd --check` (until it runs on the live scene) |

### Baseline (2026-12-21, before any Phase B work)
`phase-b-baseline-market.png`: the live market, default camera, night and rain (`--at=market`). It is still the warm
look: amber string lights and amber ground, wooden stalls, nothing readable as working technology, five people in
frame, the substation only a dark box at the bottom edge. Tests 1 and 3 fail; test 4 fails (strung bulbs with no source);
test 5 passes by accident (cyan 0.04%, magenta 0%, red 1.0%). Square 2_0 holds 282 objects, 27 lights, 99,276 triangles,
well under the limits, so the budget is not the risk here: the look and the layout are. The pilot (`street_corner.tscn`) is the
target look; the distance between the two is what steps 2 to 7 close.

## The live corner, grey (Phase B step 2, 2026-12-21)
The west junction of the market (x 104..141, y 11..34) is re-laid on the blueprint's logic, in the game, with the
existing models and no new art: `phase-b-step2-c1.png` (the game camera) and `phase-b-step2-overview.png`
(pulled back). The user chose this site over the east plaza and the quay (`phase-b-corner-options.png`).
- **Street:** a 6 m carriageway (y 22..27), a 6 m north footway (y 28..33) with a 1 m strip against the frontage and a
  1 m kerb strip either side of the compound, and a south edge (y 11..21) for the market row and a walkable back zone.
- **North frontage** stays where it was (the railway at y 46 pins it); the ochre shop moved 1 m to line up with the clay house.
- **South frontage** moved 6 m south, against the canal (y 10 is water): the teal house and the clay shop. The bone shop
  that stood between them is gone, which opens the gap where the market row sits, as on the blueprint.
- **Market row:** the red and gold stalls and their tool and cloth traders, 1 m apart on y 19..21, open to the street, with
  the generator and battery pair at the east end of the row.
- **Compound:** the substation and a crate on the north footway (x 113..116, y 30..32); the power pole at the kerb at x 126..128;
  the terminal, the vending machine and the lit sign on the north frontage.
- **Lamps** on the north kerb (x 112, 123, 134), none in the market strip.
Where it **departs from the blueprint**, and why: the corridor is 13 m, not 15 (railway and canal), so the south footway is
2 m, not 3.5, and there is no separate customer aisle (the street is the aisle); the side lane is the existing 4 m lane at
x 107..110, not 7 m (widening it would move three more houses); the compound has no fence or mast yet (step 4); the
paving, light and people are untouched (steps 3 to 6), so the ground is still the old gravel and the grass where the south
houses stood. Checks: `server/tests/market_corner.rs` (5 tests on the shipped collision: carriageway, footway, houses, market
row, compound), `content-check --layout` clean, `world-doctor` clean, `studio check` and `studio check --godot` green.

## How it is made
- Buildings, stalls and the tall lamp are generated by `tools/blender/town_kit.py` (Blender, headless) into
  `client/models/town/`. Change a number or add a `house(...)` line and run the command in its docstring.
- `client/dev/street_corner.gd` arranges them. Paving, clutter, rain and the landmark are placeholder code in there.

## Not tested yet
Walking on tiles with real collision, interiors and roofs hiding when you go in, daytime, frame time with a whole town,
and how the gameplay camera copes with two storeys.
