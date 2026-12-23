# Vision and next milestone

Written 2026-12-16 from a long design conversation with the user. **Part 1** is what was decided. **Part 2** is a
proposed milestone, not yet approved and not yet checked against the running game. Anything marked *(suggestion)*,
and every example name or line of text, was proposed by Claude and is not canon until the user says so.

> **Partly superseded 2026-12-22.** The place being built is now the Dead Tower and the town at its foot
> (`world/tower/pitch.md`), not the market town. Part 1 still says how the game should feel; its place and landmark,
> and all of Part 2, are history. The current milestone is in `STATUS.md`.

## Part 1: The vision

### In one paragraph
You ride a cart out of a mountain tunnel as a nobody and see a valley: a market town, and beside it something
enormous that came down long ago and that nobody understands. You can fish, dig, farm, steal, hunt bounties or chase
a quest, and every night you get visibly better at something. After a month you have a gun you used to stare at
through a window. After a year the guard knows your name, you have a house, and you still don't know what that thing is.

### What we are grading ourselves against
1. **Numbers go up, and I can see it.** A first 99 should take real effort and feel enormous. Don't make it easier;
   make the long road good.
2. **I can do anything tonight.** Log in, look at quests and stats, decide, go. Deciding is part of the fun.
3. **I feel proud.** Of levels, things owned, quests finished, and a town that has come to know me.
4. **The world is versatile, rich and alive.** Today it feels small, scattered, dead and empty. That is the main
   thing to fix.

### The place: a market town
- A busy crossroads town: traders, stalls, a bank, people passing through, always something going on.
- It mixes the three areas we have now. Each contributes a part of town that looks, sounds and sells like itself,
  and they rub up against each other in the middle.
- It is **not** built inside a structure. It is a town, with a huge point of interest nearby.
- One place is finished completely (look, content, feel) before we spread out. It sets the standard for the rest.

### The landmark: the thing next to town
- Something like a fallen orbital structure. Visible from everywhere; it orients you and is in every screenshot.
- **Nobody knows what it is.** It is all four at once: a job (people take it apart), a danger (parts still work), a
  mystery (the big questlines) and a tourist trap (mugs). Everybody in town has a theory.
- **The player learns what it did, never what it is.** Why it came down, who was aboard, what the town did that week.
  Questlines close properly; the big question stays open.
- Held back until a full storyline is planned, much later: the answer that is a worse question (it was one of nine,
  and the other eight have not come down yet).
- *(suggestion)* We write down the real answer for ourselves before writing its quests. Townsfolk call it something
  informal: the Drop, the Guest, Old Unknown. No name is chosen; "the Guest" is used below as a placeholder.

### Scale and layout
- Real physical scale. A tile is already 1 m; the smallness is in buildings, props, street widths and spacing.
- **The grid may exist but must never be visible:** bending roads, buildings at angles, sagging fences, changes in
  height.
- **Alive, not scattered:** props grouped into small stories with open space between them; people going about their
  day; smoke, laundry, animals, arguments.
- **See further.** People and creatures are visible at 40 m (it was 15; ADR 0029). Still to try: pushing the haze back
  from 28 m, and landmarks that show from very far.

### Art direction
The full direction is `world/art-direction.md` (2026-12-20); the short of it:
- **Neon salvage frontier:** an advanced civilization collapsed; people live inside its remains. Cyberpunk is
  advanced technology plus social decay, not a palette.
- **Three technology layers everywhere:** dead, repaired, functioning; the functioning layer is rare and valuable.
- **Shapes:** chunky, strong silhouettes, readable across a street. Not super low poly.
- **Surfaces:** stylized but rich. Rust, grime, puddles, patched metal, exposed cable. Not ultra-realistic textures.
- **Mood:** grounded and grim where it calls for it; warm in the market. The frontier is human; the City is dense.
- **Light does heavy lifting:** weather, shadows, local pools of light, emissive tech, fog. Amber is human light, cyan
  working tech, magenta the City, acid green bio, red hazard.
- **Palette:** charcoal, steel, rust and dusty green under it; 70% environment, 20% practical light, 10% tech accent.
- Test for an asset: would it look right in the rain at 7 pm, and does it belong to one of the three layers?
- **No money to spend.** Free tools and free assets only:
  - Buildings: our own modular kit, made in Blender with Python scripts. Unproven; see the milestone.
  - Props: CC0 packs, put through the same cleanup so they belong together.
  - People and animals: existing rigged CC0 models, modified.
  - The landmark: blocked out and built by us.

### You
- **A nobody.** No heavy backstory, no chosen one. You become whoever your stats say you are.
- The long arc is the town noticing you: on day one the guard won't look up, much later they use your name.

### The first ten minutes
- You arrive on a cart at the edge of the map, out of a tunnel (mountains, woods on the way down).
- The valley opens up: the town, and the landmark beyond it. A notice board or billboard is the first thing you read
  (*example:* "VISIT THE GUEST! Probably Safe.", with *it isn't* sprayed underneath).
- *(suggestion)* Your first job is one day with a cutting crew out at the landmark, which teaches the game and ends
  with something inside knocking three times. Once you are paid, you are free.

### Skills
- Today: Salvaging, Fabrication, Fishing, Cooking, and five combat skills. Four non-combat skills is too few for
  "do anything tonight".
- Next four, from the list already in `design/skills.md`:
  - **Excavation**: the landmark's own skill; dig up what it did.
  - **Infiltration**: pockets, stalls, locks, terminals; makes the crowds matter.
  - **Bounty Hunting**: a name and a number from someone at the bar; gives combat a reason.
  - **Farming**: allotments and rooftop beds; a reason to come back tomorrow.

### Combat
- Adrenaline stays. No new resource.
- **Auto and manual on one bar, in the same fight.** *(suggested shape)* The left of the bar fires by itself, the
  right is yours, and you drag an ability to either side.
- Normal fights are comfortable to half-watch. **Bosses demand attention:** dodging, interrupting, timing.
- Don't overcomplicate it, and don't make it a copy of RuneScape.
- Work to do: better abilities (ones that belong to our world), icons that are easy to tell apart, and feel (hit
  timing, sound, enemies reacting).

### Quests
- A great quest has **people you care about, a reward that changes how you play, and requirements that take real
  work** (skill levels, earlier quests).
- Quest icons over NPC heads: new, waiting for you, and grey if you don't meet the requirements yet. Hovering grey
  says why, and the requirement can be pinned as a goal.
- A line under an NPC's name says who they are, quest or not (*example:* Mags, clinic).
- Eventually, at least one deeply silly quest. A vending machine and its ex-wife have been discussed. It is owed.

### Death
- You wake at the clinic with your gear. Death is never free: there is a **bill**, small early and painful later.
- **You lose the haul**, not your gear. It stays where you died on a limited timer (15 minutes was the working
  figure), which only runs while you are logged in. The question while playing is "bank now, or one more room?"
- One haul at a time. *(suggestion)* Dying again before you reach it loses the first one.
- If the timer runs out, **the cutters found it**: it turns up for sale in the market and you buy your own things
  back at an insulting price from someone delighted to see you. ("Ah. I believe I have something of yours.")

### Things to want
- Early: **the gun**, an absurd famous weapon in a shop window from your first day, with a price that makes you laugh.
- Long: **a place of your own**, from a room above a shop to a house with a view of the landmark.

### Seeing your progress
In order:
1. **A quest journal that sells the quest:** who needs you, what you get, exactly what you are missing.
2. **A ladder for every skill:** 1 to 99, what each level unlocks, silhouettes of what you can't do yet.
3. **Pinned goals:** pick "the gun" or "40 Excavation" and the game tracks it and tells you when you can.
4. **A record of your character's life**, which fills itself in: day you arrived, first boss, first 99, times you
   bought your own hat back.

### Beyond the town
- The first big city to reach is a **drowned city**: sea in the streets, boats and walkways, divers, districts that
  only exist at low tide.
- The large megacities come later, as a place you reach once you have made it.
- Other areas and cities get sketched on paper early so the horizon can promise them. Only one place is built at a time.

## Part 2: Proposed milestone, "The market town"

The order puts the things most likely to be wrong first. Each phase gets its own plan in `plans/` and ends with the
user playing it. A later phase does not start until the earlier one has had a yes.

### Phase 0: Review the current game
Claude plays it (once no other agent is using it), takes screenshots and measures. Output: what we keep, what we
redo, real numbers for scale and density, and corrections to this document.
**Done when:** the user agrees with the diagnosis.

### Phase 1: One street corner
The make-or-break test. One corner at the final standard: a two-storey house and a market stall from the Blender kit,
at real scale, off the visible grid, dressed with props, a dozen people moving, the wider interest radius, evening
light and rain. No gameplay.
**Done when:** the user stands in it and says "that's our game". If the kit looks like programmer art, we change the
art approach here, having lost one corner and not a town.

### Phase 2: The town and its skyline
Block out the whole town in grey first and walk it for size and distances, then dress it quarter by quarter. Move the
existing services and content in (bank, shops, workbench, fishing, clinic). The landmark on the skyline, not enterable
yet. Crowds and daily routines.
**Done when:** walking across town is pleasant, it feels full, and it holds 60 fps.

### Phase 3: Deciding what to do tonight
Quest journal, skill ladders, pinned goals, quest icons and name lines, the life record.
**Done when:** the user logs in and can pick an evening's plan within a minute, without asking anyone.

### Phase 4: Fights and dying
Auto and manual bar, ability and icon pass, hit feel, one boss that demands attention. Death changes (below).
**Done when:** a normal fight is relaxing, the boss is not, and a death makes the user swear.

### Phase 5: Four new skills
One at a time, each playable before the next: Excavation, Bounty Hunting, Infiltration, Farming. Excavation brings
the outer part of the landmark with it.
**Done when:** each has something to do from level 1, something to look forward to, and feeds another skill.

### Phase 6: The arrival and the first quests
The tunnel and the cart, the billboard, the first job, the gun in the window, two or three real quests.
Last on purpose: an opening can only show off a game that exists.
**Done when:** someone who has never seen the game plays twenty minutes and wants to keep going.

### Not in this milestone
The drowned city, the megacities, player housing, the depths of the landmark, the nine, multiplayer, the Exchange.

## What this changes in what already exists
- **Death is half built** (`design/combat.md`, "The recovery cache"). Differences from the decision above: today
  everything carried drops (we want the trip's haul, which needs a rule for what counts as haul), the timer is 10
  minutes, dying again moves the old contents to the new spot with a fresh timer, expired contents are deleted, and
  there is no bill. Touches items, saves and economy, so it is a risky change with its own plan and review.
- **Interest radius** is shared by server and client behaviour (`shared/src/constants.rs`, ADR 0005). Raising it needs
  measuring, and a check of anything that assumed 15 tiles.
- **Client performance** (git history) comes before or alongside Phase 1. Crowds, a longer
  view and a town all spend the same frame budget.
- **Art direction** is recorded in `world/art-direction.md` (2026-12-20) and refines `world/world.md`, `design/assets.md`,
  `models.md`, `characters.md` and `interface.md`; the pilot is the market town (git history).
- **Where the town sits on the world map.** Decided 2026-12-16: the market is new, and the three places become its edges
  (Brakeman's Cross the station end, Cokeworks the industrial end, Pleasant Acres the gated suburb up the road).

## Still open, the user's call
- The town's name and the landmark's name.
- What the three quarters are, concretely.
- What the landmark really is (for our eyes only).
- Exact numbers: death timer, clinic bill, buy-back price, the gun's price.
- The opening job and the knocking: liked in outline or not.
