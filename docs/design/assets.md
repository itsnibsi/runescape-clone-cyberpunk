# Art, audio and assets (zero budget)

Look and palette: `docs/world/world.md`. Maps and pieces: `maps.md`.

## Assets and art pipeline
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

## Where files go
- Imported assets: `client/assets/third_party/` (inside the project so Godot can load them).
- Our own source files (`.blend` etc.): `assets/source/`.

## Dressing a place (the recipe)
From the market corner the user approved on 2026-12-16. All of it is loose scenery in the area's scene; props come from
`tools/blender/town_kit.py`.

- **Against every wall, something.** Along a house front, a prop every 1.5 to 2 m, turned up to 18 degrees, doors left clear.
- **The ground is never one texture.** Broken paving in front of doors, then flat patches every 2 to 4 tiles (weeds,
  puddles, debris, cinders, soot), each turned and scaled differently.
- **Light in pools with dark between.** A warm pool under shop windows and lanterns, not an even glow.
- **Flat and small things never block.** What does block sits with its back to something, 4 tiles or more from anyone's
  post or route, off main paths, and never splits the free tiles around it. `content-check` and the world test catch mistakes.
- **Each place has its own clutter.** Market: trade (crates, sacks, baskets). Brakeman's Cross: a railway that stopped
  (sleepers, scrap rail, packed luggage, weeds). Cokeworks: the work (coal, barrows, soot, embers).
- **Order is a choice too.** Pleasant Acres is not loose at all: every house gets the same gnome in the same place.
