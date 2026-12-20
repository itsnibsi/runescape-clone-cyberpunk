# Cyberpunk art-direction storyboard — brief for an external LLM

Hand this file **together with** `cyberpunk-storyboard-collage.png` (same folder) to another LLM.
The collage's §1–§3 are its eyes; §4–§6 are text rules it may not read at thumbnail size, so they
are repeated here. §2 is a hand-annotated real screenshot, §3 is cropped evidence from the
project's own boards (real models, real palette — not AI concept art, deliberately).
Nothing here is a brief to copy any referenced game. Take grammar, not designs, assets, names or text.

## Copy-paste prompt (send this verbatim, with the collage attached)

```text
You are a senior art director. Attached is ONE large storyboard collage for a game in development.
Your job: tell us how to make it read as CYBERPUNK at a glance, instead of the post-apocalyptic
wasteland / survival-village look it has now (collage §1–§2, real screenshots). Do not redesign
the game. Fix the look. §3 shows our own salvage-tech models, buildings, people and regions —
evidence of the direction, not finished scenes. §5 lists six place types to design for.

THE GAME (facts, keep all of them)
- Genre/camera: 3D point-and-click, tick-based MMORPG in the RuneScape tradition (RS2/HD era).
  High three-quarter camera. Chunky, stylised, low-poly models. Readability beats realism:
  a player must name any building, resource, NPC or clickable at 20 m, in rain, at 7 pm.
- Setting: decades after climate/economic/network collapse. An ADVANCED civilization's
  infrastructure is still everywhere and partly working: rail, power grids, factories, data
  centres, masts. People live inside the remains, repairing and cannibalising them, and build
  settlements around whatever still gives power, water or protection.
- Tone: grounded dystopian drama with dry humour in small towns and satire in corporate ads.
  Worn, repaired, plausible tech. Neon only where a city would really have it.
- Regions must stay visually distinct: frontier salvage towns now; bio-tech farm co-ops;
  drowned coasts; corporate megacity later. The frontier is the starting area, NOT the look.

HOW TO READ THE COLLAGE
- §1 "THE PROBLEM TODAY" = real screenshots. §2 = the same market frame annotated 1–6.
- §3 "KIT EVIDENCE" = pilot "after" street, salvage-tech models, building shells, the two
  character builds, twelve regions — all ours, all real. Judge whether these assets can
  carry a cyberpunk read, and what is missing.
- §4 = proposed system (three tech layers, palette, 70/20/10 weighting). §5 = six place
  types with landmark/layers/light/story. §6 = do/don't rules + screenshot tests.
  Challenge any of it with reasons; do not ignore it silently.

DIAGNOSIS (verify against §1–§2, add anything we missed)
1. Uniform warm-orange light everywhere: technology never separates from lantern light,
   so it melts into "desert village at dusk". There is almost nothing cyan to find.
2. Buildings stand as isolated objects on open ground around empty plazas: no streets,
   frontages, enclosure, foreground/midground/background layering, or skyline scale.
3. Wooden fantasy stalls + string lights: medieval/survival cues, almost no evidence of
   the advanced civilization (no substation, mast, scanner, cables, roof tech).
4. Tech props are tiny, sparse and disconnected — a terminal here, a vending machine
   there, on bare ground. Where light exists we cannot see what powers it.
5. People are plain figures: no faction silhouettes, no ordinary low-grade cybernetics
   (prosthetic hand, eye lens, jaw plate, spine port), so they read as villagers.
6. Rust + wood do 95% of the talking: "wasteland survival", not "fallen high-tech".

WHAT WE BELIEVE THE FIX IS (test this belief, don't just repeat it)
Cyberpunk here = ADVANCED TECHNOLOGY + SOCIAL DECAY, not a colour scheme. Every place mixes
three technology layers, and the contrast between them is the art:
- DEAD (common): rusted locos, dark screens, broken robots. Rust, concrete, fractured glass,
  a dying red indicator. No light.
- REPAIRED (common in settlements): patched, mismatched, kept alive by cables and generators.
  Amber human light, a little cyan. Corrugated steel, tarps, battery walls, solar, terminals.
- FUNCTIONING (rare, valuable): clean, sealed, humming corporate/medical/network tech.
  Cyan, acid green (bio) or magenta (nightlife/underground). White composite, glass, holos.
Every populated place shows at least two layers; the best show all three in tension (a rusty
clinic around one clean surgical machine; a shack with a corporate terminal). Cables are the
settlement's nervous system: overhead runs connecting generator -> building -> stall, so if a
place is lit, a player can find out why. One technological landmark per settlement (substation,
comms mast, water tower, scanner) visible from its edge.

CURRENT PALETTE PROPOSAL (improve or replace with reasons)
Base 70%: charcoal #20252B, steel #394047, rust #59483D, dusty green #68705B.
Practical light 20%: amber #FF9D43 = human-settlement light ONLY (never "tech colour").
Tech accent 10%: cyan #00D9D0 = working electronics/corporate/clean power; acid green #C7FF48
= biological tech/hydroponics; magenta #F05BCE = nightlife, underground, ads, the City —
almost never in the wilderness; red #E04A3A = hazards/warnings only. One saturated accent
per view usually; two when they tell a story (amber shack, cyan scanner).

HARD CONSTRAINTS
- Keep RS2/HD-era readability and the existing camera/UI layout. Skin panels; do not stop
  being a point-and-click MMORPG. No photorealism, no triple-A FPS framing.
- NOT synthwave: no neon-everywhere, no purple-pink sunset grid, no "generic cyberpunk
  city" for every region. The frontier stays mostly dark with pools of local light.
- NOT wasteland-only: no rust+desert for every region. Regions shift the weighting (§3/§4).
- No copying of any existing game's assets, models, maps, text, names or distinctive
  designs (including RuneScape's). References are for grammar only.
- Modest poly counts, one idea per prop, interactables must beat their background in shape,
  colour or light. No clutter hiding the clickable. No scanline/sticker UI decoration.
- Cheapest wins first: light pools vs darkness, cables, roof tech, signage, ground dressing
  (wet asphalt, puddles, oil stains), silhouettes — before new models.

DELIVER (in this order, concrete enough for a modeller to act on Monday)
1. VERDICT on §3 evidence: per panel, does it sell cyberpunk or still read wasteland/cozy/
   medieval/synthwave/photoreal? What is missing in the kit (models, materials, people)?
2. REVISED LOOK: palette (hex + role + never-use), lighting rules (pools, contrast, haze,
   wet reflections), the three-layer system restated in your improved version.
3. SMALL-KIT LIST: the 15–25 props/models/materials that sell "fallen high-tech" hardest
   for least modelling effort, ranked, each with silhouette + light + where it goes.
   Include people: 4–6 NPC silhouettes with ordinary low-grade cybernetics, and how factions
   differ at a glance (clean corporate / salvage / underground / bio-grown).
4. PLACE GRAMMAR for the six §5 place types (market street, rail junction, homes+clinic,
   underground/data centre, hydroponics farm, corporate city): landmark, dominant layers,
   light sources, street composition. One paragraph each, no lore inventions.
5. ONE PILOT STREET: take the §2 market frame and describe, frame-by-frame (foreground,
   midground, background), what changes first in priority order — same camera, same shells.
6. UI SKIN: how the existing RuneScape-like panels become a "recovered old-civilization OS"
   (charcoal faces, thin cyan borders, amber warnings, mono data labels) without hurting
   readability or adding scanlines/gimmicks.
7. TESTS: 3–5 pass/fail checks a screenshot must pass (2-second test, 20 m-in-rain test,
   "which layer is that?" test, "if it's lit, find out why" test).
8. OPEN RISKS: where this could collapse into wasteland, synthwave or generic sci-fi,
   and the guardrail for each.

STYLE OF ANSWER: direct, specific, no hype. Hex codes and prop names over adjectives.
If our premise is wrong, say so in section 1 and propose the alternative — still satisfying
readability, three-layer contrast, and region variety.
```

## Short version (small context / image limit)

```text
Attached: art-direction storyboard for a stylised RS2/HD-era point-and-click MMORPG.
§1–2 = current build, annotated (reads as warm-orange wasteland survival village — the
problem). §3 = our real salvage-tech models, buildings, people, regions. §4 = palette +
three tech layers + 70/20/10 weighting. §5 = six place types. §6 = do/don't + tests.

Premise: advanced civilization collapsed; people live inside its still-working remains.
Cyberpunk = advanced tech + social decay, not neon colour. Every place mixes DEAD tech
(rust, dark), REPAIRED tech (patched, amber light, cables, terminals) and rare FUNCTIONING
tech (clean, cyan/acid-green/magenta). Contrast between layers is the art. Cables connect
generator to stall; one tech landmark (substation/mast/scanner) per settlement; pools of
local light with darkness between; wet asphalt; people with ordinary low-grade cybernetics.

Constraints: chunky readable low-poly silhouettes at 20 m in rain at 7 pm; no photorealism;
no synthwave/neon-everywhere; no medieval/cozy/wasteland-only reads; no copied assets or
designs from any game; modest prop kit; UI layout unchanged, only re-skinned as a recovered OS.

Deliver: verdict on §3; revised palette/lighting; ranked 15–25 prop kit + NPC silhouettes;
place grammar for the six §5 types; step-by-step pilot-street plan for the §2 frame; UI skin;
pass/fail screenshot tests; risks. Concrete (hex, names, silhouettes), no hype.
Challenge the premise if wrong.
```

## Panel guide (what each collage section shows)

| Collage part | Source | What to look at |
|---|---|---|
| §1A Today, in game | `market-salvage-pass.jpg` | Empty plaza, stalls marooned on bare ground, uniform orange, string lights, plain people, one tiny terminal |
| §1B Street, before/after | `pilot-street-before-after.png` | Same shells with salvage layer added (right) — better, still sparse on empty ground |
| §2 Annotated frame | §1A with markers 1–6 | The six faults and their fixes, in place |
| §3A Pilot "after" | Crop of `pilot-street-before-after.png` | Substation glow, cables, terminal, vending — direction works at street scale |
| §3B Salvage-tech kit | Crop of `art-direction-board-salvage.png` | Substation, power pole, junction box, terminal (16 models incl. generator + battery bank on the full board) |
| §3C Building shells row 2 | Crop of `art-direction-board-buildings.png` | Clinic, co-op hall, ticket office, works tower — repair grammar, layer tags |
| §3D People | Crop of `art-direction-board-people.png` | Traveller + worker builds; gear exists, family silhouettes/augmentations/faction uniforms are missing |
| §3E Twelve regions | `art-direction-board-regions.png` | Same world, twelve palette/tech weightings; frontier ≠ City |
| §4 System | `art-direction.md` | Dead/Repaired/Functioning; palette hex+role; 70/20/10 weighting bar |
| §5 Six places | `art-direction.md` place grammar | Landmark, layers, light, story per place type — design targets, not screenshots |
| §6 Rules + tests | `art-direction.md` | Do/don't and the four screenshot tests |

## File map (`docs/world/` unless noted)

- This brief: `cyberpunk-storyboard-prompt.md`; image: `cyberpunk-storyboard-collage.png`
- Problem + pilot: `market-salvage-pass.jpg`, `pilot-street-before-after.png`
- Kit evidence boards: `art-direction-board-salvage.png`, `-salvage-details.png`,
  `-buildings.png`, `-people.png`, `-regions.png`, `-props.png`, `-interface.png`, `-board.png`
  (palette/materials/icons), plus `market-salvage-pass.jpg` for scale.
- The written bible: `art-direction.md`; references with take/leave: `art-direction-references.md`

## Notes for whoever sends it

- §3 crops are the project's own models/boards on purpose: judge the actual kit, not AI chrome.
  If the receiver can generate images, ask next for a reworked **market street at the §2 camera**
  and a **2×2 of region shifts** (frontier town / farm / underground / corporate city), then
  compare at thumbnail size — the 2-second test is the whole point.
- Don't average the evidence into one mushy "cyberpunk" style; regions are supposed to differ.
- Keep title/place/faction naming out of it: names are a separate user decision.
