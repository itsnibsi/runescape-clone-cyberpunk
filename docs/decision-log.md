# Decision log (autonomous sessions)

Decisions taken while the user was away, under their standing instruction (2026-12-15): for anything that would
normally wait for them, list three options, weigh them, pick the best and record it here. Every entry is
provisional: the user reviews this file and can reverse any of them (newest first).

Format: **date: question.** Options A/B/C, one line each. **Chose** X, because… **Revisit if** …

## 2026-12-20: Where the City stands in the game
- A: stays a workbench prototype until a plan. B: an isolated pocket reached only by teleport. C: its place on the
  locked world map, at the east end of the Line. **Chose C** (you asked for it in game): a causeway carries the track
  over, and the Line's reach went from 640 to 1536 tiles so every stop can ride there. **Revisit if** the flats between
  should be a real region first; the district moves by two numbers in git history.
- **Words I wrote that are yours:** every City name, examine, spoken line, the station's name "The City".

## 2026-12-21: Progression ladders for the four non-combat skills
Under the user's waiver of "lore, naming and tone are yours" for this task. **Everything below is a placeholder**; rename with
`content-check --rename`.
- **Pace.** A: keep 250 to 290 h to a gathering 99. B: flatter ladders at the old pace. C: climb XP per turn from 38 to 95, 118 h.
  **Chose C**: with B the new tiers would barely change anything. **Revisit if** it feels short (`progression-ladders.md`, Tuning).
- **Unplaced sources.** Placing needed Godot and scene edits, so the 8 salvage and 9 fishing sources above the first rungs were
  first defined on no map. **Placed 2026-12-21** (see below).
- **Existing sources retuned in place:** stacked panels moved from Salvaging 10 (wire) to 20 (solar cell); chances raised
  across the first rungs; derailed wagon 46 XP; mudcarp cook 50 XP; eel trap, nail gun, welding mask cost fewer parts; pipe length 60 XP.
- **Scene test edited** (`server/src/world/scene.rs`): the recipe rung list and the eel trap's inputs follow the new content.
- **Icons** of the 51 new items are copies of the icons of the models they reuse.
- **Names I wrote (placeholders):** items: solar cell, gear set, armour plate, servo motor, capacitor bank, coil winding, logic
  board, turbine blade, sealed core, fish tin, fish oil, power pack, drive unit, servo actuator, heavy cell, field coil, logic
  module, riveted vest, armour vest, plate helm, vibro blade, Fabricator's apron, fish net, cutting torch, cage pot, hydraulic
  spreader, longline rig, thermal lance, drift trawl; fish: silverfin, ditch crab, sluice catfish, underpass pike, lamp eel, pond
  ray, old sturgeon, brinefin, trench ray (raw, cooked, and tinned for four). Sources: gearbox pile, armoured hulk, crane carcass,
  substation cabinet, dead transformer, server stack, turbine casing, sealed hulk; silt shoal, lock pool, outfall, flooded
  underpass, settling basin, cooling pond, flooded atrium, tide gate, sunken trench. **All examine lines are mine.**
- **Numbers that are mine and unbalanced against combat:** armour 10/22/14, vibro blade accuracy 14 damage 18, heals 110 to 690.

## 2026-12-16: Smaller calls from the second unattended session
- **Automatic abilities are a per-slot switch**, not the left-half/right-half bar the vision suggested. A: split the bar.
  B: right-click > Use automatically. C: a single auto-combat toggle. **Chose B**: nothing to learn until you want it, and
  only attacks can be automatic. **Revisit if** you want to see at a glance which side of the bar is which.
- **Ability icons are coloured by skill** (red Attack, amber Strength, blue Defence, green Constitution, purple Ranged).
- **Words I wrote that are yours:** NPC role lines, the first line a new character sees, the two market dogs and their examine text.
- **Art I placed without asking:** Pleasant Acres houses, chimney smoke, four washing lines, two dogs. Each is its own commit.
- **Death was not built.** The design is decided but its numbers are marked as yours, so it is a proposed plan instead.

## 2026-12-16: How the market town is laid out and filled
- A: build only the isolated street from the plan and stop for review.
- B: build the street, join it to Brakeman's Cross with houses along the existing east road, and restyle Cokeworks.
- C: clear Brakeman's Cross and rebuild it from nothing in the new style.
- **Chose B.** You asked for the current places to be adjusted to fit. B keeps every NPC, quest and clickable thing where
  it was. It did remove trees, scrub and a fenced pen along the east road. Placeholders for you to replace: townsfolk are
  named by job, examine lines are mine, the arc stands north at a place I picked, and it rains about two thirds of the time.
  **Revisit if** any street is in the wrong place; they are a script run and an export to move.

## 2026-12-16: How far away people are visible, and named
- A: keep 15 m until the market town exists.
- B: 40 m for everyone and everything, names included.
- C: 40 m for bodies, names only within 17 m.
- **Chose C.** At 15 m the guard, the doctor and everyone fishing did not exist from the square; B buries the distance
  in name tags. Costs about 1 ms at Junction (ADR 0029). **Revisit if** you miss seeing names from afar.

## 2026-12-16: Feedback for abilities, salvaging and repeated messages
- A: leave all three for the UI phase.
- B: the smallest version of each now.
- C: design them properly (effects, sounds, heap stages).
- **Chose B.** All three were playtest findings and each is a few lines to undo: the ability's name pops over your head,
  a heap squashes while worked, repeated chat lines become "(x6)". **Revisit if** any of them feels cheap; C is still open.

## 2026-12-16: The starter dog kills new characters
- A: leave it until the Phase 4 combat work.
- B: soften the dog (health 40 to 28, attack 3 to 2, strength 3 to 1, defence 2 to 1).
- C: keep the dog, take away its aggression (`sight`) so it waits to be hit, like a slag rat.
- **Chose B.** A fresh character needed 47 s to kill it and died in 74 s on average (`studio sim combat`), and died in
  playtest; now it is 30 s against 97 s. C removes the only aggressive thing near the start. Also seen and not touched:
  the pry bar's 6 damage rounds away to nothing at Strength 1 (same max hit as bare hands), for the Phase 4 pass.
  **Revisit if** the dog now feels like nothing in play.

## 2026-12-15: Widgets, Worldsmith and Trace Deck (the user asked)
- The user asked for the widget extraction, item 10 and item 11, reversing the earlier deferral of the widgets (C below).
  Done as the parts I could check: four widgets used by five panels; bench, overlay and templates for 10; capture/replay,
  stage timing, `::inspect` and completion for 11. Parts that need the user's editor or hands are listed in each plan.

## 2026-12-15: Screenshot regression tests (item 8)
- A: commit reference PNGs and compare gallery sheets in CI.
- B: a local-only compare command, no CI.
- C: defer; keep the hover inspector and the headless gallery smoke as the guard.
- **Chose C.** Sheets need a window and a GPU, which CI does not have, and references drawn on one machine's fonts and
  driver will not match another's, so the test would fail for no reason or be loosened until it catches nothing.
  **Revisit if** a layout regression slips past the inspector and the smoke tests twice.

## 2026-12-15: What is left of item 7 after the tooltip and the scale
- A: do the `widgets/` extraction of about 40 panels now.
- B: write semantic token aliases (`surface.base`...) and rename variations to the plan's names.
- C: leave both; mark item 7 done once the user signs off the tooltip and scale. Panels already use Theme Type
  Variations (`Card`, `Note`, `Title`, `MenuPanel`...), so the plan's tokens goal is mostly met by what exists.
- **Chose C.** A is a large refactor with no player-visible gain and a risk of silent breakage; B is renaming for its
  own sake. Extract a widget only when a new panel needs it. **Revisit if** a new panel would otherwise copy code.

## 2026-12-15: Which slice of item 7 (UI Atlas v2) comes next
- A: tokens, Theme Type Variations and the `widgets/` extraction (a refactor of about 40 panels).
- B: the two player-facing carry-overs, item tooltip stat comparison and interface scale.
- C: gallery states for the 11 panel families the gallery does not show yet.
- **Chose C, then B, then A.** The gallery is where A and B get checked; a refactor before every panel can be seen
  risks silent breakage. C is low risk and touches no gameplay. **Revisit if** the user wants the tooltip
  comparison sooner (it is the only one a player notices).

## 2026-12-15: Interface scale (75-200 %) and the 1080p-only rule
- A: drop interface scale until 1.0, like the other resolutions.
- B: build the scale setting, but check it only at 1920 x 1080.
- C: check scale across several resolutions.
- **Chose B.** Scale is a reading-comfort setting, separate from screen size; the rule is about resolutions. C breaks the
  rule. **Revisit if** the user meant "no scaling work at all".

## 2026-12-15: XP floaters and the XP ring in the gallery
- A: a camera stand-in so world-drawn effects show in the gallery.
- B: backlog them; check them in play and in the dev screenshot instead.
- C: move them into a panel so the gallery can show them.
- **Chose B.** They are drawn over the 3D view by `world_view.gd`; A means a fake world, and C reshapes working
  code just to suit a tool. **Revisit if** they start to need layout work.

## 2026-12-15: How autonomous work is bounded
- A: self-approve everything, including lore, naming and milestone sign-offs.
- B: self-approve technical plans and UI/tooling choices; park lore, naming and play sign-offs.
- C: only implement plans the user already approved (none are left), i.e. stop.
- **Chose B.** Jig is tooling, so almost nothing in it needs a lore or naming call; play sign-off needs the user's
  hands by definition; C does no work. Plans I self-approve get `status: approved` and "approved by me" in their Status line; their
  milestone box stays unticked until the user has tried them. Nothing is pushed or deleted on the remote.
  **Revisit if** the user wants lore drafts too (they would land as proposals here, never as final text).

## 2026-12-15: Order of work
- A: M3 priority order (7 UI Atlas v2, 8 UI Inspector, 9 Worldsmith anchors, 10 Worldsmith editor, 11 Trace Deck,
  12 Simulation Lab).
- B: pay known code debt first (67 numeric casts, 434 untyped GDScript loops).
- C: start with the cheapest plans to close the most boxes.
- **Chose A**, with the cast audit slotted in after item 8 as a break between UI and world work. The milestone order
  was already agreed; debt has no deadline, and the item/XP casts are the risky ones worth one focused session.
  **Revisit if** a plan turns out blocked on something only the user can judge; then skip to the next one.

## 2026-12-21: Placing the high-tier sources
Under the user's waiver of "ask first" for names and placement. **All 17 positions are placeholders** (`progression-ladders.md`, Placement).
- **New nodes, not key swaps.** The scenes hold one combine wreck and one truck, so swapping would have removed level 1 and 10
  sources; 17 new nodes (`Salvage_*`, `Fish_*` under `Objects`) go on free level ground found by script (2 tiles clear on every side).
- **Tiers by distance:** salvage 30..50 and 99 go west along the Line, 60..90 east; fishing 20..50 on the canal, the rest on lakes and rivers.
- **Not judged by eye:** only the exporter, content-check and the world doctor have seen these tiles. **Revisit** after the playtest.

## 2026-12-22: The neon rework
The user asked for the whole model repertoire, a stronger cyberpunk look and a busier world, and gave leave to change the
layout. **All of it is reversible in git** (branch `feat/neon-rework`).
- **The junction was rebuilt** at the foot of the Dead Tower rather than redecorated: the old square was too open to feel busy.
- **More neon than the older art direction allowed**, inside towns only (`world/art-direction.md` > The neon kit).
- **It always rains lightly** for now: wet ground is what carries the light. **Revisit** when weather exists.
- **Names made up on the way:** Concord (the Tower's company), Strongbox (bank), Last Shift (bar), Pell, Imre, Old Brush. Placeholders.
- **The player glows through walls** when hidden, instead of buildings fading, which the user had turned down before.
- **Stalls trade** with the market's own shop lists, so the plaza's sellers are not scenery.
- **A driverless freight runs the Line** now and then (`client/scripts/freight.gd`), as proposed on 2026-12-20: black engine, one red eye, stops for
  nobody. Where it comes from is not said. Decoration only, easy to take out.
- **The City's square** is a processional way: ministry arches, a colossus called the Constant Clerk, ration gates, a protest, storefronts. The
  tall ones go transparent when they hide the player, in the City only; elsewhere scenery stays solid, as the user decided.
- **Heaps run dry** by chance per item (`data.gather.runs_dry`), 1 in 8 for beginners' heaps to 1 in 17 at the top, for 12 to 45 seconds. **Revisit** after
  a play check: too often reads as punishment.

## 2026-12-22: Developer tools (branch `feat/dev-tools`)
Under your leave to change any tool, layout or shortcut and to pass the plan limit for this session.
- **Last Neon everywhere**, and the game's data folder is `LastNeonGame`: Godot's folder `Last Neon` already belongs to
  another project of yours on this machine. The old folder is left alone.
- **"Appears when"**: A: only things that block nothing; B: one shared world stage; C: a collision map per stage, shared by the
  players at it. **Chose C**: it is what the tower needs, and nobody pays for it while nothing is conditional. NPCs without a condition
  avoid what any stage has. A var must be synced to be used. **Revisit if** maps get dozens of conditions.
- **Checks run four at a time** and print every problem. Four, because eight cores also carry the compiler and Godot.
- **`studio godot drive <steps>`** does an editor job from a list of steps on a copy of the content, so a workflow can
  be counted and timed before and after a change.
- **Data editor in the game (`F6`)**, not in Godot or a browser: it is beside what it changes, and `F5` tries it. It edits the
  TOML in place, so comments and order stay. Undo is its own, apart from the map's.
- **Scripts open beside the data they serve**, as text with completion. A: only a link to your own editor; B: visual blocks. Neither
  gives an error on the line you just wrote; blocks would be a second language.
- **A save is taken up by the running game**, all of it or none. A dev server also takes up files changed outside the game, a second
  after the last write.
- **A new quest's texts say TODO** in red and are listed by `content-check`, which does not fail on them. **Revisit if** one ships.
- **`F6` opens on what is under the pointer**, so "New" then makes one of that kind.
- **Tooltips wait 0.01 s, not 0**, in the whole client: Godot's code editor refuses 0.
- **The interface as data was not started**: finishing four pieces beat starting a fifth.
- **Trees that hide you outside the City fade** (the user's yes, 2026-12-22). This reverses the user's call of 2026-12-16, when a large
  hole opened over the player and you were to turn the camera instead. Now a whole tree goes to 15%, only while it hides you or who
  you fight, and Graphics can turn it off. **Revisit if** it feels restless on a walk through the woods.
- **A part of a widget with its own look is its own style** (`check_tick`, `slot_count`; `design/ui-format.md`), found by writing today's
  look as a file. The other way was more keys on every style. **Revisit if** the editor (step 7) finds the list of styles too long.
- **Broken interface files stop the game with a message** naming file and line, before the login screen. There is no built-in copy of the look
  to fall back on, since it would quietly go stale. **Revisit if** a player without the source ever sees it.
- **Windows from files are laid out by Godot's own containers**, not a layout engine of ours: they follow the format's rules to within a point,
  which the smoke checks on the bank. **Revisit if** a second client must match to the pixel.
- **A changed interface file remakes its whole window** and puts back what the player had set, by node name, instead of changing the
  controls in place: one way to build a window, not two. **Revisit if** the editor (step 7) finds it too slow to follow a drag.
- **The second look is made from `base.toml` by a script**, not kept as a file: a second file would need every new name twice. **Revisit
  if** players are to choose a look.
- **The interface editor keeps unsaved edits when it is closed**, and the game goes on with the files on disk: closing is for looking at the game,
  not for giving up. **Revisit if** edits left behind surprise the user.
- **The look is judged on a window of each kind, without the screens that fill everything** (dialogue, level gained): they pushed the others out of
  sight. The gallery still shows them. **Revisit if** a colour change goes wrong there unseen.

## 2026-12-23: The Dead Tower's town in grey (step 5 of the tower engine plan)
- **Footing is a town of its own on the causeway** (the user's choice), between the Cross's gatehouse and the basin. B: use Brakeman's Cross as the
  town, where one more lamp would go unnoticed. C: strip the Cross back to a camp. Trees, four shacks, a sunken bus and two strolling salvagers
  made way; the two Residents statues stayed.
- **60 x 40 tiles, not the pitch's 60 x 56**: there is no more room before the water.
- **Steps lead down into the tower**, and floor 1 is level -1. B: a door on the level, with a new rule for it in Rust. C: floor 1 on the ground, where the
  tower's 230 m would hang between the camera and the player. **Revisit if** a gate that size feels wrong with steps.
- **Stage 2 is always Water.** The pitch lets the player pick Water or Clinic; the clinic is an empty plot. **Revisit** when the clinic is built.
- **Pipe lengths are made from level 3**, not 12, as the draft proposed; the cokeworks job keeps its own level 12.
- **Handing in is the board's left click** and takes everything open lines ask for, cooked fish too. **Revisit if** it eats someone's lunch.
- **The Dead Tower's examine line** now says its gate is open; it said shut.
- **Placeholders:** Footing (at the tower's foot), Reeve (an old village steward), Sutter (sutlers fed armies), "Diner" and "Resident" for those who move in.
- **A sweeper drops a motor or scrap, evenly**, from its drop table. The draft's "the first always, then 1 in 3" needed the combat rule to know about the
  town, since a blow has one handler. **Revisit if** the two motors for the pumps take too long.

## 2026-12-24: Towards a large MMO (branch `feat/online`)
You: "Build a WoW scale MMORPG from what we have. Don't ask, but document all choices." The technical choices are in ADR 0036; these are the
ones about the game and the road.
- **What it lifts.** Pillar 6 of `CLAUDE.md` and D2 of `strategy.md` (nothing for multiplayer until a second person plays), the approval of
  plans, and the limit on unplayed work, for this work only. **Revisit if** you meant a design on paper.
- **What "WoW scale" means here.** A: millions at once, which no code of ours would settle. B: realms of 3000 people and 100 hours of content, as a
  direction. C: a server that opens to friends, and stop. **Chose B**, starting with C, since B is made of it.
- **What came first.** A: more world. B: the Exchange and trade. C: strangers can join, talk and party. **Chose C**: everything else between people needs
  it, and more world waits for your walk of the grey tower, as the rework decided.
- **Not open to the public yet**: there is no way to remove anybody. Friends only until stage 3.
- **One character per account, and its name is the account's**, as it was. **Revisit** with character creation.
- **Social things are typed** (`/w`, `/r`, `/world`, `/p`, `/invite`, `/who`, `/ignore`, `/help`), with no windows. The interface is being rebuilt from data,
  and a party window belongs there. The words are the ones other games use.
- **A party is five.** B: four. C: no limit. Five fits a boss with roles. It is not saved: everyone logged out, no party.
- **The world channel takes a line every 5 seconds from each player**, and `/g` is short for it. **Revisit if** it is a wall of text with a hundred people.
- **`/w` takes the longest name online that fits**, since names have spaces. So `/w Mara Voss hi` with only a "Mara" online goes to Mara, as "Voss hi".
  **Revisit if** it happens to anybody.
- **Someone ignored is not told**, and their invitations go nowhere: telling them would only send them to another account.
- **In a crowd of more than 200 you see fewer strangers**, the nearest first, your party always. B: show everyone, with half the server's room. **Revisit if**
  people popping in at 28 tiles bothers you.
- **Creatures always live**, near players or not. Letting them rest was built, measured, and taken out: it made a full server slower.
- **A password has at least 10 characters**, with no rules about digits and signs. It is never saved on the player's machine, so "Log in automatically" is only for
  playing alone.
- **Port 43600, 1000 players** unless told otherwise. The number is what one process was measured to hold.
- **Placeholder words:** "Join a server", "Make a new account", "You mutter to yourself", "If only.", "They would rather not." Colours: whispers violet, party green, world as
  the Line's orange; all in `content/ui/base.toml`.

## 2026-12-24: Excavation
- **Placeholder names and lines:** the site brush and pick, the survey drone, spoil, the dig sites and caches, the six finds, the sieve and the sorting table (`items/finds.toml`, `objects/digs.toml`).
- **Borrowed pictures and models** for all of them (a shiv for the brush, cells and cores for the finds) until the skill has been played.
- **Digging follows Archaeology's mechanics** (your ask): the first version felt like Salvaging. Kept: hotspots uncovered over many turns, a roving
  spot to follow, materials, screening, restoring as most of the XP. Everything named and written is ours. The roving spot is **your survey drone**.
- **Collectors (placeholders):** Wen and Idris, their lines, the four sets' names and prices, and finder's chits. Chits cannot be traded, so upgrades are earned by digging.

## 2026-12-23: the first trailer (Claude, placeholders until the user picks)
- **The tower's recorded voice tells it** ("Residents at home", `world/trailer.md`). It has made 14,602 announcements: forty years of nights.
- **Floor sixty-one is where someone still runs a bath**, from the pump hall's log. Nothing in the game says who. **Revisit** when that floor is designed.
- **A heavy blow always lands on who stays on the mark** (the user's yes, 2026-12-23), for at least half its most.

## 2026-12-23: quality passes on the world (Claude, while the user is away)
- **Each stretch of country has its own air** (`client/scripts/region_air.gd`). A: one wet night everywhere, as before. B: a day and night cycle.
  C: one night, but dusk still lies in the west and murk in the east. **Chose C**: it gives every place an hour of its own and keeps lamps
  meaningful. It rains on the Cross, the market, the causeway and a little in the woods; not in the Grainlands, the Cokeworks or
  Pleasant Acres. **Revisit if** you want a real day; take a place out of `PLACES` to have the old air back.
- **Footing gets its models before your walk.** The plan said grey until walked; you asked for the whole world finished meanwhile. The layout,
  sizes and rules stay as in the grey, and the grey models are kept, so your notes on the walk still apply. You approved the look from a finished
  corner on 2026-12-23. **Revisit** after the walk.
- **Pleasant Acres is one house copied seven times** ("Model 4"), with the same gnome and tulips, instead of seven wrecks: its horror is order.
  Three "Watch" screens on the east road went with the other city props. **Revisit if** Acres feels dull instead of wrong.
- **Places have a quiet sound of their own** (rain, wind, crickets, the works, the tower's pipes), synthesised. Claude cannot hear them: judged from
  spectrograms and levels only. The whole game now starts at 80% loudness. **Revisit** by ear; Settings > Sound turns them down or off.
- **The City's edges each get one use** (2026-12-24): the line ends at a welded Ministry door with a watchman still paid to guard it; the
  north ring is the Ministry's impound yard; arrivals are held in numbered pens (west), the dead files stand in the rain (east), and
  people live under the old water main (south), the one warm side. The queues at the gate stand still. **Revisit if** a side feels like a joke or a set instead of a place.
- **The impound yard's three people** (2026-12-24): "Yard clerk", "Claimant" and "Yard watchman" are job titles, not names,
  so they fit the queues' namelessness and cost nothing to rename. The claimant's bay is 24, the number the paint skips.
  **Revisit if** one of them earns a quest and needs a name.
- **The ring's people have placeholder names** (2026-12-24): jobs, not names (Number attendant, Claimant, Pump keeper, Grandparent), keys `npc.ring_*`. **Revisit** when one gets a story.
- **The Cokeworks' area names are descriptive placeholders** (2026-12-24): the Battery, the Pour, the Yard, the Coal End, the
  Canteen, Back Row, shifts A, B and C: what the people there would call them, cheap to rename (`docs/world/cokeworks.md`).
- **It rains a little on the Cokeworks now** (2026-12-24, was: soot instead of rain): heat and soot read against cold rain.
  **Revisit if** the brown air was better dry: `rain` in `client/scripts/region_air.gd`.
- **Classic controls and free running** (the user's choice, 2026-12-24): A and D turn, Q and E step aside, F interacts, Tab targets, no run energy (ADR 0037).
- **Dodge is `V`** (Claude, 2026-12-24): the user's answers gave dodge charges but the classic scheme no key for them. Two charges, 4 seconds each. **Revisit** after play.
- **Carried weight does nothing for now** (Claude, 2026-12-24): it only made running dearer. The numbers stay on the items.
- **Active combat, first numbers** (Claude, 2026-12-24; "seems fine for now", the user, 2026-12-25): parry on `C` (half a second, then 3 seconds' wait), an opening of 4 beats,
  half as much damage again, 15 adrenaline for a good answer, a global wait of 2 beats instead of 3, half the adrenaline from an ability used automatically.
  All to be tuned in play. **Revisit if** parries feel late over a real connection, or a beginner dies more than before.

## 2026-12-24: Bounty Hunting
- **Placeholder names** (Claude): the fixer is **Halka** (short, fits the Cross), her currency **markers** (the plan's word), and
  what they buy is **Handler's gauntlets**, **Jerky** and a **Hunter's mask**. All keys, cheap to rename.
- **Gauntlets are armour 3 on the hands** (Claude): the one worn slot Fabrication makes nothing for, so nothing of its is beaten.
- **A contract's pay waits at the fixer** (Claude): the last kill only says it is done, so a full pack loses nothing and the pay
  and the cleared contract are one step. A finished contract cannot be dropped.
- **Markers in the bank count when dropping** (Claude): else banking them would make re-rolling free.

## 2026-12-24: Trading between players
- **Offers are reservations** (Claude): things stay in the pack until the swap, so a crash or a disconnect has nothing to
  give back. Dropping, eating or wearing an offered thing is allowed and shrinks the offer, rather than being refused: one
  rule covers every way a pack changes, scripts included.
- **Both within 5 tiles** (Claude), any direction, same plane: room to stand apart, not to trade across a square.
  **Revisit if** it closes by accident.
- **Fighting lasts 6 beats past the last blow** (Claude), given or taken, or while a creature is after you.
- **Asking** (Claude): the request lapses like a party invitation and shares the pace of typing. `/accept` and `/decline`
  answer it, a party invitation first. Somebody ignored is told it was sent, and nothing reaches the other.
- **Every screen is numbered** (Claude) and an acceptance names its number, so a change that crosses an Accept on the wire
  cannot be accepted by accident. The last screen takes no changes to offers.
- **Rings mark what changed** (Claude) only once somebody has accepted: before that, offers are still being put together.
- **A left click on a player still walks** (Claude): "Trade with" is in the right-click menu, so crowds do not eat clicks.
- **The trade is engine code, not a script** (Claude): moving items between two saves in one transaction is a primitive
  like the bank's, with no rule in it that content would want to change.


## 2026-12-24: The Exchange, choices made while building
- **Numbers in `content/exchange.toml`** (Claude), beside `zones.toml`: slots, tax, window, price history and the limit by value
  (≤10: 1000, ≤50: 500, ≤150: 100, dearer: 10). No file means the Exchange is shut.
- **The limit is a sliding window** (Claude): "any 4 hours" is taken literally, so each purchase counts for 4 hours, rounded up to a
  minute. It is stored as time left, and time the server is off does not count.
- **Tax on each trade** (Claude), rounded down, so very small trades pay none. **Revisit if** people split offers to avoid it.
- **The clerk is Sorrel** (Claude, placeholder), on the pavement two tiles east of the bank, so that no other thing had to move.
- **A script opens the window** (Claude): `open_exchange()`, bound to any "Exchange" option, as banks and shops are.
- **The window is two pages** (Claude): your offers as six cards, and a form for a new one, which takes the lowest free slot.
  "Guide" beside the price sets it to the guide price.
- **What is retired or made untradeable is called off** (Claude) when the server loads or reloads content.

## 2026-12-24: Closing the rework's cuts
- **No generic container message for now** (Claude): each container has its own tested message, and nothing is blocked by that. **Revisit when** content wants a container of its own on screen.

## 2026-12-25: Running a realm, choices made while building
- **A dropped line keeps the character 30 s** (Claude), and in a fight until 6 beats after the last blow and nothing hunts it, but never over 5 min: some
  fights do not end. Leaving on purpose at peace is still at once. What was on automatic goes on fighting meanwhile.
- **Signing in takes the character over even from a live session** (Claude): the password is right, and the usual reason is a line that died without
  saying so. The old client is told. A server on your own machine still says "already logged in".
- **A second sign-in takes the first one's place in the line** (Claude), and moderators and operators do not queue: they are needed most when it is full.
- **`/eject`, not `/kick`** (Claude): `/kick` is already how a party's leader puts somebody out.
- **Being ejected is no way out of a fight; a ban is at once** (Claude). An ejected character lingers by the same rule as a dropped line.
- **Backups are the newest 14 days that have one**, the hour's copies above that (Claude): a server off for a month does not come back to an empty shelf.
  Restoring takes a lock on the database, so it cannot be done under a running server.
- **A mute or ban counts from the moment it is given** (Claude), also for somebody signing in just then. A rank given while its owner is on counts from their next sign-in.
- **Moderators neither see nor close reports about themselves** (Claude). Somebody muted can still `/invite`.
- **The client tries for two minutes to get back** (Claude), at once and then ever more slowly; in the queue there is no limit. It never tries again after
  being ejected, banned or signed in elsewhere: two windows would throw each other out for ever. The password is kept in memory only, while you play.
- **Coming back builds the world anew** (Claude): nothing old can be left over, but the Messages window starts empty. **Revisit** if that bothers you.

## 2026-12-25: Group play, choices made while building
- **A kill is the group's that did the most** (Claude), no longer whoever struck last: with others about, the last blow is luck or theft.
- **It counts for whoever did a fiftieth and is within 32 tiles** (Claude): a tap from the doorway earns nothing, and a bounty can be hunted together.
- **Ordinary loot goes round the party; a boss rolls for each** (Claude). No windows to roll in and no leader who hands out: nothing to argue about.
- **Copies are planes** (Claude, ADR 0039). **Instances in `content/instances.toml`** and not in `zones.toml`, which the map editor rewrites whole.
- **No lockouts, key or level to go in** (Claude): the fight is the gate, and friends at different points of the town's story can still play together.
- **The boss is held back by mending, not by numbers of people** (Claude): one strong enough may one day beat it alone, which is fine.
- **Superintendent, inspection gloves, the lift shaft** (Claude, placeholders): Concord's caretaker, still working through its tickets. It wears the
  Shunter's model half as big again until it has one of its own (`docs/design/art-wishlist.md`).

## 2026-12-25: The controls
- **Click to walk, RuneScape 3's way, is the one set of controls** (the user, 2026-12-25, over steering by keys and a view from overhead). It replaces the classic
  controls of 2026-12-24; running stays free (ADR 0040).
- **A step out of a blow goes back in by itself, any other step stays** (Claude): the user chose to keep the fight on a click away; staying put after every sidestep lost the boss fight.
- **`Space` dodges**, `V` too (Claude). **Revisit** if a dodge goes off by accident while reading a conversation.

## 2026-12-25: The playtest
- **Everything on the list is accepted** (the user: "I finished the whole playtest"), with no change asked for. Where the list asked a question, its default or what is built stands.
- **Combat becomes Old School RuneScape's** (the user), with the first of each choice in its plan (in git): the boss keeps its slam, no special attacks, creatures walk,
  slow healing, hits in tens.
- **Ripping a shutter pays more at every level and always costs more health** (it used to pay a new fighter less): creatures that walk are easier to live with. Its numbers are unchanged.
- **Health and the padlock are a small bar of their own** at the bottom of the screen (Claude), where the ability bar was. The implant charge shows only in Equipment.
- **The old parts are deleted** (the user, 2026-12-25: "Delete them"): abilities, adrenaline, parry, dodge, bleeds, stuns and implant charge (ADR 0041).
- **The Grip Brace is accuracy alone, at the same price** (Claude). The charge cell and the power pack are only goods: made, sold and handed in. **Revisit** when implants get a new job.
- **The Combat window shows max hit in the chosen style** (Claude), so that a style is seen to do something.

## 2026-12-25: Housekeeping decisions (the user, in chat, after the unfinished-work audit)
- **Merge `feat/new-skills` to `main` now.** Done: fast-forward 59ae129e..42ce0544, pushed. `main` and `feat/new-skills` are the same commit again.
- **Branch cleanup: duplicates only.** Deleted `feat/trade` (patch-equivalent duplicate), `quality/footing-full`, `quality/footing-wip`, `wip/greenhouse-stamps`, merged `worktree-agent-*` refs and merged-branch worktrees. Kept apart on purpose: `art/cutting-torch`, `art/server-stack`, `art/tower-grey`. 59 local branches and 5 worktrees remain; 56 branches are merged into `main`.
- **Order of work.** Close the editor/UI plans first, then replace implants (below), then build the Tower Clinic; online stage 5 (region processes) after. This replaces "stage 5 next" until the UI plans close.
- **Implants are replaced by a new combat style** (the user). Until the design lands, the Grip Brace stays accuracy-only. Needs its own plan; the combat triangle decision is part of it.
- **Trailers: decide later** (the user). *One night's work* and the collage predate Old School combat and need a reshoot under ADR 0041 before either can sell the game; *Residents at home* is combat-agnostic.
- **Dead Tower draft approved as drafted; build Clinic next** (after implants, per the order above). Placeholder names stay for now: Concord, the Constant Clerk, the Superintendent and the rest are renamed only when the user picks real ones.
- **The UI-from-data remainder is finished** (Claude, user sequenced it first): the make window is made from `content/ui/make.toml` (`make_close`, `more`, `make.title`, `make.lines`). Dialogue, departures, options, help, login, the `Esc` screen, ribbon and tracker stay hand-written: a 3D portrait, a drawn transit map, client-local sliders/checks/key capture and drawn chrome are what the format deliberately cannot say (`ui-format.md`). Maps and the minimap were already hand-drawn by design. The plan is closed (git history).
- **Implants-as-style design drafted** (Claude): fitted suites (striker, lancer, runner) gate which implant numbers count and set the triangle leg, legged fighters only (`plans/2026-12-25-implants-as-combat-style.md`, proposed). No code until approved; the Grip Brace stays accuracy-only meanwhile.
- **No implants; netrunning weapons instead** (the user, 2026-12-25: "get rid of implants as a separate system and have netrunning type weapons"; Claude recommended the merge): the implant container, slots, load, fitting and tab are deleted (ADR 0042). The Grip Brace is hands gear (+6 accuracy, sold outright by Dr. Lask); old fitted braces come back worn. A weapon's `leg` (striker/lancer/runner) and a creature's `fight.leg` carry the triangle at ±10% between legged fighters; the Superintendent is a striker. First runner weapon: the **signal jack**, melee reach, Fabrication 15, placeholder name and a borrowed thermal-lance model. The suites plan is replaced and deleted.
