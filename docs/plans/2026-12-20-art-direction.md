---
status: in-progress
milestone: m4
depends: []
updated: 2026-12-20
---
# Art direction: the neon salvage frontier

Status: the direction came from the user on 2026-12-20, after a full reassessment (the game reads as a frontier
settlement, not a cyberpunk post-apocalyptic world). Phase 0, the written direction, is done in this branch. The build
phases wait for the user's read and for the first settlement playtest.

## Goal
The game reads in a screenshot as cyberpunk post-apocalyptic - an advanced civilization collapsed, people living in
its remains - without losing the RuneScape-readable structure and without rebuilding every environment.

## The problem
Good bones (modular buildings, railway, open resource areas, RS-like interface) telling a rural-survival story:
wooden houses, warm lanterns, gravel paths, small industry, peaceful isolation. The advanced civilization the setting
is built on is almost invisible, and the palette is uniformly warm. The fix is the story the objects tell, the
lighting and the props, not more polygons.

## Principles
- Fix the story the objects tell, not the polygon count.
- Three technology layers everywhere: dead, repaired, functioning; functioning stays rare.
- Palette 70/20/10; amber is human light, cyan is working tech, magenta the City, acid green bio, red hazard.
- One street-level landmark per settlement, plus the skyline landmark.
- Cables connect things: if a building is lit, the player can find out why.
- Region-weighted: the Rust Belt is the frontier, the City is the payoff.
- Silhouette and readability first; stylised, not photoreal.

## The feedback, section by section
Unless another file is named, ">" means a section of `world/art-direction.md`.

| Feedback (2026-12-20) | What we do | Where it landed |
|---|---|---|
| 1-2. What is missing; a stronger identity | **Adopt the premise:** an advanced civilization collapsed and people live in its remains; cyberpunk is technology plus decay. Dense urban cyberpunk belongs to the City, not the frontier. | `world/art-direction.md` > The premise, Regions |
| 2. Three visual layers | **Adopt** as the core rule: dead, repaired, functioning; functioning stays rare. | > Three technology layers |
| 3A. The central settlement | **Adopt** in the pilot: substation landmark, cable runs, salvage market, containers, floodlights. Keep the existing layout where possible. | `market-town.md`, Phase 2 |
| 3B. The railway junction | **Adopt:** a working signal, dead stock and a dead loco. The automated freight is a lore proposal for the user. | `junction.md`, `backlog.md` |
| 3C. Farms | **Adopt:** old fields outside, hydroponics inside, industrial irrigation. | > The grammar of a place; Grainlands |
| 3D. Residential areas | **Adopt:** containers and prefab extensions, roof tech, cables. Pleasant Acres stays a suburb. | > Buildings and materials |
| 4. Palette and lighting | **Adopt** the hexes and 70/20/10; add red for hazard; shift the weighting by region. | > Palette, Lighting, Regions |
| 5. Technological props | **Adopt** as the prop kit, one at a time through the workbench. | `design/assets.md` > Prop kit |
| 6. Characters | **Adopt** as six families plus ordinary low-grade cybernetics. | `design/characters.md`, > People |
| 7. HUD and interface | **Adopt the recovered-OS framing, park the skin.** Keep the layout. | `design/interface.md` |
| 8. The map as storytelling | **Park** the overlays as progression; the per-region weighting is written. | `backlog.md` |
| 9. The setting affects gameplay | **Already the skill map** (Salvaging, Fabrication, Cybernetics, Netrunning...). New gameplay is parked. | `design/skills.md`, `backlog.md` |
| 10. Environmental storytelling | **Adopt** the vignette set. | > Environmental storytelling |
| 11. Faction identities | **Adopt as four visual families** over the existing factions, not new factions. | `world/factions.md` |
| 12. Sound design | **Park** until an audio pass. | `backlog.md` |
| 13. One polished vertical slice | **Adopt:** the market town is the pilot; nothing spreads until it is judged. | Phases 1-2 |
| 14. Three visual directions | **A, cyberpunk frontier** wins; B is the City later; C is a region flavour (heavy industry). | > Regions |
| 15. Five biggest changes | **Adopt** as the priority order. | > Priorities |
| 16. Preserve the RuneScape readability | **Adopt as a hard rule.** | > Silhouette and readability |

## Storyboard review (2026-12-20, second pass)
A senior-art-director review of the four boards, the pilot street and the live market frame. Verdict: the premise
and the three layers stand; the kit's surfaces and the composition were the weak points, not the models.
Decisions written into the owning docs:
- **Ground and light first** (cold asphalt/puddles, pools against dark, dark windows, no global orange),
  then cables and roof tech, then signs/screens, then people, then new props: `world/art-direction.md` >
  Priorities, Lighting, Palette (asphalt `#2B3036`, concrete `#6E7276`, pale composite `#C9CBC4`, warm interior
  `#FFC98A` added; 70/20/10 judged at noon, frontier night about 80/17/3).
- **Layers by surface** (dead = broken silhouette, repaired = mismatched parts, functioning = sealed + one
  emissive seam), built as material variants of one mesh; frontier mix about 60/35/5: `art-direction.md` >
  Three technology layers; `design/models.md` (readable at the game camera).
- **Kit:** the 20 ranked props in `design/assets.md` > Prop kit; most models exist, the work is variants,
  thickening (cable bundles) and placement.
- **Pilot street:** frame-by-frame priority order in `world/market-town.md`; substation cyan spill pulled back
  to seams and a ~3 m pool.
- **People:** the six worn-gear silhouettes and the 20 cm rule in `design/characters.md`.
- **Interface:** cyan restricted to a 1 px hairline on the active panel and tech readouts, dual familiar/mono
  titles, in `design/interface.md` > Look.
- **Pass bar:** the five screenshot tests and the risk guardrails in `art-direction.md` > Screenshot tests.

## Phases
0. **Docs.** `world/art-direction.md` plus the updates it lists. Done in this branch.
1. **Reference sheet.** 10 environment, 10 building, 10 prop and 5 character references, a material board and the
   palette. No new assets. **Written 2026-12-20: `world/art-direction-references.md` and six boards
   (`world/art-direction-board*.png`), for your review.**
2. **The pilot: the market town, redesigned in place.** Same camera, roughly the same building placement. Change
   materials, roofs, lighting, props, signs and electrical infrastructure; add the substation landmark and cable runs;
   one stall lit because of it. Before and after from the same camera. **First live pass 2026-12-20:** 14 salvage
   objects placed in the market (`outskirts.tscn`), the glowing ones lit; the stall layout is unchanged.
   **Pilot frame pass 2026-12-20:** the frame-by-frame order in `market-town.md` applied to
   `street_corner.tscn` (cold light, dark windows, caged work lights, moved stall, generator pair, seams-only
   substation, three-strand bundles, roof tech, mast, glyph and dead signs); before/after and the test verdict
   are in `market-town.md` > The pilot pass.
   **Layout re-plan 2026-12-20:** after a note that the pilot square was too crowded, the corner is planned on
   street logic in `world/blueprints/market-square.svg` and the pilot scene rebuilt to it (`market-town.md` >
   The layout re-plan). The live market waits for that sheet's approval.
3. **The salvage-tech kit.** 20 to 30 reusable props, one at a time through the workbench: generator, transformer,
   battery, power pole, junction box, terminal, vending machine, antenna, container, camera, pipe, holographic sign.
   **Started 2026-12-20: 26 models in `tools/blender/salvage_kit.py`, `client/models/salvage/`, defined in
   `content/data/objects/salvage.toml`; boards `world/art-direction-board-salvage.png` and
   `art-direction-board-salvage-details.png`.** Measured: 96 to 1,036 triangles a model, 9,096 in total, at most two
   materials each (solid plus glow).
4. **People.** Silhouettes for the six families, faction uniforms, low-grade augmentations — the first build
   list (worn gear on the existing builds, 20 cm rule) is in `design/characters.md`.
5. **The interface skin.** Keep every panel and layout; restyle as recovered tech — specification (cyan hairline
   on the active panel only, dual titles) in `design/interface.md` > Look.
6. **Environmental storytelling.** The vignette set, placed in the town and along the Line.
7. **Look into progression.** Settlement power, cybernetics, salvage loops: only what a plan picks up.

## Done when
The market town, from the same camera, reads as cyberpunk post-apocalyptic without a caption — it passes the
five screenshot tests in `world/art-direction.md` > Screenshot tests — and the kit is reused in
Brakeman's Cross, Cokeworks and Pleasant Acres without redoing them from nothing.

## Out of scope (parked in `backlog.md`)
The dense City look, the full UI reskin, character customisation and augmentations as a system, audio, map overlays as
progression, and any new gameplay (power management, cybernetics progression) until a later plan takes it.
