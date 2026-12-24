# Dead Tower slice: content and text

Companion to `pitch.md`. **Built in grey 2026-12-23** (`plan_grey.png`, `content/data/quests/footing.toml`), **modelled the same day**
(`tools/blender/neon/footing.py`, `client/models/neon/footing/`; grey files kept): Lights, then Water, with their items,
sources, enemies, recipes, stall and board. Not built: Clinic, the choice between projects, Ibby, announcements, notices and hints. Where the two
differ, `content/` is right. All names and numbers are proposals. `[waits]` marks what needs `docs/plans/2026-12-22-tower-engine.md` or more; the rest should work today.

## Items
Reused unchanged (they keep their examine lines): `item.pry_bar`, `item.hand_line`, `item.ration_bar`,
`item.scrap_steel`, `item.copper_wire`, `item.spent_cell`, `item.charge_cell`, `item.raw_canal_fish`,
`item.cooked_canal_fish`, `item.burnt_fish`, `item.rag`, `item.pipe_length`, `item.servo_motor`, `item.scrip`.

| New key | Name | Value | g | Stacks | Model (stand-in) | Examine |
|---|---|---|---|---|---|---|
| `item.cable_coil` | Cable coil | 8 | 600 | no | copper_wire | Wound neat. Somebody will want to know it was you. |
| `item.cell_pack` | Cell pack | 6 | 500 | no | charge_cell | Three tired cells, agreeing for once. |
| `item.med_case` | Med case | 30 | 2500 | no | empty_tin | Seal unbroken. The date is a matter of opinion. |

All tradeable. `item.servo_motor` (70) and `item.pipe_length` (12) stay bulky, as they are.

## Sources
All are objects with `options = ["Salvage"]`, `tool = "item.pry_bar"`, chance 65 to 92. "Gives / dead" is depletion
`[waits]`; until then they never run out. 100 beats is 60 s.

| Key | Name | Gives | Level, XP | Gives / dead | Examine |
|---|---|---|---|---|---|
| `object.causeway_wreck` | Wrecked hauler | `item.scrap_steel` | 1, 15 | 2-3 / 100 | Stopped a short walk from the gate. Everyone does the maths. |
| `object.gate_wreck` | Security cart | `item.scrap_steel` | 1, 15 | 2-3 / 100 | Parked across the hall. It was holding someone back. |
| `object.wire_shutter` | Wire shutter | `item.copper_wire` | 1, 15 | 3-4 / 100 | A shop shutter with a motor still wired behind it. |
| `object.delivery_cart` | Delivery cart | `item.scrap_steel` | 1, 15 | 5-6 / 100 | Still carrying forty-storey lunches. Do not open the lunches. |
| `object.cell_rack` | Cell rack | `item.spent_cell` | 5, 20 | 3-4 / 100 | Rows of amber lamps. Most of them are lying. |
| `object.pump_scrap` | Stripped pump | `item.scrap_steel` | 1, 15 | 5-6 / 100 | Someone took the good parts and left a note. No note now. |
| `object.pharmacy_cabinet` | Pharmacy cabinet | `item.med_case` | 5, 25 | 1-2 / 100 | TAKE ONLY AS DIRECTED. The director has left. |

- The moat spot is `npc.fishing_spot` with one placed position, so it never drifts.
- **Pry / Rip**: *Pry* the shutter for 1 wire a success; *Rip* gives 2 at 15 XP each. Each Rip that
  succeeds is heard 12 tiles off by what starts fights (8 until rats learned to run, 2026-12-24). Ten simulated minutes (`shutters_tests.rs`),
  wire / damage taken, mean of 24: at combat levels of 1, Pry 40 / 535, Rip 38 / 610; at 5, 65 / 301 and 78 / 378; at 15, 135 / 0 and 153 / 163.

## Enemies

| Key | Name | Lvl | Health | Att/Str/Def | Speed | Sight, leash | Respawn | Examine |
|---|---|---|---|---|---|---|---|---|
| `npc.tower_rat` | Tower rat | 6 | 25 | 2/2/1 | 4 | 4, 6 | 25 | Fat on forty years of pantries. It has seen you. |
| `npc.floor_sweeper` | Floor sweeper | 10 | 45 | 5/8/3 | 8 | 4, 8 | 60 | Concord housekeeping. You are the mess. |

- A new rat, so `npc.slag_rat` keeps its blind level 2 everywhere else (the pitch said change the rats).
- Rat drops, main table: `item.rag` 6, `item.copper_wire` 1-2 at 2, nothing 4 (rag is 1 in 2).
- Sweeper drops: `item.servo_motor` at 1, `item.scrap_steel` 1-2 at 1 (as built: one or the other, from the drop table).
- Models: `creatures/slag_rat.tscn` for both until the sweeper has one. Wind-up and dodge `[waits: step 7]`.

## Recipes

| Key | Station | Stat, level | XP | In | Out | Status |
|---|---|---|---|---|---|---|
| `recipe.cable_coil` | `object.workbench` | Fabrication 1 | 15 | 3 `item.copper_wire` | cable coil | new |
| `recipe.cell_pack` | `object.workbench` | Fabrication 1 | 20 | 3 `item.spent_cell` | cell pack | new |
| `recipe.charge_cell` | `object.workbench` | Fabrication 3 | 25 | 1 spent cell, 2 wire | `item.charge_cell` | exists |
| `recipe.pipe_length` | `object.workbench` | Fabrication **3** (was 12) | 60 | 2 `item.scrap_steel` | `item.pipe_length` | change |
| `recipe.cooked_canal_fish` | `object.cookfire` | Cooking 1 | 15 | 1 raw canal fish | canal fish | exists |

The barrel fire must be `object.cookfire` (recipes name one station). The cokeworks "Pipe run" job keeps its own
level 12, so lowering the recipe opens nothing there.

## Stall and bank
`shop.footing_stall`, "Sutter's stall": ration bar 20, hand line 3, pry bar 3. No rags, steel or med cases (the board
asks for them). It pays half value, the only scrip in the slice.
`npc.footing_sutter` has `options = ["Talk to", "Trade"]` and `shop = "shop.footing_stall"`. It is open from the start:
no script verb opens or gates a shop, so the pitch's "stall appears after Lights" `[waits]` on a separate stall keeper
placed by condition (step 3).
`object.footing_bank` ("Bank crate", option `Bank`): *A vault door bolted to a crate. The crate is the weak point.*
`npc.footing_reeve` has `clinic = true`, so a knockout wakes you beside Reeve.

**Free tools:** Reeve gives a pry bar, and Sutter a line, only if you own none **and** hold less scrip than its value
(8, 5). That stops a sell-and-ask loop from printing money.

## The board
`object.footing_board` ("Build board", options `Read`, `Hand in`): *Chalk, nails and one person's handwriting.*
Hand in takes whatever you carry toward open lines. Each take is one `exchange`, then the count, then the line.

| Line var (done) | Needs | Board text | On completion | Reward XP |
|---|---|---|---|---|
| `var.footing_lamp` | 8 steel, 6 coil | GATE LAMP. So we can see who's coming. | The gate lamp comes on. Cell room unbarred. | Salv 60, Fab 90 |
| `var.footing_street` | 2 cell packs | STREET. So nobody else finds the ditch. | Lamp Street lights, one post at a time. | |
| `var.footing_kitchen` | 5 canal fish | KITCHEN. Sutter says five. Sutter means eight. | Steam from Sutter's kitchen. | Cooking 30 |
| `var.footing_band` | 1 charge cell | THE TOWER. Just to see. | The lowest band of windows lights: the only one in view from the town. | |
| `var.footing_tank` | 6 pipe lengths | WATER: TANK. Legs first. | The tank stands up. | |
| `var.footing_pumps` | 2 servo motors | WATER: PUMPS. They're upstairs. Sorry. | The pumps thump. Washing goes up. | |
| `var.footing_beds` | 4 rags | CLINIC: BEDS. Clean is a direction. | Four beds, made. | |
| `var.footing_machine` | 4 med cases | CLINIC: MACHINE. The one that works. | The machine hums. | |
| `var.footing_broth` | 6 canal fish | CLINIC: MEALS. Patients stay if fed. | Two patients stay. | |

Partial counts live in `var.footing_<line>_count` (`lamp_steel` and `lamp_coil` for the lamp). All vars are synced
ints. The tower band works (`var.footing_band`: 1 is this line, 2 to 6 are for later projects). Lamps `[waits: step 5]`, tank, washing, beds `[waits: 2]`, people `[waits: 3]`; until then the
completion is a message. Barriers work today: `cleared_by` on the cell room (`var.footing_lamp`), pump hall
(`var.footing_lights`) and pharmacy (`var.footing_clinic_open`, set when the clinic is chosen or second).

Lines on hand-in (`message`):
- Part: `Chalk on the board: {have} of {need}.`
- Nothing to give: `Nothing on you that the board wants.`
- Lights done: `Every line under LIGHTS is struck through. Somebody down the street is clapping.`
- Project done: `The line is struck. Then, after a moment, underlined.`

## Town stage and journal
One quest, `quest.footing` ("The Dead Tower", giver Reeve, region Footing), var `var.footing_stage`:

| Value | Name | Set when | Journal |
|---|---|---|---|
| 0 | not_started | | Reeve, by the board in Footing, has a use for spare hands. |
| 1 | asked | Reeve's intro | The gate lamp needs 8 scrap steel and 6 cable coil. |
| 2 | lamp | gate lamp done | The gate lamp is lit. Street, kitchen, and the tower itself are next. |
| 3 | lights | all four Lights lines | Lights are done. Water or clinic: the board wants one first. |
| 4 | one_done | first project | One project stands. The other is waiting. |
| 5 | both | second project | Water and clinic. Someone new is on the road with a cart. |
| 6 | ibby | Ibby's scene | Ibby wants to know what else is up there. So do I. |

`var.footing_pick`: 0 none, 1 water first, 2 clinic first.

## Reeve
`npc.footing_reeve`, role "Board". Examine: *Writes everything down. Has started on you.* Dry, tired, counts.

**Stage 0**
> New. Good. We're short.
> Short of what? *Light. Water. A doctor. Patience, mainly.*
> Who are you? *I run the board. The board runs the rest.*
> What's in the tower? *Parts. Rats. Forty years of nobody taking the bins out.*

Any of the three returns to the list; fourth option: *What do you need?*
> Gate lamp. Eight steel, six coil of cable.
> Wrecks on the road for steel. Wire's inside, east side. Coil it at the bench.
> Take this. I want it back. I won't get it back.

(Gives pry bar; stage 1.) Then: *Sutter's by the fire. Eat before you go, not after.*

**Stage 1:** *Eight and six. You've done {s} and {c}.*
- Where's steel? *The road. Safe. Thin.*
- Where's wire? *East arcade shutters. Three wire to a coil. The rats are free.*
- I lost the bar. *Of course you did.* (rule above; otherwise *You've got one, or the price of one.*)

**Stage 2:** *A lamp. I'd forgotten what my handwriting looks like after dark.*
- What's next? *Three lines, any order. Cells are behind the door you couldn't open yesterday.*
- Cell packs? *Three spent cells, at the bench. Two packs.*
- Charge cell? *One cell, two wire. Same bench. Don't lick it.*

**Stage 3, not picked:** *Lights. Done. I had a line ready and everything.*
> Water or clinic. Both, eventually. One first.
- Water. *Six pipe, two motors. Motors are walking around the atrium, sweeping.* (pick 1)
- Clinic. *Rags, med cases, hot fish. Pharmacy's behind the arcade. I've unbarred it.* (pick 2)
- Let me think. *Think near the board.*

**Stage 3, picked:** water *Pipe's two steel, at the bench. The motors object to leaving.* / clinic *Rats have rags.
Sutter has opinions about broth.*
**Stage 4:** water standing *There's a queue at the tap. A queue. I nearly wept. Now the clinic.*
Clinic standing *Two people slept indoors and complained about it. Lovely. Now water.*
**Stage 5:** *There's a kid with a cart at the south end asking for you. Not for me. Noted.*
**Stage 6:** *Ibby wants to go higher. I've opened a new page. Don't make me close it.*

**You woke beside Reeve** `[waits: no script event for waking]`: *Third thing today I've had to carry.*

## Sutter
`npc.footing_sutter`, role "Cook". Examine: *Stirring something and listening to everything.* Warm, gossips.

**First talk (any stage):** *Look at you, all elbows. Here.* (hand line, 2 ration bars, once; `var.footing_sutter`)
> Fish in the moat, cook on my fire. You'll burn a few. I did. Still do, when the talk's good.

| Stage | Opening line | Options and answers |
|---|---|---|
| 0-1 | Has Reeve given you the face yet? | **Which face?** *The sums face.* **Any advice?** *Eat when you're hurt, love, not when you're dead.* |
| 2 | Saw the gate from here. Cried into the pot. Improved it. | **The kitchen?** *Five fish, cooked. Raw is just a promise.* **Heard anything?** *Reeve sings. You didn't hear it from me.* |
| 3 | Sit down. No, you can't, there's one stool. | **What's Reeve like?** *Kept this place counted through two bad winters. Don't tell them I said.* |
| 4 water | Washed my apron. It's a different colour. Who knew. | **Gossip?** *A tap neighbour says the lift hummed last night.* |
| 4 clinic | Took broth up. One of them asked for salt. Recovering. | **Gossip?** *The patients are betting on the sweepers.* |
| 5-6 | That kid ate three bowls and asked how my stove works. | **Ibby?** *Harmless. Takes things apart. Watch your spoon.* |

Fish options at any stage with none cooked: **Burnt one.** *That's not burnt, that's committed. Try again.*

## Ibby
`npc.footing_ibby`, placed at stage 5 `[waits: 3]`; today placed from the start as a traveller with the stage 0-4 line.
Examine: *A cart, a kid, and more screwdrivers than pockets.* Fast, funny.

**Stage 0-4:** *Not open. I'm not open. Is that a tower? Don't answer, I can see it's a tower.*

**Stage 5:**
> You're the one. Lamp, pipes, the lot. I saw it from the ridge and turned the cart round.
> Quick one: up there, do the machines still talk? Like, in sentences?
- Some of them. *SOME. Okay. Okay okay. Do they answer?*
- They try to sweep me. *Rude. Fixable. Probably fixable.*
- Who are you? *Ibby. I open things. Closing them is a growth area.*

All three lead to:
> Here's me. You go up, you bring me one that talks. I make it talk sense.
> What else is up there?
- No idea. *Best answer. Best possible answer.* (stage 6; slice ends)
- Find out yourself. *With these legs? I'm bringing the cart. You're bringing the legs.* (stage 6)

**Stage 6:** *Still here. Drew the pump hall from your description. It's mostly arrows.*

## Townspeople (`says`, one line a talk) `[waits: 3]`
- `npc.footing_tap_a`: *Cold water. Out of a pipe. Like a king.* / *Don't tell me the next one broke.*
- `npc.footing_tap_b`: *I've washed this twice for the joy of it.* / *The tank knocks at night. Friendly, I've decided.*
- `npc.footing_patient_a`: *The machine says I'm fine. I'd like a second machine.* / *Fish again. Bless.*
- `npc.footing_patient_b`: *Best bed I've had. Low bar. Cleared it.* / *It beeped at me. Kindly, I think.*

## Town things

| Key | Examine |
|---|---|
| `object.footing_gate_lamp_dark` | A lamp with nothing in it. It faces the road out of habit. |
| `object.footing_gate_lamp_lit` `[waits: 2]` | You did that. It buzzes. |
| `object.cot` (exists) | keeps its line |
| `object.salvage_water_tank`, `object.salvage_medical` (exist) `[waits: 2]` | keep their lines |
| `object.footing_fountain` | Dry. Coins in the bottom. Nobody has been that desperate yet. |
| `object.footing_mural` | Painted tower, every window lit, every family waving. |
| `object.closing_door` | A printed card: CLOSING EARLY TODAY. Every door has one. |
| `object.cell_room_bar`, `object.pump_hall_door`, `object.pharmacy_grille` | Barred from this side. / No power, no door. / Locked. Reeve has views on the key. |
| `object.west_arcade_seal` | Sealed with foam and a polite notice. |
| `object.tower_core_door` | Very shut. |

## Concord announcements
Objects `object.concord_speaker_<room>`, option `Listen`, shared examine: *A speaker behind a smiling grille.* Read as
`message`. Playing by itself on entry needs a room-entry trigger that neither engine nor plan has `[waits]`.

- **gate:** "Welcome home to Concord. You're expected." / "Please have your resident smile ready."
- **atrium:** "Housekeeping is in progress. Kindly do not be in the way." / "The fountain is resting."
- **arcade:** "Shops close early today. We thank you for hurrying." / "Today. Today. Today."
- **cell room:** "Backup power will last seventy-two hours. There is no need to plan beyond this."
- **pump hall:** "Water pressure is being optimised. Residents above floor nine may experience savings."
- **pharmacy:** "One per household. Households are being reassessed."

## Resident notices
Option `Read`, all working today.

| Key | Text |
|---|---|
| `object.notice_gate` | CONCORD: A PLACE THAT KEEPS YOU. Exit permits available at the desk. (There is no desk.) |
| `object.notice_arcade` | To the shop on 2-East: you shut at noon with my mother's prescription inside. I'll come tomorrow. |
| `object.notice_atrium` | Sweeper schedule. Please keep children off the floor between sweeps. "Between" is crossed out. |
| `object.notice_cells` | Do not take cells home. Signed, management. Under it: We're cold. Signed, floor 6. |
| `object.notice_pharmacy` | Queue numbers 1 to 400. The roll stops at 212. |
| `object.pump_log_1` | Pressure low on the upper floors. Reported. Told it's within comfort. |
| `object.pump_log_2` | Day shift didn't come. Stayed on. Pump two is running hot. |
| `object.pump_log_3` | Same hand now, every entry. I've stopped writing times. Someone upstairs is still running a bath. |

The log objects are named "Maintenance log": *Grease thumbprints up to the last page.*

## First-run hints
`message`, once each. Only moments a script already sees work today.

| Moment | Hint | Hook |
|---|---|---|
| Reeve gives the bar | Equip the pry bar from your pack. It works as a tool and as a weapon. | dialogue |
| Sutter gives the food | Click a ration bar to eat it. Food heals. | dialogue |
| Stage set to 1 | Your journal says what Footing needs. Hand things in at the board. | dialogue |
| First hand-in | You can hand in part of a line. Nothing is lost or goes bad. | board |
| First blow on a rat | Rats fight back. Walk away to break off. | `combat/xp.luau` |
| First meal eaten | The bank crate keeps what you don't want to drop. | `combat/eat.luau` |
| First entry indoors | Only the town is safe. | `[waits]` trigger; until then, `object.notice_gate` follow-up |
| First salvage, full pack, empty node | (empty node: "That's stripped. Give it a minute.") | `[waits: 1]`, shared gather loop |

## Time budget and levels
Counts, chances, walking and enemy stats match the pitch's model, so **24.8 active minutes** (37 to 50 real) stands;
I did not rerun a sim. Unmodelled and only lengthening it: depletion (about 10 refills or route swaps), Rip pulls,
rats now level 6 with sight. A rag at 1 in 2 matches the pitch.

XP by hand, including the hand-in rewards, expected burns aside:

| Skill | After gate lamp | After Lights | After slice |
|---|---|---|---|
| Salvaging | 450, level 5 | 620, level 6 | about 900, level 8 |
| Fabrication | 180, level 3 | 245, level 3 | 605, level 6 |
| Cooking | 0 | 105, level 2 | 195, level 3 |

The rewards are load-bearing. Without the lamp's Fabrication 90, a player doing the tower line first is stuck below
level 3 and cannot make the charge cell. Without its Salvaging 60, wire picked off rats (no XP) can leave the cell room
locked by level. The buffer covers about four such drops.

## Riskiest choices
1. Hand-in XP rewards: not in the pitch, and the level gates depend on them.
2. A separate tower rat at level 6 with sight may be too much for a level 3 newcomer with 100 health.
3. Before steps 1-3, the town does not visibly change: the slice's main promise cannot be judged.
4. Concord's voice could read as the usual cheerful dead megacorp; the pump log has to carry the drama.
5. Two motors by an even chance each: an unlucky player fells many sweepers for the pumps.
6. The stall being open from the start departs from the pitch. (An empty bank is fine: the clinic bill takes nothing.)

## Look

- **Footing** is made of what fell off the tower: cladding panels, lift doors, tram windows, Concord's boards hung
  upside down, tarps and tyres. At stage 0 the barrel fire is nearly the only light. Each stage lights or adds
  something (`lamp` cables from the works, `street` cables along the road, `kitchen` table and stools, `pumps` vegetable
  beds, tap and lantern lines). `var.footing_band` belongs to the tower's windows alone: the world smoke counts them.
- Every dark/lit pair of models shares one silhouette.
- **Floor 1** is Concord's dead concourse, laid out in pairs (runners, marble squares, benches, planters) with forty
  years on top (moss, fallen ceiling). Amber emergency lamps only.
- **The whole of it is modelled** (kit `tools/blender/neon/footing.py`, grey models kept), after the user approved the
  Reeve's-yard sample. Dressing never stands on a route; the flat things and fallen ceiling do not block at all.
- Lamps come in three strengths (one slowly failing); the build board flies a notice on its south post so it reads
  from the road.
- Every model keeps the box of the grey one it replaced (gate piers and hall columns 15 m, partitions 4 m).
- At stage 0 the south yards are found by cold cloud-light, pale footpaths, two banked drums and a tired lantern
  (which goes out when the street lights). The last stage strings bunting and lanterns over both roads and opens two
  green stalls. `client/plays/footing.txt` walks the errands and floor 1.
