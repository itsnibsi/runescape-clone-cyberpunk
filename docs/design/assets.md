# Art, audio and assets (zero budget)

Look and palette: `docs/world/world.md`. Maps and pieces: `maps.md`.

## Assets and art pipeline
- **Every asset belongs to one of the three technology layers** (`../world/art-direction.md`): dead, repaired or
  functioning. It shows in the material, the condition and the light, and the functioning layer stays rare.
- **Placeholders must look legit**, not grey cubes. Use simple modeled kits with color and material that
  convey the intended shape and palette.
- **Primary sources: CC0 or free-with-permissive-license packs**, e.g. Kenney, Quaternius, Poly Haven and
  ambientCG (textures/HDRIs), and OpenGameArt (check each asset's license). Mixamo animations are free to use
  in games but not CC0, so don't redistribute raw Mixamo files.
- **Every third-party asset is logged** in `client/assets/third_party/THIRD_PARTY.md` with source URL,
  author, license, and any changes we made. No exceptions; CI fails on unlisted files under
  `client/assets/third_party/` (`content-check` does this).
- **Generate procedurally only where it makes sense:**
  - Item icons rendered automatically from 3D models (consistent angle, lighting and outline).
  - Material and color variants for gear tiers (e.g. scrap → steel → composite → nanoweave).
  - Decals (graffiti, signage, posters with in-world text), grime and wear masks, noise textures.
  - VFX: hitsplats, sparks, smoke, hacking effects.
  - Optionally vegetation variation (tree and bush variants).
- **Areas are designed and built by hand.** No procedural world generation. Each area gets a short design
  doc (purpose, level range, skills present, landmarks, NPCs, tone) before it is built.
- **Characters:** one shared humanoid skeleton so animations retarget; modular body parts and equipment
  attachment points (head, hands, back, weapon sockets).
- **Audio:** CC0 sound effects and music to start (logged the same way); an ambient zone system per region.

## The neon kit
The world's models since 2026-12-22: seven kits in `client/models/neon/` (tower, street, town, works, machines, people,
wild), all built by scripts from shared pieces and five shared materials: `neon-kit.md`. Use these before any older model;
`content/data/objects/neon.toml` has a key for each. `studio art neon [kit]` rebuilds them.

## Prop kit (the salvage-world set)
The reusable props that make a place read as living inside a collapsed civilization. Built or cleaned once, used
everywhere. Priority order is `../world/art-direction.md` > Priorities; one prop at a time through the workbench
(`models.md`), never a whole kit approved as a batch.

Ranked kit (storyboard review, 2026-12-20). Most models already exist in `client/models/salvage/` (defined in
`content/data/objects/salvage.toml`); the remaining work is mostly material variants, thickening and placement,
not remodelling. Each key prop needs dead / repaired / functioning material variants (same mesh).

| # | Item | Silhouette + light | Where it goes |
|---|---|---|---|
| 1 | Cable bundles + wall conduit | Sagging 3-strand arcs ≥10 cm across against sky; no own light | Overhead on every street; generator to buildings |
| 2 | Cold ground set: asphalt, puddle, oil stain, painted line, kerb/drain | Flat; puddles mirror amber/cyan | Settlement floors; replaces warm bare ground |
| 3 | Screen materials: dark cracked glass, cyan glyph blocks, amber-edged terminal | Small emissive glyphs, never blank white | Terminals, vending, ads, med bay |
| 4 | Substation (+fence, cyan-seam variant) | Gantry + busbars; cyan confined to seams, ~3 m spill | One per settlement, at the edge of the square/street |
| 5 | Power pole + transformer | Tallest thin silhouette, insulators | Street spine; cable anchor |
| 6 | Generator + battery bank (placed as a pair) | Blocky, chimney, fan; one amber pilot light | Behind stalls/houses; the visible source of the light |
| 7 | Roof-tech cluster: AC box + fan, vent stack, dish, whip antenna, mini solar | Small boxes breaking the cottage roofline | Every repaired building, 1-2 items per roof |
| 8 | Junction and meter boxes | Chest-height wall boxes, conduit up and down | Street-facing walls |
| 9 | Terminal (stand and wall variants) | Human-height post, cyan glyph screen | Corners, clinic, ticket office |
| 10 | Caged work light / tube light (floodlight reskin) | Bare fixture, hard amber pool | Under awnings; replaces string-light grammar |
| 11 | Vending machine | Tall box, warm interior sliver | Recessed in a doorway, never freestanding |
| 12 | Container shop unit | Ribbed box, cut window, light inside | Market edges; makes street walls |
| 13 | Camera pole | Thin pole, one cyan/red dot | Junctions and checkpoints only |
| 14 | Scanner arch | Doorway frame, cyan top bar | Clinic door, checkpoint, City entry |
| 15 | Holo/ad sign (dead faded + one lit variant) | Glyph panel on a bracket | Above shops; dead versions common, lit rare |
| 16 | Solar array (dark reflective material) | Tilted slab grid | Roofs, siding and solar-field edges |
| 17 | Water tank / comms mast | Landmark silhouette; mast one red dot | Settlement edge, visible on entry |
| 18 | Server rack (emissive-dot material) | Tall dark slab, dot grid | Data centre, bank vault |
| 19 | Med bay | Bed, lamp and clean column, cyan screen | Clinic, visible through the doorway |
| 20 | Dead filler: broken robot, e-waste, cable spool, fuel drum, warning signs | Low silhouettes, no light (robot: one dying red dot) | Edges and corners; density without hiding clickables |

People items (prosthetic forearm, visor band, jaw plate, spine port, pack, badge) are listed in `characters.md`.

## Where files go
- Imported assets: `client/assets/third_party/` (inside the project so Godot can load them).
- Our own models are built by the scripts in `tools/blender/` and land in `client/models/` (`models.md`).

## Dressing a place (the recipe)
From the market corner the user approved on 2026-12-16. All of it is loose scenery in the map files (`maps.md`); props
come from `tools/blender/town_kit.py`.

- **Against every wall, something.** Along a house front, a prop every 1.5 to 2 m, turned up to 18 degrees, doors left clear.
- **The ground is never one texture.** Broken paving in front of doors, then flat patches every 2 to 4 tiles (weeds,
  puddles, debris, cinders, soot), each turned and scaled differently.
- **Light in pools with dark between.** A warm pool under shop windows and lanterns, not an even glow.
- **Flat and small things never block.** What does block sits with its back to something, 4 tiles or more from anyone's
  post or route, off main paths, and never splits the free tiles around it. `content-check` and the world test catch mistakes.
- **Each place has its own clutter.** Market: trade (crates, sacks, baskets). Brakeman's Cross: a railway that stopped
  (sleepers, scrap rail, packed luggage, weeds). Cokeworks: the work (coal, barrows, soot, embers).
- **Order is a choice too.** Pleasant Acres is not loose at all: every house gets the same gnome in the same place.
- **Give every street its technology layers.** At least one dead thing, one repaired thing and, in a settlement, one
  thing that works and matters (a light, a terminal, a pump). Cables connect them (`../world/art-direction.md` >
  Cables as composition).
- **One landmark you can see from the edge.** A substation, mast, water tower or lit sign; it tells you where you are.
- **Accents mean something.** Cyan only on working tech, amber on human light, red on hazard; never a rainbow.
