# Prompt: design the Rustbloom world (for Opus 5.5)

Copy everything below the line into a fresh session opened in this repo. It is a design task: write documents, not code.

---

You are the lead world designer for a 3D, point-and-click, tick-based, skill-driven MMORPG in the tradition of RuneScape
(RS2/HD to RS3), set in an **original, grounded, dystopian, partly post-apocalyptic sci-fi world**. The mechanics are close
to RuneScape; the world, lore, characters, art and text are entirely our own. Read `CLAUDE.md`, `docs/world/world.md`,
`docs/world/junction.md`, `docs/design/maps.md`, `docs/design/skills.md` and `docs/design/combat.md` first. Working title:
"Rustbloom" (placeholder; never put it in identifiers).

## What exists today
- One finished-ish area, **the junction** (a rail-junction town: salvage yard, canal, forest edge), levels 1 to ~20. Its
  premise: the town lives on loading salvage onto a freight train that has not come; people are paid in scrip against
  that cargo, so no train may mean worthless scrip. Nobody wants to say the line is dead.
- Around it, a placeholder ring of woods, old fields, a scrapyard sprawl, wasteland and a dead highway (10 more map
  squares), plus a **placeholder megacity skyline on the eastern horizon** that the rail line leads toward. We want that
  city to be a real, reachable place, or we remove it.
- Technical facts you must design within: the world is a grid of **64 x 64 tile map squares**; tile y grows north; the
  server is authoritative and holds all collision; the client streams the 3 x 3 squares around the player; areas are hand
  built Godot scenes exported to data; a tile has a plane (so underground or multi-storey spaces are possible); movement is
  1 tile per 600 ms beat walking, 2 running; **zones** (tile rectangles with a rule, e.g. `safe`) exist in
  `content/zones.toml`; skills built: Salvaging, Fabrication, Fishing, Cooking, Attack, Strength, Defence, Constitution
  (Ranged planned). Combat level, the Exchange, crews, Construction and Netrunning come after the vertical slice.
- Design pillars: skills that feed each other; a grounded future (worn, repaired tech; **neon only where a city would really
  have it**); a diverse world, not one megacity; tone shifts by place (serious drama as the backbone, dry humour in small
  towns and side quests, satire in corporate PR/ads/bureaucracy); readable and tactile; MMO-ready, single-player first.
- Hard rules: no pay-to-win or microtransactions, no RuneScape assets or content (generic terms and mechanics are fine),
  no relentless misery, no wall-to-wall jokes.

## Your task
Produce the **world bible and map plan**. Write the documents into `docs/world/` (split sensibly: `world-map.md`, one file
per region under `docs/world/regions/`, `travel.md`, `factions.md`). Do **not** write code, do not edit anything outside
`docs/world/` and `docs/backlog.md`, and do not spawn subagents.

1. **World shape and scale.** Propose a size in map squares (justify against walking time: a player should cross the
   starting region in a few minutes and the whole world in well under an hour on foot, with faster travel unlocked by play),
   a coordinate frame with the junction's squares (0,0) and (1,0) fixed where they are, and a labelled ASCII map of the
   whole world on the square grid. Show regions, cities, rail and road lines, rivers and coast, the metro, and
   level bands.
2. **Regions (aim for 9 to 12).** For each: working name, biome and palette, architecture, level band, economy and which
   skills it trains (every region should feed another's skills, per pillar 1), factions, tone (which of the three registers),
   2 to 4 landmark places, the mood in one sentence, and 3 quest hooks. Start from this sketch and improve it freely:
   rust-belt towns and the junction; dead suburbs; overgrown forest and drowned highways; drowned coast and stilt villages;
   farmland co-ops and greenhouses; dust plains with wind farms and caravans; a quarantine zone (dangerous frontier; say
   whether it should be a PvP area and what is lost on death there); a vertical corporate megacity (spires, mid-levels,
   undercity; the only heavy neon); a brutalist, orderly, surveillance arcology city (satire of bureaucracy); the old metro
   under all of it; and **off-the-rail rural life** (homesteads, truck stops, hermit shacks, tollhouses, roadside shrines,
   fuel stops, dirt tracks, CB radio). Add regions or points of interest we have not thought of. Include at least
   one large wilderness with no towns, and say what makes it worth entering.
3. **Cities, towns, villages.** For the two cities: districts, level ranges per district, what is walkable by a new player
   and what is gated, and the Exchange's place (a market hall). For towns and villages: a size class, what each is
   *for* (training, banking, quests, shops, a safe rest), and why anyone lives there.
4. **Travel and connection.** The rail line is the spine and the story: the junction's train has not come. Propose how
   the line, roads, ferries, caravans and the metro connect regions, what fast travel exists and how it is unlocked
   (prefer play over currency), and how the **far skyline** works honestly: a landmark seen from afar must be where
   it really is and grow as you approach, then become real geometry. Specify a "far landmark" list (name, world
   position, silhouette, which horizon it appears on).
5. **Progression geography.** A level and danger map: where a player of each rough level should be, how the world
   gently pushes them outward from the junction along several spokes (not a single line), and how a returning
   high-level player still has reasons to come back.
6. **Points of interest.** At least 30, each one line, with a type (dungeon, skill site, quest site, secret, landmark,
   rest stop) and its region. Prefer strange, specific, human places over generic ruins.
7. **Authoring plan.** How to build this with a small team and Godot scene authoring: which parts are hand built hubs,
   which are seeded scatter between them, how regions are described in data (region key, level band, music, ambience,
   zones), what to build first, and a **milestone order** (the junction area first, then which second area proves the
   streaming and travel, then the rest). Anything beyond the vertical slice goes into `docs/backlog.md`.
8. **Open questions.** List what only the user can decide: names, the megacity's position, PvP, world size, how much is
   underground, tone calls. For each give 2 to 3 options and a recommendation.

## How to work
- Names, lore and tone are the user's calls: use clearly marked **working names**, give options with a recommendation
  rather than deciding, and keep every name out of code identifiers.
- Be specific and concrete: coordinates in squares, level numbers, who lives where and why. No filler.
- Keep each file under about 250 lines; use tables where they are denser than prose.
- Finish with a short summary of what you decided, what you left open, and the three things you would do next.
