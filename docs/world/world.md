# World, tone and writing

Proposed; refine with the user. The first area is `junction.md`. The whole world (map, regions, travel, factions, build
order) is `world-map.md` and the files it links; its frame was settled on 2026-12-09, names come region by region.

## World, lore and tone
Write the world bible in `docs/world/` as it grows. Starting proposal:

- **Setting:** decades after a cascade of climate, economic and network collapses. Some cities walled
  themselves off and grew into corporate megacities. Elsewhere, people rebuilt smaller, stranger societies, and
  nature took back what was abandoned.
- **Region sketch** (names TBD; each needs its own architecture, palette, factions, economy and tone):
  - **A corporate megacity**: vertical, layered (spires, mid-levels, undercity). The only place with
    heavy neon. Tone: drama plus corporate satire.
  - **A second, very different city**: e.g. a brutalist, orderly, surveillance-heavy arcology. Clean and
    unsettling. Tone: satire of bureaucracy.
  - **Rust-belt towns and dead suburbs**: salvage yards, rail junctions, small-town politics. Tone:
    grim but human, dry humor. **Good starting region.**
  - **Overgrown forest**: highways swallowed by trees, hunters, hermits, a cult or two. Little tech.
  - **Drowned coast**: flooded districts, stilt villages, fishing, smugglers.
  - **Farmland co-ops**: hydroponic greenhouses and old-world fields; fragile, hopeful. Tone: warmth
    with tension.
  - **Dust plains**: salvage caravans, wind farms, raiders.
  - **Quarantine zone**: hazardous, high-level, the dangerous frontier.
  - **The old metro**: underground network linking regions; travel, dungeons, secrets.
- **Factions** (examples): corporations, city authorities, fixers, salvage unions, co-op farmers, cultists,
  raiders, the remnants of an old-world government.

### Visual direction (RS2/HD-era stylized 3D)
The full direction is `art-direction.md`; this is the short of it.
- **Neon salvage frontier.** An advanced civilization collapsed; people live in its remains, repairing and
  cannibalising. Cyberpunk here is advanced technology plus social decay, not a colour scheme.
- **Three technology layers in every place:** dead (rust, broken screens), repaired (generators, terminals, patched
  power) and functioning (rare, clean, valuable). The contrast is the art.
- Simple, readable models with modest poly counts; strong silhouettes; stylised, not photoreal.
- Lighting carries the mood: local pools with dark between, emissive technology, fog, weather, a day/night cycle.
  Amber is human light, cyan is working tech, magenta is the City and the underground, acid green is bio, red is hazard.
- Palette and weights: `art-direction.md` (70% environment, 20% practical warm light, 10% saturated tech accent).
- Readability beats realism. Interactable objects must stand out from scenery.

## Quests and dialogue
- Quest journal: not started, started, complete. Quest points, requirements (skills, quests, items) and
  rewards (XP lamps or direct XP, unlocks, items).
- Dialogue: NPC portrait with speaker name, branching options, skill-check options ("[Infiltration 30] Pick
  the lock"), and remembered choices via vars.
- Writing standard: short lines, a distinct voice per NPC, the region's tone (above), no exposition dumps. Humor is
  dry and character-driven.
