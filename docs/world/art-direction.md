# Art direction: the neon salvage frontier

From the user's 2026-12-20 reassessment of the game's look: it read as a low-poly frontier settlement or cozy
survival game rather than a cyberpunk, post-apocalyptic MMORPG. This is the one file for how the
world should look. `world.md` keeps tone and lore, `../design/assets.md` the pipeline, `../design/models.md` how a
model is made. The Phase 1 reference sheet is `art-direction-references.md`. Names and places are the user's.

## The premise
Advanced civilization collapsed decades ago. Its infrastructure is still everywhere: rail, factories, power grids,
data centres, masts, machines that still run. People live inside the remains, repairing, stealing and cannibalising,
and build settlements around whatever still gives power, water or protection.

**Cyberpunk here is advanced technology plus social decay, not a colour scheme.** The technology is old, unevenly
distributed, valuable and dangerous. The decay is visible in who has it and who does not.

## The diagnosis (2026-12-20)
The environments have a good foundation: modular buildings, railway, open resource areas, a RuneScape-like interface.
What they communicate is a rural settlement: wooden houses, warm lanterns, gravel paths, small-scale industry,
peaceful isolation. Those are fantasy and survival cues. What is missing is evidence of the advanced civilization
that came before, and the inequality that followed it.

Storyboard review (2026-12-20) added: warm pale ground with no road/kerb/drain hierarchy reads as desert
floor; an empty skyline gives no background layer; every window lit at once reads dollhouse, not lived-in;
blank white screens read placeholder; and no large-scale cue (loco, truck, gantry) sets the civilization's scale.
Ground, light and cables are fixed before new models.

**Do not rebuild everything.** Change what the objects say, and where the light comes from.

## Three technology layers
Every place mixes them. The contrast is the art.

| Layer | How common | Condition | Light | Materials | Examples |
|---|---|---|---|---|---|
| **Dead** | common | rusted, broken, abandoned | none, or a dying red or amber indicator | rust, concrete, faded paint, shattered glass, exposed wire | derelict locos, dead screens, broken robots, collapsed gantries, dead factories |
| **Repaired** | common in settlements | patched, mismatched, kept alive | amber (human), a little cyan | corrugated steel, tarps, salvaged panels, batteries, conduit, welded brackets | generators, rewired lights, terminals, solar arrays, water tanks, improvised cybernetics |
| **Functioning** | rare and valuable | clean, sealed, humming | cyan (corporate and tech), acid green (bio), magenta (network and nightlife) | white composite, glass, brushed metal, holograms | security scanners, surgical machines, AI infrastructure, holographic interfaces, high-tech weapons |

Rules:
- Every populated place shows at least two layers; the best show all three in tension.
- The rare layer must stay rare. If everything works, nothing is valuable.
- One object can carry the story: a broken station with one working identity scanner; a shack with a corporate
  security terminal; a clinic of rust around one machine nobody understands.
- Tell the layer through material and light, not through a label.
- **Read by surface, not colour alone:** dead = broken silhouette (tilted, missing panel, cracked dark glass);
  repaired = mismatched parts (three materials on one prop, exposed cable); functioning = sealed smooth shape
  with one emissive seam or screen. Build each key prop in all three material variants (same mesh, swapped
  materials) rather than modelling three versions.
- **Mix by count:** frontier about 60 dead / 35 repaired / 5 functioning; the City inverts it.

## Palette
Base environment:

| Colour | Hex | Role |
|---|---|---|
| Charcoal | `#20252B` | deepest shadow, screen faces |
| Asphalt | `#2B3036` | settlement ground, roads (never wilderness soil) |
| Concrete | `#6E7276` | kerbs, slabs, patch bases |
| Steel | `#394047` | structural metal, concrete in shade |
| Rust | `#59483D` | dead metal edges and streaks (never whole ground or buildings) |
| Dusty green | `#68705B` | vegetation, patina, faded industrial paint |
| Pale composite | `#C9CBC4` | functioning shells only, small shapes (never frontier-large) |

Technology and light:

| Colour | Hex | Means | Never |
|---|---|---|---|
| Cyan | `#00D9D0` | working electronics, terminals, corporate tech, clean power | as general decoration |
| Acid green | `#C7FF48` | biological tech, toxic growth, scavenged instruments, hydroponics | in a corporate-clean place |
| Magenta | `#F05BCE` | nightlife, underground markets, ads, the City, certain factions | in the wilderness or a dead place, except one far sign |
| Amber | `#FF9D43` (sodium street light `#FF8C38`) | human settlement light, old industry, improvised power | as a "tech" colour or screen colour |
| Warm interior | `#FFC98A` | lit windows and interiors at about 60% intensity, with mullions or shelf silhouettes | blown white |
| Red | `#E04A3A` (ours) | hazards, hostile systems, warnings, quarantine | as a mood wash |

**Weighting (a guide, not a formula):** about 70% restrained environmental colour, 20% practical warm lighting and
10% saturated technological accent, judged by surface area at noon. At 7 pm the frontier reads closer to 80/17/3
by lit area, because emissives dominate a dark frame. Regions shift it (below). One saturated accent in a view is
usually enough; two when they tell a story (the amber shack, the cyan scanner). Cyan is an enclosed object at
2-5% of frame pixels with spill radius about 3 m, never a room wash; magenta and cyan never share a frontier view.

The interface keeps amber for selection; the world uses amber for human light.

## Lighting
- **Local, not global.** Pools of light with dark between them; a warm pool under a shop window, not an even glow.
  Lit ground about 30% of a settlement frame, with dark gaps wider than the lamps.
- **Cold base light.** Ambient/sky is desaturated blue-grey (about `#2E3B47`); orange comes from fixtures, never
  from global light. Sodium `#FF8C38` is street light; warm interior `#FFC98A` is windows and rooms.
- **Dark windows are a rule.** 30-50% of windows in any street are unlit (`#151A1F`); all-lit reads dollhouse.
- **Contrast is the point.** Lit and unlit areas; the dark is what makes the light mean something.
- **Emissive technology.** Screens, indicators, busbars, holograms: small and purposeful, always in a housing.
  Cyan spill radius about 3 m; screens show glyphs or cracked dark glass, never blank white.
- **Subtle atmosphere.** Cool grey-blue fog and haze (it catches light, it does not tint orange), drifting dust
  or smoke, light in the air (the existing effect), rain and wet reflections: puddle and oil decals stretch
  amber/cyan vertically on asphalt.
- **Light pollution** around industrial and corporate areas: a dome or band of colour on the horizon.
- **Occasional failure.** One flickering or stuttering lamp per street at most, a rolling screen; never so much
  that it hurts readability.
- **Darker outside settlements.** The wilderness is dark; settlements are islands of light.
- **A landmark is identifiable by its light from a distance:** the signal box, the transformer, a mast, the arc, the Stack.
- **Readability first.** Interactables are lit or outlined; never hide a quest object in darkness.

## Buildings and materials
- **Shells:** concrete, corrugated steel, shipping containers, prefab panels, brick with patches, timber where timber survives.
- **Repair grammar:** brick below, patched plaster above, tin where the plaster gave up, salvaged sheets on the roof.
- **Roof tech:** antennas, dishes, solar panels, water tanks, vents, AC units, cable anchors.
- **Walls:** junction boxes, conduit, meters (some still counting), warning stickers, exposed busbars, patched holes.
- **Ground:** cracked asphalt, industrial concrete, gravel, packed dirt, weeds through it, puddles, oil stains.
- **Extensions:** lean-tos, scaffolding, container add-ons, upper floors on props, stairs nailed on.
- **Contrast beats uniformity:** a wooden shack with an advanced terminal is more interesting than a fully futuristic
  house. Add technology to primitive structures, and wear to advanced ones.

## Cables as composition
Cables are one of the cheapest and strongest ways to make a place read as technological.
- Overhead between buildings, along walls, coiled at poles, hanging in loops, disappearing into a cellar, culvert or the ground.
- They connect things: generator to building, building to stall, stall to the vendor who needs power. If a building is
  lit, the player should be able to find out why.
- **Thick enough to see:** overhead runs are bundles of at least three strands, about 10 cm across, or they vanish
  at gameplay distance; wall conduit bundles read at street level. Thin single lines are detail, not composition.
- A power pole is a landmark: transformer, insulators, sagging lines, a warning sign.
- Cables are the settlement's visible nervous system; use them to tie a primitive building into the world.

## Silhouette and readability (the RuneScape rule)
RuneScape's strength is that the world is understandable: a building, resource, NPC or object is recognisable from a
distance. Keep that.
- Strong, chunky silhouettes; stylised, not photoreal.
- One idea per prop. A mining resource looks like a mining resource; a bank stands out; a quest NPC is findable.
- Shape language: containers are boxes, generators are blocks with a chimney and a fan, masts are vertical, terminals
  are human-height with a screen, cargo is stacked rectangles.
- Interactive things must beat their background in shape, colour or light.
- The test: can you name it at 20 m in the rain at 7 pm?
- No clutter that hides the clickable. The world can be dense, but the interactive must be clear.

## The grammar of a place
| Place | Dominant layers | Street landmark | Tech props | Light | Story to tell |
|---|---|---|---|---|---|
| Market and settlement | repaired, dead, a little functioning | substation, water tower or comms mast | cables, batteries, generator, terminals, vending, floodlights, containers | amber pools, cyan screens, red warnings | people survive because of one working thing, and everyone knows who controls it |
| Railway | dead and functioning | signal box, a working signal, a dead loco | catenary, cabinets, barriers, cameras, warning lights, track equipment | signal red and green, one cyan | something much bigger than the settlement used to pass here |
| Farm | repaired and bio | hydroponics bay, water tower, greenhouse | grow lights, irrigation, solar, sensors, modified equipment | acid green and amber | agriculture reinvented after the collapse: old fields outside, machines inside |
| Residential | repaired, dead | water tank, battery wall, antenna | AC units, solar, cables, dishes, security terminals | warm windows, a few cyan | ordinary people living with low-grade tech; inequality between homes |
| Industrial | dead and functioning | chimney, transformer, crane | pipes, valves, gauges, conveyors, robots, flare | amber work light, red hazards, cyan control room | work continues in the bones of something larger |
| Corporate | functioning and repaired | tower, ad wall, checkpoint | scanners, cameras, holograms, drones, clean doors | cyan, magenta ads, white | control, surveillance, sterility; the ads lie |
| Underground and data centre | functioning and dead | server racks, a sealed door, an AI core | racks, cooling, emergency lights, terminals, cables | cyan, red emergency, dark | old systems still running with nobody left to own them |
| Medical and clinic | repaired and functioning | one impossible machine | beds, lamps, monitors, cabinets, implants | warm white and cyan | care improvised around a machine nobody understands |
| Checkpoint | dead and functioning | a scanner that still works | barricade, broken robot, cameras, warning signs | red and cyan | order outlived the state that gave it |

Composition notes for the six place types designed first (storyboard review, 2026-12-20):
- **Market street:** stalls, containers and shopfronts make a street wall on both edges, never objects on an
  open plaza; overhead cable bundles tie generator to stalls; dark ground between light pools.
- **Rail junction:** the track corridor runs diagonally as background, cabinets/platforms as midground rhythm;
  mostly dark, with the lit signal box and one working signal as the lights.
- **Homes + clinic:** functioning tech is denied to homes (battery walls, meters, dishes instead) and concentrated
  in the clinic's one clean med bay, visible through a wide doorway; cables drop from poles to meters.
- **Underground / data centre:** enclosure does the work — rack walls, cable bundles wall to wall, wet concrete
  reflections, cyan dot-emissives and red emergency in near-dark, no skyline.
- **Hydroponics farm:** glasshouse as the street wall; tank-to-bay-to-barn pipe and cable runs connect the place;
  acid-green grow strips spill through patched glass, amber kept to the farmhouse door.
- **Corporate city (later):** vertical blocks with lit sign bands and checkpoints, functioning dominant with
  repaired service layers at street level; never dotted-window pixel grids.

## Faction visual families
Not new factions: a shared language of materials, light and silhouette, mapped onto the existing `factions.md`.

| Family | Look | Existing factions it shows in |
|---|---|---|
| **Clean corporate** | white, cyan, clean industrial; identical silhouettes; surveillance; sterile | the Line Company, the City Authority, the Administration, the clinic chain, the media house |
| **Salvage** | rust, amber, dirty metal; patched armour, tools, cargo, modified vehicles | the Salvage Union, caravan guilds, the Tide Families |
| **Underground** | magenta, electric blue; hacked terminals, cables in the dark, masks, relay gear | Fixers, undercity gangs, the Dry Boats; a dedicated network faction is not named yet |
| **Bio-grown** | acid green, organic materials; grown shapes, tanks, altered plants and creatures | the Choir, the Co-op Federation's greenhouses |

A faction's palette shows in its signage, paint, light and equipment, not in every prop. The City keeps "drama in the
streets, satire in the ads".

## People
Six broad families, read from silhouette to detail. They are NPC roles more than classes.

| Family | Silhouette | Details |
|---|---|---|
| Scavengers | bulky pack, tools, layers | improvised armour, patched clothes, rope, salvage |
| Technicians | goggles, utility belt, apron | cables, multimeter, tool rolls, headlamp |
| Mercenaries | reinforced shoulders, weapon | tactical visor, plates, clean boots |
| Civilians | ordinary clothes | one visible low-grade mod, a repaired tool, a family bag |
| Corporate remnants | identical, clean | uniforms, badges, advanced gear, no dirt |
| Outcasts | asymmetric | unusual implants, exposed machinery, strange clothes |

**Cybernetics are ordinary, not rare.** Ordinary NPCs wear low-grade, visible modifications: a repaired hand, a lens,
a jaw plate, a spine port, a breathing rig, a socket. High-end augmentation is the exception. This is a look and,
later, a progression system (`../design/skills.md`: Cybernetics), not new canon.

## Interface
Keep the RuneScape-like structure and layout: usability first. Re-skin it as an operating system recovered from the
old civilization.

| Existing | In-world reading |
|---|---|
| Inventory | personal storage manifest |
| Equipment | augmentation and equipment loadout |
| Skills | character operating profile |
| Quest journal | contract and mission database |
| Map | recovered satellite mapping |
| Crafting | fabrication interface |
| Bank | secure storage terminal |
| Dialogue | communication channel |
| Trade | local network marketplace |

Skin: charcoal faces, thin cyan borders, amber warnings, small mono data labels, signal-strength indicators, subtle
scan and telemetry motion. **No scanlines, stickers or tape** unless the user asks; readability over aesthetic. Skin
the existing panels before changing any layout. Parked until the world slice reads right.

## Environmental storytelling
Objects should relate to each other and imply what happened. Vignettes to build:
- **Checkpoint:** a barricade, a dead security robot, a scanner still asking for ID.
- **Clinic:** rusty beds, one surgical machine impossibly clean, a cable into the wall.
- **Market:** a generator, a cable run, the one stall with light, the vendor who sells what the generator needs.
- **Railway:** a rusted track, a handcar track, a rare automated freight passing (a proposal, not canon).
- **Farm:** old fields outside, hydroponics inside, a water pipe from the old main.
- **Home:** a shack with a security terminal; a battery wall larger than the house; a child's toy that is a drone.
- **Data centre:** racks, an emergency light, cooling, one screen still asking a question.
- **Square:** a public screen showing an old advertisement, a crowd ignoring it, a cable thief in the corner.

## Sound (direction, no system yet)
Per-district ambience: transformer hum, machinery, ventilation, radio, ads, drones, distant gunfire, generators under
load, something failing. Dead places: wind, metal, dripping, one distant servo. Corporate places: a clean hum and
announcements. Settlements: voices, animals, tools, generators. Parked in `../backlog.md`.

## Regions: how the weighting shifts
| Region | Story | Tech density | Palette weight | Landmark |
|---|---|---|---|---|
| Rust Belt | salvage frontier, the Line | high dead and repaired, rare functioning | amber and rust, cyan rare | signal box, substation, the Line |
| Grainlands | bio-reclamation, co-ops | repaired and bio | amber and acid green | greenhouse, water tower |
| Greenway | overgrown signal | dead and one functioning mast | dusty green and cyan | relay mast |
| Cul-de-Sacs | domestic decay, satire | dead and repaired consumer tech | amber and magenta ads | community centre, water tower |
| Shallows | drowned infrastructure | dead and repaired marine | steel, rust, acid green | sea gate, lighthouse |
| Sunk Wood | silence, swallowed tech | mostly dead | dusty green, one light | the lighthouse |
| Flats | dust, caravans, wind | repaired and dead | rust and amber | wind farm |
| City | dense cyberpunk | all three, functioning common | magenta, cyan, amber | skyline, ad walls |
| Stack | corporate order | functioning and repaired | white and cyan | the Stack |
| Cordon | quarantine | dead and functioning military | red and cyan | decon line |
| Deep Line | old metro | dead and functioning | cyan and red | metro station |
| Backroads | low-tech human life | repaired only | amber and green | small halls, water towers |

The Rust Belt is the frontier; the City is the payoff. Do not pull the City's density into the frontier, and do not
leave the City without the frontier's human warmth.

## Priorities
Cheapest wins first, before new models:
1. Ground and light: cold asphalt, puddles/oil, pools against dark, dark windows, no global orange.
2. Cables and roof tech: thick overhead bundles connecting sources to lit things, conduit, dishes, AC, vents.
3. One technological landmark per settlement (the substation, mast or tower), visible from its edge.
4. Signage and screens: glyph/cracked-glass materials, dead faded signs beside one lit sign.
5. Visibly cyberpunk people: low-grade augmentations, faction silhouettes (see `../design/characters.md`).
6. Replace generic village props with salvage-world props: containers, batteries, e-waste, industrial drums
   (ranked kit in `../design/assets.md`).

## Screenshot tests
A frame fails if any of these fail; a caption must never be needed to pass:
1. **2-second test:** a stranger shown the frame for 2 s says a settlement powered by old technology.
   Fail: village, desert, cozy, or generic sci-fi city.
2. **20 m in rain at 7 pm:** the landmark, the powered stall/shop and one interactable are namable by
   shape or light at gameplay distance.
3. **Which layer is that?:** one dead, one repaired and one functioning object are identifiable by surface
   and light alone.
4. **If it is lit, find out why:** every pool of light traces to a housing and a source (generator,
   substation, cable) within 3 s. Fail: orphan glow or blank white screen.
5. **Accent budget:** at most two saturated hues beyond the base neutrals in a frontier frame, cyan at most
   about 5% of pixels, magenta zero, red only as dots.

## Risks and guardrails
- **Wasteland:** rust, wood and amber creep back. Guard: cold ground, metal/glass proportion, wood only
  where timber survives, test 5.
- **Synthwave:** cyan and magenta together, purple sky, broad cyan wash, dotted windows. Guard: one accent
  per frontier view, enclosed cyan sources, blue-grey sky, magenta locked to the City and underground.
- **Generic sci-fi:** white panels and sleek props spread everywhere. Guard: functioning stays rare and
  sealed; the 60/35/5 frontier mix; chunky silhouettes first.
- **Cozy survival:** string lights, every window lit, clutter hiding clickables. Guard: caged work lights,
  mandatory dark windows, density at edges only.
- **Military compound:** cameras, scanners and barriers as default dressing. Guard: those belong to junctions,
  clinic doors and the City; civilian repair is the frontier default.

## What this is not
- Not neon everywhere. Not "generic synthwave".
- Not a photoreal Cyberpunk 2077 clone; we stay stylised and readable.
- Not a rebuild of every environment; the first pass is one settlement.
- Not a reason to stop being RuneScape-readable.
- Not new lore or factions invented for the look; it dresses what `factions.md` and `world-map.md` already have.

## The neon kit (2026-12-22): what changed
The user asked for a stronger cyberpunk look, so signs and light carry more than the older sections above allow; where
they disagree, this section wins.
- **A town is an island of light.** Inside one, neon signs, lanterns, screens and pools overlap; between towns it is dark,
  with one small light ahead at all times. The rule "neon is an accent" now holds for the world, not for each frame.
- **Every town has its own light:** the Cross amber and cyan, the market lantern red and gold with jade, the cokeworks
  molten orange, Pleasant Acres clean white with advertising pink, Grainhold violet and leaf green, the Dead Tower red.
- **Signs are pictures and invented script first**, words second, and never a real brand (`tools/art/make_signs.py`).
- **It rains.** Wet asphalt and paving mirror the street, which is where most of the colour comes from.
- **Still true:** most of any surface is concrete, rust and faded paint; a light has a housing; dark windows are a rule;
  no scanlines or stickers in the interface.

## Where it is implemented
`../design/neon-kit.md` (the models and materials), `client/scripts/atmosphere.gd` (sky, fog, moon), `brakemans-cross.md`,
`world.md` (tone and the short version), `../design/assets.md` (pipeline, prop kit, dressing), `../design/models.md`
(what a model must check), `../design/characters.md` (people), `../design/interface.md` (UI skin),
git history (phases) and `../backlog.md` (parked).
