# CLAUDE.md — RUSTBLOOM (working title)

> **Working title.** "Rustbloom" is a placeholder: rust and decay, with nature growing back through it. Keep the
> display name in one config constant (`shared/src/branding.rs` / `client/project.godot`) and in the docs.
> Never use it in code identifiers, crate names or IDs, so renaming stays a one-line change.

You are the lead engineer and technical designer on this project. This file is the project bible: read all of
it at the start of every session. When a section here grows past what belongs in a session-start brief,
move the detail into `docs/design/<topic>.md`, leave a 2–3 line summary and a link here, and keep this file
under ~600 lines.

---

## 1. What we are building

A **3D, point-and-click, tick-based, skill-driven MMORPG** in the tradition of RuneScape (RS2/HD era to RS3),
set in an **original, grounded, dystopian, partly post-apocalyptic sci-fi world**. The mechanics are close to
RuneScape. The IP (world, lore, characters, art, text, audio) is entirely our own.

Think "the systemic, intersecting-skills sandbox of RuneScape" + "the lived-in future of a Cyberpunk-2077-like
world": megacities, but also forests, ruins, farmland, coasts and wastes that are **not** all neon.

### Design pillars (use these to settle ambiguous calls)
1. **Skills that feed each other.** Every skill produces or consumes something another skill needs: salvage
   feeds fabrication, fabrication feeds combat, combat drops feed chemistry, and so on. No skill is an island.
2. **A grounded future.** Dystopian, worn, plausible. Tech is used, repaired and patched. Neon exists where a city
   would really have it (entertainment strips, corporate plazas), not everywhere. Daylight, weather, dirt,
   rust, concrete, moss, sodium-orange streetlights, overcast skies.
3. **A diverse world, not one megacity.** Several distinct regions, only a few of which are megacities. Each
   region has its own culture, economy, architecture and **tone**.
4. **Tone shifts by place.** Serious dystopian drama is the backbone. Grim-but-human dry humor lives in the
   small towns and side quests. Satire lives where it belongs (corporate PR, ads, bureaucracy). Never
   wall-to-wall jokes, never relentless misery.
5. **Readable and tactile.** Every clickable thing has a clear silhouette, a hover cursor, a right-click menu and
   an examine text. The beat should feel deliberate and satisfying, like RuneScape, while input is answered at once.
6. **MMO-ready from day one, single-player first.** The server is authoritative even when it runs on
   localhost for one player.

### Hard rules (anti-goals)
- **No pay-to-win and no microtransactions** of any kind in the design: no loot boxes, no paid boosts, no
  premium currency.
- **No neon overload.** If a scene reads as "generic synthwave", it's wrong.
- **No feature creep before the vertical slice** (§10). Anything outside Milestone 1 goes into
  `docs/backlog.md`, not the code.
- **No RuneScape assets or content.** Never copy RS art, models, maps, music, sound effects, quest text, dialogue,
  item descriptions or lore.
- **But don't over-avoid RuneScape.** Generic or functional terms and mechanics are fine where they fit
  naturally: *bank, inventory, quest, skill, level, XP, examine, run energy, drop table, ability bar,
  adrenaline, 28 inventory slots, a 600 ms game beat, the classic XP curve*. Rename only when a
  setting-appropriate name is genuinely better. Don't shoehorn awkward synonyms.

---

## 2. Tech stack & architecture

| Layer | Choice | Notes |
|---|---|---|
| Client engine | **Godot 4.7.x** (stable). Move to 4.8 once it is stable, after reading the migration guide | Forward+ renderer. Desktop only |
| Client code | **GDScript** for scene and presentation glue; a **Rust GDExtension (godot-rust `gdext`)** for networking, shared logic and the client Luau VM | Keep GDScript thin |
| Server | **Rust**, standalone headless binary | `tokio` for IO, with a **single-threaded deterministic world tick** inside |
| Shared code | Rust crate `shared` used by the server **and** the client GDExtension | Protocol, data definitions, pathfinding, collision formats, constants, XP math |
| Scripting | **Luau on both sides** via `mlua` (feature `luau`) | Server scripts = content; client scripts = interfaces/cutscenes (RuneTek RuneScript/ClientScript split) |
| Persistence | **`sqlx`, SQLite now, Postgres-ready** | Repository traits; same migrations for both backends where possible |
| Platforms | Windows, Linux, macOS | CI builds for all three |

**Always verify current versions** of Godot, `gdext`, `mlua`, `sqlx`, `tokio`, etc. before adding or upgrading
dependencies. Don't rely on remembered version numbers or APIs; check the docs or crates.io, and record
the chosen versions in `docs/tech/versions.md`.

### Process model
- **Single-player mode** = the client starts the server binary as a child process on `127.0.0.1` with a
  local SQLite file, then connects to it like any other client. There is no separate "offline" code path.
- **Online mode (later)** = the same server binary, Postgres, and an account/login service.

### Server rules
- **Authoritative.** The client sends *intents* ("walk to tile", "use option 2 on NPC #1234", "activate ability
  slot 3"). The server validates everything. Never trust client positions, timings, item counts or damage.
- **Tick loop.** Fixed **100 ms** server tick; game pacing is counted in **beats** of 6 ticks (600 ms). Each
  character has its own timers, so what it asks for starts on the next tick (ADR 0010). Within a tick, processing runs in a fixed, documented order
  (`docs/tech/tick-order.md`): input queue → scripts and timers → movement → combat → NPC AI → world updates →
  persistence flush scheduling → outbound sync. Deterministic for a given input and RNG seed.
- **RNG.** One seedable RNG per world (plus per-system streams if needed), so tests and replays are
  reproducible.
- **Time is measured in ticks.** All gameplay durations (cooldowns, respawns, skilling delays, poison, buffs)
  are whole numbers of ticks, never wall-clock milliseconds. Content data states them in beats.
- **Interest management.** Players receive updates only for entities in view range (RS-style ~15-tile radius,
  tunable). Build it now, even for single player.

### Client rules
- The client is a **renderer and an input device**. It predicts nothing that matters, except cosmetic things
  (a walk animation starts immediately; the destination is marked).
- Movement **interpolates** between tick positions so it looks smooth while staying tick-true.
- All gameplay-relevant state comes from server messages.

### Networking
- Desktop transport: TCP with length-prefixed binary frames, keeping QUIC as a possible upgrade behind a
  transport trait.
- Message schema lives in `shared::protocol` and is serialized with a compact binary format (pick one, e.g.
  `postcard` or `bincode`, and document why). Version the protocol and reject mismatched clients cleanly.
- Per-tick delta sync: player/NPC movement steps, appearance changes, hitsplats, animations, graphics,
  overhead text, and inventory/stat/var updates.

### World representation (RS-like, our own implementation)
- **Tile grid.** `TILE_SIZE` is a constant; pick it so a standard humanoid occupies one tile, and document it.
- **Planes.** Each region has 4 height planes (0–3), which suits stacked city levels, plus **instances** for
  interiors, dungeons and quest scenes.
- **Map squares and chunks.** 64×64-tile map squares made of 8×8 chunks for streaming and interest
  management.
- **Collision flags per tile** (walls by direction, blocked, projectile-blocking, water and so on). Pathfinding
  is BFS/A* on the tile grid with RS-style semantics: walking is 1 tile per beat, running 2 tiles per beat,
  and the route goes to the nearest reachable tile when the target is blocked.
- **Areas are built by hand** in the Godot editor. A **map export tool** (an editor plugin plus a CLI) turns
  Godot scenes into server data: walkability and collision flags, object placements with IDs and rotations,
  NPC spawns, and region/zone metadata. The server never parses `.tscn` files directly.

---

## 3. Scripting (Luau, RuneTek-style)

Two script domains share one language and similar API conventions:

**Server scripts** (`content/scripts/server/**/*.luau`): quests, dialogue, NPC behavior hooks, item and object
interactions ("Search crate", "Use wrench on generator"), skill actions, area triggers, timers and events.

**Client scripts** (`content/scripts/client/**/*.luau`): interface logic (window behavior, tooltips, dynamic
labels, ability bar rendering rules), cutscene and camera sequences, client-side cosmetic effects. Client
scripts **cannot** change authoritative state. They can only read synced vars and send intents.

### Requirements
- **Sandboxed.** No filesystem, OS or network access. Only the APIs we expose.
- **Budgeted.** Each script invocation has an instruction or time budget, enforced with Luau interrupts. When
  a script exceeds it, that script is killed and logged; the server keeps running.
- **Suspendable.** Quest and dialogue scripts use coroutines: `say(npc, "...")`, `local choice = options(...)`,
  `wait_ticks(3)` and `walk_to(tile)` suspend until the player responds or the ticks pass.
- **Typed.** Generate `.d.luau` type definition files for both APIs from Rust so `luau-lsp` type-checks content.
  Run type-checking in CI.
- **Hot reload in dev builds.** File change → recompile → swap handlers. Never in production.
- **Vars, RS varp/varbit-style.** Persistent per-player variables (quest progress, toggles, unlocks) and
  bit-packed sub-vars. Variables are declared in data files with a name, type, default, and whether they sync
  to the client. Client scripts read synced vars to drive the interface.

### Data vs. script
- **Aim:** most game content scriptable over time, with core systems built in (`docs/backlog.md`).
- **Data** (TOML, validated by Rust structs + a `content-check` CLI): items, NPCs, objects, drop tables, shops,
  skill recipes, abilities, equipment stats, implants, var declarations, regions, music zones.
- **Scripts:** behavior that cannot be expressed as data.
- Content refers to things by **stable string keys** (`item.scrap_steel`, `npc.dockhand_mara`). Numeric IDs are
  generated and stored in a lock file so saves and protocol IDs stay stable.

---

## 4. Persistence

- Repository traits (`CharacterRepo`, `BankRepo`, `ExchangeRepo`, `AccountRepo`, …) with SQLite and Postgres
  implementations. Use `sqlx` migrations.
- Save on logout, on an interval (e.g. every 100 beats (a minute) per player, staggered), and **immediately** for
  economically important events (Exchange trades, player trades).
- **Item movements are transactional.** A trade or Exchange fill either fully happens or doesn't.
- Keep an **audit log** of item creation, destruction and transfer (source, reason, tick). This is useful for
  debugging now and essential for an online economy later.
- Snapshot schema versioning: a save from an older version must migrate forward, never just fail.

---

## 5. Gameplay systems (mechanics spec)

### 5.1 Core loop & interaction
- **Classic point-and-click.** Left-click = walk, or the entity's default option. Right-click = context menu
  listing every option with a colored entity name and level ("Attack **Scav Raider** (level-14)"), with
  *Walk here*, *Examine* and *Cancel* always available.
- Clicking an entity queues the interaction: walk until in range, then perform the action on the next valid
  tick.
- Every item, NPC and object has an **examine** text, written in-world in the region's tone.
- **Run energy** drains while running and regenerates at rest. Weight and agility affect it.
- **Camera:** orbit with middle-mouse drag, WASD or arrow keys, scroll to zoom (clamped), click the compass to face
  north. No free-fly camera.
- Ability keybinds 1–0 and -/= for bar 1; modifier keys for extra bars. **All keys rebindable.**

### 5.2 Skills (proposed list; names may change)
Levels 1–99 using the **classic RuneScape XP curve formula** (the math is fine to reuse). Total level and
combat level are shown. Virtual levels above 99 are out of scope for now.

| Category | Skill | RS analogue | Feeds into |
|---|---|---|---|
| Combat | Attack, Strength, Defence | same | melee |
| Combat | Ranged | Ranged | firearms, bows, thrown |
| Combat | **Netrunning** | Magic | quickhacks: damage, debuffs, utility, teleports via net relays |
| Combat | Constitution | Constitution | life points, implant capacity |
| Combat | **Firmware** | Prayer | protection and boost programs run off implant charge; trained by installing scavenged firmware |
| Combat | **Drones** | Summoning | combat and utility drone companions |
| Gathering | **Salvaging** | Mining | scrap metal, ore, components from wrecks and slag heaps |
| Gathering | Woodcutting | same | the forests still exist; wood is valuable |
| Gathering | Fishing | same | toxic canals to clean coastal waters (risk vs. reward) |
| Gathering | Hunting | Hunter | mutated and feral fauna, traps |
| Gathering | Farming | same | allotments, hydroponics bays, rooftop gardens |
| Gathering | **Excavation** | Archaeology | dig pre-collapse ruins for artifacts, lore and old tech |
| Artisan | **Fabrication** | Smithing | metal parts, melee weapons, armor plating |
| Artisan | **Gunsmithing** | Fletching | ranged weapons, ammunition |
| Artisan | Crafting | same | textiles, leather, light armor, jewelry-equivalents (signal rings, amulet-like chips) |
| Artisan | Cooking | same | food (healing) |
| Artisan | **Chemistry** | Herblore | stims, antitoxins, combat boosts |
| Artisan | **Coding** | Runecrafting | writes quickhack chips that Netrunning consumes |
| Artisan | **Cybernetics** | (new) | builds and installs implants |
| Artisan | Construction | same | player hideout (later milestone) |
| Support | **Parkour** | Agility | courses across rooftops and ruins, shortcuts |
| Support | **Infiltration** | Thieving | pickpocketing, lockboxes, terminals, stalls |
| Support | **Bounty Hunting** | Slayer | contracts from fixers |

Keep the dependency web explicit in `docs/design/skills.md`: for each skill, list its inputs, outputs and
which other skills it supplies.

### 5.3 Combat (RS3-style ability combat)
- **600 ms beat base.** Global cooldown of **3 beats** between abilities. Auto-attacks fire between abilities on
  the weapon's attack speed.
- **Ability bars:** multiple bars, drag-and-drop from the ability book, with keybinds.
- **Adrenaline** 0–100%: **basic** abilities build it, **threshold** abilities spend some, and **ultimates** need
  and spend a lot. Exact numbers are ours to tune in data, not hardcoded.
- **Combat triangle:** Melee > Ranged > Netrunning > Melee (affects accuracy and damage taken).
- Accuracy vs. armor rating → hit chance; damage within a range; crits; bleeds, stuns, binds, DoTs; boss
  mechanics.
- **Firmware** protection programs (Prayer analogue) drain implant charge.
- Food and stims heal or buff with beat delays. Eating costs a beat of attack timing (RS-like).
- **Death:** respawn at the nearest clinic. Dropped items sit in a time-limited **recovery cache** at the death
  location (gravestone-like). There is no full-loot PvP in M1.
- **NPC AI:** data-driven aggression, aggro range, leash, retreat, attack styles, and special-attack scripts.
  Drop tables have always, main, tertiary and shared rare tables.

### 5.4 Equipment & implants (two layers that coexist)
- **Gear slots:** head, body, legs, hands, feet, main hand, off hand, back, neck, ring, ammo, pocket.
- **Implant slots** (a second layer worn *with* gear, not instead of it): neural, ocular, skeletal, arms, legs,
  circulatory, dermal, and an OS core.
- Implants have **level requirements** (Cybernetics to install, sometimes Constitution or other skills to use)
  and a **capacity budget** that grows with Constitution, so a player can't stack every implant.
- Implants give passives (stat boosts, regen, resistances) and some grant **active abilities that can be
  placed on the ability bar**.
- Implants need **charge**, recharged at stations or with consumables. This ties into Firmware.
- Installed by clinics or ripperdoc NPCs (cost, risk) or by the player with high Cybernetics.

### 5.5 Inventory, bank, items
- 28-slot inventory, stackable items, noted (certificate) items for bulk storage.
- Bank with tabs, search, placeholders, and deposit-all buttons. Gear presets come later.
- Ground items: private to the dropper for N ticks, then public, then despawn.
- Every item has: key, name, examine, icon (auto-rendered, §8), stackable, tradeable, value, weight,
  equipment data (optional) and actions.

### 5.6 Economy
- **The Exchange** (Grand Exchange-style): buy and sell offers matched automatically, partial fills, buy limits
  per item per time window, and a small **tax as an item sink**. Price history per item.
- NPC shops with stock and restock timers. Player-to-player trade window with two-step confirmation.
- Currency (proposed): **Scrip**.
- Inflation control is a design concern. Track item sources and sinks in `docs/design/economy.md`.

### 5.7 Quests & dialogue
- Quest journal: not started, started, complete. Quest points, requirements (skills, quests, items) and
  rewards (XP lamps or direct XP, unlocks, items).
- Dialogue: NPC portrait with speaker name, branching options, skill-check options ("[Infiltration 30] Pick
  the lock"), and remembered choices via vars.
- Writing standard: short lines, a distinct voice per NPC, the region's tone (§6), no exposition dumps. Humor is
  dry and character-driven.

### 5.8 Social (later milestones; design for them now)
- Chat channels: public, private, crew (clan), trade, game messages. Friends and ignore lists.
- Crews (clans) with ranks and a crew hall later.

---

## 6. World, lore & tone (proposed; refine with the user)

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
- Simple, readable models with modest poly counts; hand-painted or simple PBR textures; strong silhouettes.
- Lighting carries the mood: directional sun, fog, bloom used with restraint, a day/night cycle, and weather
  (rain, smog, dust).
- Base palette: concrete greys, rust oranges, olive and moss greens, faded paint, sodium-orange street light.
  Saturated neon is an *accent*, mainly in the megacity.
- Readability beats realism. Interactable objects must stand out from scenery.

---

## 7. User interface (RS3-style modular, worn diegetic tech)

### Layout system
- **Movable windows:** every panel (inventory, equipment/implants, skills, quest journal, ability book, ability
  bars, minimap, chat, XP tracker, combat target info, buff bar) can be dragged, resized, snapped to edges and
  other windows, and grouped as tabs. A **lock interface** toggle prevents accidental moves.
- **Layout presets** are saved to the player profile on the server, so they follow the account. Ship a sensible
  default layout.
- **Minimap** with compass, plus orbs for life points, adrenaline, implant charge and run energy. Click the
  minimap to walk.
- **World overlays:** hitsplats, health bars over heads, overhead text, the destination mark, hover highlights
  and cursor changes.
- **Tooltips everywhere**, including item stats and comparisons with equipped gear.

### Visual style: "worn diegetic tech", kept quiet (decided with the user)
- Dark steel-grey frames, thin and slightly 3D, with only minor wear: nicks, fine scratches, tiny screws. Takes after
  RS3's plain panels, with our own art. **No stickers, tape or scanlines.**
- Dark, slightly see-through faces; muted amber only for what is selected, hovered or being edited.
- Typography must be legible first: Godot's built-in font; a stylized header font only if one is ever needed.
- One theme (`client/scripts/ui/ui_theme.gd`) plus 9-slice textures, so every panel shares one look.

### Implementation
- Window manager and layout serialization in GDScript or Rust. Window **contents** are Godot scenes whose
  dynamic behavior comes from **client Luau scripts** bound to synced vars (ClientScript-style).
- **Accessibility:** UI scale, font size, colorblind-safe hitsplat and highlight palettes, rebindable keys,
  and reduced-motion and reduced-flicker options.

---

## 8. Assets & art pipeline (zero budget)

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

---

## 9. Repository layout (target)

```
/client/                 Godot 4.7 project (scenes, GDScript, themes, imported assets)
  /addons/map_export/    Editor plugin: scenes → server map data
/client-ext/             Rust GDExtension crate (gdext): net client, Luau client VM, shared bindings
/server/                 Rust server binary
/shared/                 Rust crate: protocol, defs, pathfinding, collision, XP math, constants
/tools/
  content-check/         Validates all data + scripts, generates ID lock file + .d.luau typings
/content/
  /data/                 TOML definitions (items, npcs, objects, drops, shops, recipes, abilities, implants, vars)
  /scripts/server/       Luau server scripts
  /scripts/client/       Luau client scripts
  /maps/                 Exported map data (generated; do not hand-edit)
/client/assets/third_party/  Imported CC0 assets (+ THIRD_PARTY.md); inside the project so Godot can load them
/assets/source/          Our own source files (.blend etc.)
/docs/
  /design/               Systems design docs (skills, combat, economy, ui, …)
  /world/                Lore, regions, factions, area docs
  /tech/                 Architecture, tick order, protocol, versions
  /plans/                Per-feature implementation plans
  backlog.md             Out-of-scope ideas parked for later
```

Use a Cargo workspace for `server`, `shared`, `client-ext` and `tools/*`.

---

## 10. Milestone 1: vertical slice (the only goal right now)

One small, hand-built area in the **rust-belt starting region**: a rail-junction town, a salvage yard, a
river or canal, and the edge of a forest. Definition of done:

- [ ] Client launches, starts the local server, and logs into a character (simple local account).
      _Done (steps 3-5): launches, starts the local server, logs in by character name (login screen), characters are created on first login._
- [ ] Point-and-click movement with pathfinding, walk and run, camera controls, minimap.
      _Done (step 7e): minimap with click to walk, compass and run orb. The other orbs come with their systems._
- [ ] Right-click menus, examine, cursor and hover feedback, the 600 ms beat with immediate response and smooth interpolation.
      _Done (step 8): right-click menus, examine, hover highlight and cursors, tick interpolation._
- [ ] RS3-style movable, lockable windows: inventory, equipment (gear + implant tabs), skills, quest
      journal, ability book, 1 ability bar, chat/game messages, minimap and orbs, with saved layout.
      _Done so far (step 9, part 1): the window manager and saved layout, with minimap, messages and empty inventory and skills panels. The steel look is on (part 2), and public chat (part 3). The other windows come with their systems._
- [ ] Bank and a shop. (Bank tabs are for later.)
      _Done (step 10, parts 3-4): the bank and Bel's general store._
- [ ] **4 non-combat skills:** Salvaging → Fabrication (gather → craft loop), Fishing → Cooking.
      _Done (step 12, parts 1-2): all four, XP, levels, the skills window and the make window._
- [ ] **Combat:** Attack, Strength, Defence, Ranged, Constitution; ability combat with adrenaline, GCD and
      ~8 abilities; 3–4 NPC types with drop tables; death and the recovery cache.
- [ ] **At least 1 implant** equippable alongside gear, with a passive and an active ability.
- [ ] **One quest** (5–8 steps) using dialogue, choices, items, a small fight and a skill check, all in Luau.
      _Done so far (step 11): server scripting, dialogue with choices and items, and Mara's errand._
- [x] Ground items, XP drops, level-up messages.
      _Done (steps 10 and 12): inventory, ground items, equipment, XP drops and level-up messages._
- [ ] Persistence to SQLite: logging out and back in restores everything.
      _Done so far: position and run energy (save on leave, every minute, on shutdown; survives restart and kill). The interface layout, inventory, equipment and vars too. Skill XP too (step 12)._
- [ ] Dev tools (below). Builds on Windows, Linux and macOS.

**The Exchange, multiplayer, crews, Construction, Netrunning and the other regions are after the slice.**
Park ideas in `docs/backlog.md`.

### Dev tools (build alongside the slice)
- Admin commands in dev builds: `::tele`, `::item`, `::setlevel`, `::spawn`, `::var`, `::reload`, `::tick`
  (step/pause).
- Debug overlays: tile grid, collision flags, path preview, entity IDs, interest radius, tick timing.
- `content-check` CLI (also runs in CI).
- Structured logging (`tracing`) with per-tick timing; warn when a tick exceeds its budget.

---

## 11. How to work on this project

1. **Plan before each feature.** Before building a system or feature, write a short plan in
   `docs/plans/YYYY-MM-DD-<feature>.md` (goal, approach, files touched, tests, open questions) and **get the
   user's approval** before coding. Small fixes don't need a plan.
2. **Tests first for game logic.** Server and shared logic (XP and levels, combat math, adrenaline and
   cooldowns, drop rolls, pathfinding, inventory and bank operations, the Exchange matcher, persistence round
   trips, script APIs) get failing tests **before** the implementation. Use seeded RNG and tick-stepped
   simulation in tests. Rendering and UI get lighter checks (smoke tests, screenshots where practical).
3. **Small commits per step.** Commit after each working, tested step, using Conventional Commit messages
   (`feat(server): …`, `fix(client): …`, `docs: …`). Never commit secrets, local databases or build output.
4. **Keep docs current.** When a system changes, update its `docs/design` or `docs/tech` file **and** this
   file's summary in the same commit. Keep §12 (system map) accurate.
5. **Ask when the vision is unclear.** Lore, naming, tone and feel decisions belong to the user: propose
   options with a recommendation, then wait. Technical decisions are yours: make them, document why in
   `docs/tech/decisions/NNNN-<title>.md` (a lightweight ADR), and tell the user in one line.
6. **Verify, don't assume.** Run the build, tests and `content-check` before saying something works. For
   Godot, launch the project headless or run the relevant scene where possible.
7. **Performance budget.** Server tick work must stay far under 100 ms (aim for < 50 ms at slice scale).
   Client targets 60 fps on mid-range hardware. Measure, don't guess.

### First session
Don't write game code yet. Read this file, then propose: (a) the workspace scaffold with exact crate and
Godot versions you verified, (b) the order of work for Milestone 1 as a list of small plans, and (c) any
contradictions or risks you see in this document. Wait for approval.

---

## 12. System map (keep updated)

_One line per system: what it does, where it lives, design doc._
- `shared`: constants, branding, XP curve (`xp`), tile coords (`coords`), collision flags (`collision`), BFS pathfinding (`pathfinding`), protocol skeleton (`protocol`). `shared/`; docs: `docs/design/pathfinding.md`, `docs/tech/protocol.md`.
- `shared::content`: TOML definitions (items, NPCs, objects, vars, varbits, shops, recipes), validation and the id lock; `tools/content-check` is its CLI; data in `content/`. Docs: `docs/design/content.md`, ADR 0007.
- Scripting: `content/scripts/server/*.luau` run in `server::script` and ask the world to act (`server::world::dialogue`); vars in `world::vars`; window `client/scripts/ui/dialogue_panel.gd`; typings from `content-check`. Docs: `docs/design/scripting.md`, ADR 0013.
- `server`: headless server; SQLite migrations (`server/migrations/`, opened by `server/src/persist/sqlite.rs`), Luau scripts (below).
- `server::persist`: repositories (`AccountRepo`, `CharacterRepo`), versioned `CharacterSnapshot`, persistence actor (ordered, coalescing, retrying); `server::online`: who is logged in. Docs: `docs/design/persistence.md`, ADR 0006.
- `server::world`: deterministic tick state machine (`World::tick`), player walking, run energy, NPCs (wandering, routes, spoken lines: `world::npc`) and walk-then-act (`world::interaction`, `world::scene`; rule in `shared::reach`; client side `client/scripts/interaction.gd`, `context_menu.gd`, `ui/hover_tip.gd`; `docs/design/interaction.md`); `server::tick`: paced tick thread, `NetEvent` handoff, budget warnings; `server::net`: TCP listener, handshake, per-connection tasks (ADR 0004); `server::world::interest`: per-recipient visibility (radius 15, hysteresis 1); `server::harness::TestWorld` steps ticks in tests. Docs: `docs/tech/tick-order.md`.
- `client-ext`: Rust GDExtension; smoke node `Hello`. `client-ext::session` is the pure-Rust client: `Session` (TCP handshake, reader thread, `ClientEvent`s), `EntityTable` (tick interpolation), `LocalServer` (spawns the server child). `GameConnection` is the polled Godot node over it (ADR 0005); `NameRules` shares the server's name validation with the login screen (`client/scripts/login_screen.gd`). `client/` is the Godot project: `client/scripts/world_view.gd` is the dev world scene (map view, orbit camera, click-to-walk, entity views); `client/scripts/tile_space.gd` maps tiles to world (north is -z).
- Maps: areas are scenes in `client/areas/` (editing only), built with the palette and exported by `client/addons/map_export/` to one file per map square in `content/maps/`. `shared::map` derives collision for the server and `content-check`; the client builds the world from the same files (`client/scripts/map_view.gd`, `ContentLibrary` in `client-ext`); object definitions are the piece catalogue with models in `client/models/`. Docs: `docs/design/maps.md`, ADRs 0008-0009.
- The first area is the rail-junction town (`client/areas/junction.tscn`); design in `docs/world/junction.md`.
- Interface: movable, tabbed windows resizable from any edge, none hideable for now (`client/scripts/ui/`), edited from the `Esc` screen, which also logs out; the layout is saved with the character as text the server never reads; one steel theme (`ui/ui_theme.gd`, textures from `client/tools/make_ui_textures.gd`). Docs: `docs/design/interface.md`, ADR 0011.
- Chat: `Say` intent, rules in `shared::chat`, heard by those who see the speaker (`server::world::chat`); box in the Messages window (`client/scripts/chat_box.gd`). Docs: `docs/design/interface.md`.
- Items: slot container `shared::inventory`; carried and ground items, `::item` and the audit log in `server::world::items`; panel `client/scripts/ui/inventory_panel.gd`, ground items `client/scripts/ground_items.gd`; models from `client/tools/make_item_models.gd`, icons from `render_item_icons.gd`. Docs: `docs/design/items.md`, `economy.md`.
- Equipment: gear slots `shared::equipment`; equip, unequip and appearance in `server::world::equipment`; panel `client/scripts/ui/equipment_panel.gd`; gear drawn by `client/scripts/character.gd` from `client/models/worn/`. Docs: `docs/design/items.md`, `characters.md`.
- Skills: list in `shared::skills`; XP, levels and work in `server::world::skills` (a module per skill); gathering is a `gather` table in content, making a recipe in `recipes.toml`; windows `client/scripts/ui/skills_panel.gd`, `make_panel.gd`. Docs: `docs/design/skills.md`.
- Bank: 240 stacking slots at the ticket office; `server::world::bank`, panel `client/scripts/ui/bank_panel.gd`, reach across counters in `shared::reach`. Docs: `docs/design/items.md`, ADR 0012.
- Dev view: `F1` overlay with frame, render, world, server tick, network and process figures (`client/scripts/dev_view.gd`, `dev_graph.gd`; `client-ext::session::meter`). Docs: `docs/design/interface.md`.
- Shops: data in `content/data/shops.toml`, a shared restocking shelf paid in Scrip; prices in `shared::shop`, `server::world::shop`, panel `client/scripts/ui/shop_panel.gd`. Docs: `docs/design/items.md`, `economy.md`.
- Minimap: drawn square map from the map files, compass and run orb (`client/scripts/minimap*.gd`). Docs: `docs/design/interaction.md`.
- Characters: animated CC0 people (`client/scripts/character.gd`, `client/models/characters/`) on one shared skeleton; motion state from `client-ext`. Docs: `docs/design/characters.md`.
- Versions: `docs/tech/versions.md`. Decisions: `docs/tech/decisions/`.

## 13. Commands (keep updated)

- Test all: `cargo test --workspace`; lint: `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`
- Build extension: `cargo build -p client-ext`
- Godot smoke test (also the `godot-smoke` CI job): `D:\Tools\Godot-4.7.2\Godot_v4.7.2-stable_win64_console.exe --headless --path client -- --quit-after-smoke`
- Godot net and world smoke tests (CI too; build first with `cargo build -p client-ext -p server`; the server path is relative to `client/`): `... --headless --path client -- --quit-after-net-smoke --server=../target/debug/server.exe` prints `NET_OK:...` then restarts the server on the same database and prints `PERSIST_OK:...`, `-- --quit-after-world-smoke --server=...` prints `WORLD_OK`, and `-- --quit-after-login-smoke` / `-- --quit-after-ui-smoke` (no server needed) print `LOGIN_OK` / `UI_OK`. All fail instead of hanging: after 60 s, the world smoke after 240 s.
- Play the dev view: `cargo build -p server -p client-ext`, then open `client/` in Godot and press F5: a login screen asks for a character name (remembered in `user://login.cfg`; "Log in automatically" or `-- --name=<name>` skips it), then the world opens on a database in Godot's user data directory (`-- --db=<path>` overrides) (left click walks or does the first option, right click opens the menu, `R` toggles run, middle-drag, WASD or arrows orbit, scroll zooms; on the minimap, click walks, scroll zooms it, the compass faces north and the orb toggles run; `Enter` chats, `Esc` leaves chat, else opens the screen with Edit interface; `F1` cycles the dev view (compact, full, off); in the inventory, drag moves an item, left click does its first option (gear goes on, else Use), right click lists them all; in Equipment, left click takes off; the bank is at the ticket office west of the square, Bel's stall just north of it; `::item scrip 100` in chat gives items, `::setlevel fishing 15` sets a level, a pry bar lies in the salvage yard and a hand line on the canal bank, the workbench is in the salvage yard and the cookfire by the canal, `::var mara_errand 0` replays Mara's errand, and edited scripts are picked up within a second or with `::reload`). The server path defaults to `target/debug/server[.exe]` and the content folder to `content/`; override with `-- --server=<path>` / `-- --content=<dir>`. A second instance joins its own server, so for two players in one world run `server` yourself and use `GameConnection.connect_to`.
- Dev screenshot (windowed, opens a window briefly): `... --path client --resolution 1280x720 -- --screenshot=<file.png> --server=../target/debug/server.exe` (`--menu` or `--hover` aims at Mara; `--view=yaw,pitch,distance`; `--at=x,y` goes there first, `--walk=x,y` sets off just before the picture, `--run` turns running on, `--edit` shows interface editing, `--esc` the Esc screen, `--chat` a conversation, `--items` a full inventory and dropped things, `--gear` everything worn, `--bank` or `--shop` (`--sell` for its Sell tab) those panels, `--talk` or `--line` Mara's conversation, with `--at=` beside them, `--skills` (with `--at=41,12`) fishing and the Skills window, `--make` (with `--at=22,22`) the make window, `--dev` the full dev view; also prints frame and hover cost)
- Run server: `cargo run -p server -- --port 0 [--db <path>] [--content <dir>] [--exit-on-stdin-close] [--dev]` (`--dev` allows `::item`, `::var`, `::setlevel` and `::reload` and rereads edited scripts; the other flag shuts the server down when stdin closes, which is how a client-spawned child dies with its parent; prints `LISTENING 127.0.0.1:<port>` on stdout; `--content` defaults to `content` and the server will not start if it is broken; `--db` is the SQLite file, default `rustbloom.db` in the working directory, `:memory:` for a throwaway one; `RUST_LOG=debug` shows per-tick timing on stderr)
- Type-check scripts (CI too; `luau-lsp` 1.70.1): `luau-lsp analyze --definitions=@server=content/scripts/types/server.d.luau content/scripts/server`
- Check content and scripts (CI too): `cargo run -p content-check`; after adding content `-- --write`; renaming or removing a key: `-- --rename <old> <new>`, `-- --retire <key>` (`docs/design/content.md`).
- Export maps (CI checks maps and models with `-- --check`; build `client-ext` first): `... --headless --path client -s res://addons/map_export/cli.gd`, or Project > Tools > Export maps in the editor; exporter tests: `... -s res://addons/map_export/export_test.gd`.
- After adding third-party textures: `... --headless --path client -s res://tools/stylize_textures.gd` (shrinks and flattens them into our look).
- Item art after adding an item: `... --headless --path client -s res://tools/make_item_models.gd`, `... --path client -s res://tools/render_item_icons.gd` (opens a window), then `... --headless --path client --import`.

## 14. Open questions for the user
- Final game title (candidates: **Rustbloom**, **Ashgrid**, **Lowlight**, **Afterlight**; trademark and Steam
  name check needed).
- Region names, faction names, and which region the megacities sit in.
- Whether a dangerous PvP zone exists, and what's lost on death there.
- Currency name ("Scrip" is a placeholder).
- Whether some skills should go above level 99 (RS3 has 120 for some).
- Membership/free-to-play split: probably none (no MTX); confirm.
