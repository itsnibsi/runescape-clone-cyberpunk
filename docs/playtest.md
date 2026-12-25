# Playtest

In this order; each is a section below. The first and the third decide what is built next, so if you do only one thing, do the first.

0. **Click to walk again** (15 minutes): is this the set to keep? The other two are deleted once you say so.
1. **Running about** (10 minutes): only if you want the camera behind you after all. Pick it in Settings > Graphics > Controls first.
2. **Fighting back** (10 minutes): do the marks and the answers make a fight you want to be in?
3. **The caretaker in the lift shaft** (10 minutes): is this a fight worth calling four friends for?
4. **Losing your line** (5 minutes, two windows): do you trust the server with your character?
5. **Trading** and **the Exchange** (10 minutes): is it plain what you give and get?
6. **Bounties** and **Digging** (20 minutes): does one make you want another?
7. **The Dead Tower's town** (10 minutes): walk it.

When you have an evening: the quality passes (sound above all), the developer tools, the new look of the world, the map editor, and the old systems
whose rules are scripts now (combat, gathering and making, bank and shops): tests hold their numbers, only you can say whether they feel the same.

Start: `cargo run -q -p studio -- play` builds and starts the game. Everything is on `feat/new-skills`. Dev commands go in
the chat box.

## Click to walk again, 15 minutes
RuneScape 3's controls, with dodge and parry kept. A separate character, so your own save is not touched.

```powershell
cargo run -q -p studio -- play --db=D:/Projects/runescape-clone-cyberpunk/target/click.db --name=Clicker "--cmd=::tele salvage"
```

1. **Move.** Click the ground; then hold the button and lead yourself about. `W A S D`, the arrows or a middle-drag turn the camera, the wheel zooms.
2. **A working trip.** Take the pry bar, work a slag heap, take the scrap to the workbench.
3. **A fight.** `::tele dog`. Click a dog, `1` for an ability. As a blow is shown, click a tile away: you should step out and go back in by yourself. Then the same with `Space`, and `C`.
4. **Leaving.** Click away with no blow coming: you should stay there. An ability takes you back in.

Judge: is this the set to keep? Does holding to walk feel right? When you step out of a blow, is going back in by yourself what you want?
The Controls page still names `W A S D` after the old set. The other two sets are in Settings > Graphics > Controls.

## The caretaker in the lift shaft, 10 minutes
A boss for five. Alone you can look at it and lose; whether it is fun for five nobody has tried: bots of level 15 beat it in under three
minutes, and one of them alone never does. A separate character, so your own save is not touched.

```powershell
cargo run -q -p studio -- play --db=D:/Projects/runescape-clone-cyberpunk/target/shaft.db --name=Tenant "--cmd=::tele 22 150 -1"
```

1. You stand at the core door on floor 1. Right-click it > "Open". You are in the shaft, and it is yours: nobody else can walk in on you.
2. Look at it first with `::god` on. Which blow is meant for whom? The wide red one strikes everybody on its mark.
3. `::god` again to turn that off, and fight. Hurt badly enough, it slams wider and calls sweepers. Watch its health: standing still, you cannot get ahead of its mending.
4. Get knocked out. You wake at the clinic, and what you dropped waits outside the door, not inside.
5. With two windows on one server ("Joining a server"): `/party` the other, and go in one after the other. You should meet inside. Leave the party, go out and in: now you should not.

Judge: does the room feel like the inside of the tower? Is it plain that it mends itself? Would you want this with four friends, and what would each of them do?

## Losing your line, 5 minutes
Two windows on one server, as in "Joining a server" below.
1. In the first, start a fight, then close the window with the cross. In the second, look: the character is still there, and still being hit.
2. Sign in again within half a minute. You are where you were, with the same health.
3. Sign in as the same character from the second window. The first is told why it was closed.
4. Stop the server and start it again within two minutes. The client says it has lost the line, tries by itself, and comes back.

Judge: does the message tell you enough while you wait? Is 30 seconds too long to be left standing there?

## The Exchange, 5 minutes
Sorrel stands on the pavement by the bank in Brakeman's Cross. Two characters on one server make it real; alone, nobody
else trades.
1. Right-click Sorrel > "Exchange". "New offer" > "Sell": click something in the Inventory, set a price, "Make offer".
2. Log out. With the other character, "Buy": type a few letters of the same thing, pick it, set the price, "Make offer".
3. "Your offers": the bar is full and something waits. "Collect".
4. Log the first back in and collect the Scrip (1 in 100 is gone as tax).
5. Offer to buy something nobody sells, then "Call off" and collect your Scrip back.

Judge: is it clear what an offer takes from you and what is waiting? Is the guide price any help? Selling is only from
your pack, so most materials go 28 at a time at most: is that too few?

## Trading, 5 minutes
Two clients on one server ("Joining a server" below), both characters carrying something.
1. Right-click the other person > "Trade with". They get a line in Messages: they right-click you, or type `/accept`.
2. Right-click things in the trade window's Inventory (or click for the first choice) to offer them. "Remove" takes back.
3. Accept on both. Then take something out on one side: both acceptances drop and the other sees the cell ringed.
4. Accept, then Confirm on both. Check both packs.
5. Start another and walk away, or open a bank: it closes and nothing moves.

Judge: is it plain what you give and what you get? Is the ring round a removed item loud enough? Is 5 tiles right?

## Fighting back, 10 minutes
Creatures now show their heavy blows, and you can answer them. A filmed example: `studio godot play-bot answers`.
1. Find a feral dog on the Line. An orange tile under you is an aimed blow: press `C` as it flashes pale. Does the parry feel like your doing?
2. Do the same with `V` and a direction at the last moment, then with *Shove* (on the bar). Each should leave the dog reeling: hit it then.
3. East of the Cokeworks, fight a scavenger. The striped red square cannot be parried. Did you see the difference in time?
4. Down the manhole, the yard shunter. It gets worse at half health. Too hard, too easy, or about right with food?
5. Three dogs at once, with *Sweep* (Strength 5).
- Are the sounds, the short hang of a heavy blow and the camera kick enough, or too much? (Settings > Sound, and Graphics)
- Is walking away still the easy way out?

## Running about, 10 minutes
The controls with the camera behind you: pick them in Settings > Graphics > Controls. A separate character, so your own save is not touched.

```powershell
cargo run -q -p studio -- play --db=D:/Projects/runescape-clone-cyberpunk/target/running.db --name=Runner "--cmd=::tele 33 23"
```

1. **Move.** `W` `S` run, `A` `D` turn, `Q` `E` step aside. Hold the right mouse button and steer; both buttons run. Wheel right in, then right out.
2. **Jump and dodge.** `Space`, and `V` with a direction held. Two dodges, then they come back.
3. **Use things.** Walk up to a stall, a person or something lying about and press `F`; press it again to read on.
4. **Fight.** `::tele arena`, `::spawn feral_dog`, `Tab`, then `1`. Keep moving round it, then run: it should keep up and bite. Then `::spawn floor_sweeper`, and dodge its marked blows.
5. **Look about.** Run through the market, a house and out into the country. Say where something blocks the view.

Tell me: is it too fast, too slow, too stiff or too loose? Is the camera too near, too far, or too eager to come round? Is `V` right for the dodge?
Clicking the ground no longer walks; Settings > Graphics brings that back.

## Digging, 10 minutes
A separate character, so your own save is not touched. The question: is this its own skill now, or still salvaging?

```powershell
cargo run -q -p studio -- play --db=D:/Projects/runescape-clone-cyberpunk/target/digging2.db --name=Digger "--cmd=::tele 33 52"
```

1. **Follow the drone.** Take the brush by the sorting table and dig a kiosk. Your drone goes up over another: dig there, and go after it when it moves.
2. **Restore.** Take a broken find to the sorting table. A handset also needs scrap steel: `::item scrap_steel 5`. The crushed counters give plastic fast.
3. **Sift.** With ten spoil, use the sieve at the back of the grass.
4. **The pick.** `::item site_pick 1`: finds come up in two thirds of the turns.
5. **Collect.** Restore a handset and a ticket printer and take them to Wen beside the table. `::item finders_chit 105` buys everything Wen has.
6. **Later sites.** `::setlevel excavation 5; ::tele -12 18`, then `::setlevel excavation 15; ::tele 73 18`; Idris there wants the big ones.

Tell me: is following the drone pleasant or fussy? Do finds come too slowly? Do the chits make you want another set? Models and names are placeholders.

## Bounties, 10 minutes
A separate character, so your own save is not touched. The question: does a contract make you want another?

```powershell
cargo run -q -p studio -- play --db=D:/Projects/runescape-clone-cyberpunk/target/bounty.db --name=Hunter "--cmd=::tele 38 36"
```

1. **Take one.** Talk to Halka, the fixer beside you. At level 1 she gives slag rats or feral dogs, eight of either. `::item shiv 1` if you have nothing to hit with.
2. **Hunt.** Each kill that counts says how far you are. Ask her how it stands, then go back when it is done and take the pay.
3. **Drop one.** Take another and ask out of it: a marker, or free with none.
4. **Spend.** `::item marker 34` buys all three things she has.
5. **Later.** `::setlevel bounty_hunting 15` and take contracts until you have seen scavengers and the yard shunter.

Tell me: is eight the right number? Is the walk out and back worth it? Is the pay worth a contract? Names and models are placeholders.

## The Dead Tower's town, 10 minutes
It has its models since 2026-12-23. Judge size, mood and the walk first: the layout can still change. This starts a separate character in a
separate database, so your own save is not touched. Plan: `world/tower/plan_grey.png`.

```powershell
cargo run -q -p studio -- play --db=D:/Projects/runescape-clone-cyberpunk/target/footing.db --name=Walker "--cmd=::tele footing"
```

1. **The camp (2 min).** Walk north up the causeway to the fire. Turn once right round: the tower ahead, the Cross behind. Talk to
   Reeve by the board (you get a pry bar), then Sutter at the fire (line, food).
2. **In and out on foot (3 min).** North through the piers, over the basin, down the steps in the tower's gateway. Through the
   gate hall, once round the fountain, into the east arcade. Pry one shutter, then Rip the next; a rat will come. Walk back to the workbench.
3. **Stage 1, Lights (2 min).** To skip the gathering, stand by the board and type this, then click the board (Hand in):
   `::item scrap_steel 8; ::item cable_coil 6`. Look north. Then `::item cell_pack 2; ::item cooked_canal_fish 5; ::item charge_cell 1`,
   and hand in again. Walk Lamp Street, talk to the two at the kitchen, look up at the tower.
4. **Stage 2, Water (2 min).** `::tele floor1` and see the cell room (north-east) and pump hall (north-west), now open. Then
   `::tele footing`, `::item pipe_length 6; ::item servo_motor 2`, hand in, and walk to the south-east corner.
5. **Again:** `::reset quests` puts the town back to one fire.

By hand, without the `::item` lines, both stages should take about half an hour (computed, not played); `::setlevel attack 20` and
`::setlevel defence 20` make the sweepers easy.

**Questions**
1. From the fire, does the tower feel huge, and the camp small and poor under it? Is the town too wide, too empty, or right?
2. Fire to shutter and back to the bench is about 70 seconds. Too long, right, or too short?
3. Which single change made you look up: gate lamps, street, kitchen, tower windows, tank? Which did you miss?
4. Is the Cross's glow behind you a good contrast, or does it spoil the dark camp?
5. Steps down into the tower instead of a door on the level: fine, or wrong for a gate this big?
6. Inside, is it a dead palace or just a dark box? Can you always see where you are?

**Sweepers** now rear back and mark your tile every third swing: step off it before it fills. Is there time enough?

**What it cannot tell you yet:** how loud and how rich *Rip* should be is a first guess.

## Joining a server, 5 minutes
Everything here is one machine; for friends elsewhere, `docs/guides/host.md`.

```powershell
cargo run -p server -- --online --port 43600 --db target/realm.db
```

Then start the game twice (`cargo run -q -p studio -- play`), in two more terminals. In each: another name, tick "Join a server", address `127.0.0.1`,
a password of 10 characters or more, tick "Make a new account".

1. Find each other in the market. Type `/help`, then `/who`, `/w <name> hello`, `/r`, `/world`.
2. `/invite <name>`, `/accept` on the other side, `/p` to talk, `/leave`.
3. Close one and come back without "Make a new account". Try a wrong password once.

**Judge:** are typed commands enough for now, are the colours easy to tell apart, is the login screen clear? Default: yes to all.

## The quality passes, 25 minutes
Seen by Claude in pictures and short clips only; nobody has walked them, and nobody has heard the sound.
1. **Sound, with headphones (4 min).** Stand still for half a minute in Brakeman's Cross, `::tele -414 80` (Grainhold), `::tele 281 50`
   (the Cokeworks) and `::tele 22 82` (Footing). Can you tell them apart with your eyes shut? Any hiss, hum or loop that annoys?
   Settings > Sound has the levels.
2. **Light (3 min).** The same four, and `::tele 473 22` (Pleasant Acres). Is each an hour of its own? Is Grainhold too orange?
3. **People (3 min).** The noodle stall, `::tele 34 23`. Talk to someone sitting: they should stand, turn, and sit again. Trade with Pell.
4. **Animals (2 min).** Walk at the pigeons at `::tele 90 32`. Then `::tele -147 34` and wait for deer. Settings has a Wildlife choice.
5. **Pleasant Acres (3 min).** Neat and slightly wrong, or just dull? Read the notice by the overgrown garden.
6. **The City (5 min).** `::tele 938 46` (the queues: scroll all the way in), `::tele 1012 102` (noodles, back doors), `::tele 1014 -7`
   (washing, the clerk's hatch), `::tele 950 296` (the impound yard), `::tele 938 101` (the holding pens), `::tele 1235 101` (the dead files), the homes
   under the water main (`::tele 1128 -231`), then the welded door where the line ends, by x 1274, y 46: talk
   to both people there. Does it feel big and cold, or only empty? Does anything still hide you? Known: a shop front right beside you.
7. **People at work (3 min).** Walk the road from the City to Grainhold: clinic, crane truck, shrine, pier. Then `::tele -414 80` for the fields
   and `::tele 473 22` for the mowers. Can you tell what each one is doing without reading their name?

## Played by Claude, 2026-12-22
The user could not play and asked Claude to. Done with real clicks and keys on a copy (`studio godot drive`), judged from pictures. That
shows whether it works and reads well in a still; not whether it is fun, how it sounds, or how the beat feels.
- **Developer tools: all six steps work.** Found and mended on the way: a misspelt call inside a function was saved without a word; `F6`
  opened the lamp in front of the person pointed at; a refused save was followed by a second, wrong message, and mending the script
  alone in another program never got it taken up; "appears when" left out vars without `sync` and did not say so.
- **Combat:** dogs and a Shunter fought: hits, XP, health, adrenaline, drops, the Defence style (its XP goes to Defence), eating, Gash
  (bleeding), Hobble, One-two, Brace, and being knocked out (by `::die`: the clinic, and a cache with your things). Mended: eating said
  "You eat the cooked_canal_fish"; trees hid the fight, and now fade while they do. **For you:** does the fade feel calm on a walk
  through the woods? Graphics can turn it off. Not seen: how Controlled splits its XP, a one-hit XP drop for Strength.
- **Gathering and making:** fishing, salvaging, a shiv at the workbench, a fish at the cookfire. Mended: the workbench's list ran off the
  top and bottom of the screen; it scrolls now. Not played: burning, a full pack, walking away mid-turn (tests cover the rules).
- **The world, 25 places in stills:** handsome and lively. Three doubts for you: the same wet night, orange lamps and neon everywhere make
  the farms and wild roads feel less different than they should ("neon only where a city would have it"); roofs fill the view in the
  station alley. The bank's named place (`::tele junction.bank`) was across town from the bank; it is in front of Odile now, and a
  click on her opens it. City street took 16.9 ms a frame once and 14.9 the next time; the budget is 16.7.

## The developer tools, 20 minutes
On `feat/android-demo`. Commit first, or run it on a copy: these write to `content/`. Afterwards `git status` shows what you made.
1. **An item (3 min).** `F6`, Items, `Ctrl+N`, type a name, `Enter`, type what examining it says. Click the model and pick another.
   "Recipe for it", go back (`Alt+Left`), "Sell it in", pick a shop. `F5`: it is saved and in your bag.
2. **A person with a quest (4 min).** `F6`, People, `Ctrl+N`, a name. "Quest from them". Write over the red TODOs in the script and
   misspell a word such as `say` on purpose: saving should name the line. "Place on the map", click a tile, `Ctrl+S`. Then `F6`, Quests,
   `F5`: you stand beside them with the quest at its start. Talk to them.
3. **What is that? (1 min)** Point at anything in the world and press `F6`. Follow "Used by" to whatever names it.
4. **A street corner (4 min).** `F4`. `Ctrl+P` finds any command by name. `9` scatters what is in hand over a brushed area. Hide and lock
   in the Layers tab. Watch the light and triangle meters at the bottom right.
5. **Something that comes and goes (2 min).** Select a thing, give it "appears when" a var in the inspector, `F5`, then `::var <name> 1`.
6. **Edit outside (1 min).** With the game running, change a price in `content/data/` in your own editor and save. Messages should say
   "Data reloaded." Now break the line: it should say which one, and the game goes on.
7. **Change the bank (4 min).** Point at your inventory and press `F7`, then Bank. Click "Deposit all", then `button` at the bottom left: a new
   button stands under it. Give it a text, the intent `deposit_all`, and `gear` for "worn when shown". Drag the search box to under
   the slots. "The look", amber, a little redder. `F5`, and open a bank. The shop, equipment, skills, character, journal, abilities and
   messages can be changed the same way; until you do, they should look and work as before.

Did you have to open a file? Where did you wait or guess? Are `F4` for maps, `F6` for data and `F7` for windows easy to remember?

## The new world
`::tele x y` takes you to a place. Every place was looked at in pictures; nobody has walked it for an hour.
1. **Brakeman's Cross** (the spawn): walk the alleys and the yard. Busy or cluttered? Can you tell what is clickable?
2. **The market** (`::tele 149 18`) and **the City** (`::tele 958 46`, then walk east under the arch to the Clerk and the storefronts;
   `::tele 1001 140` is the lane under it). Tall things there turn transparent when they hide you.
3. **Quiet places**: Pleasant Acres, Grainhold, the Cokeworks and the roads between. Are they different enough from each other?
4. **Wait by the Line** for a few trams: a black freight with one red eye comes through now and then and does not stop.
5. **Salvage one heap** until it is picked clean. Too often, too long, or fine? (`runs_dry` in the object's TOML.)
6. **The tower wakes.** In Brakeman's Cross type `::var footing_band 1`, then up to `6`; `0` is dark again. Look north, and again from
   `::tele -414 14`. Does one band feel like a reward? Is the lowest the right one to start with?

Yes or no: the constant light rain; this much neon in towns; the player's glow through walls; the names Concord and the Constant Clerk.

## Map editor
Press `F4` in the game. Keys are listed in `docs/design/map-editor.md`. Commit first if you want an easy way back: saving
writes `content/maps/`.
1. **One market corner.** Pick things in the palette (`/` searches), click to place, `Shift`+drag for a row, `4` to paint
   the ground.
2. **One mirrored tower wing.** `M` for the mirror, `3` and drag a room, then a doorway on one of its edges. Both sides
   should follow; `Alt` edits one.
3. **Play it.** `F5` saves and stands you where the pointer was, without a restart. `F4` brings you back to the same view.
4. **Lose something on purpose.** Make an edit, end the game from Task Manager, start again and press `F4`: it should
   offer the work back.

5. **Click among crowded things.** Hover the platform by the spawn and the poles beside it: what lights up is what a click
   takes. Click again on the same spot for what is behind; `Alt`+click lists everything there.

Did you have to open a file? What was slow, hidden or annoying?

## Combat

Try, in the east (feral dogs, slag rats) rather than the market, which is a safe zone:
1. **A fight start to finish.** Attack a feral dog. Swings should come on the beat, hits and misses show, XP drops
   appear for the style you chose, and the dog drops its bone. Does it feel the same as before the change?
2. **Styles.** Switch Attack, Strength, Defence and Controlled in the Character window and kill a few: the right
   skills get the XP.
3. **Eating.** Take damage, eat a fish: "You eat the fish. It heals N.", the next swing is delayed.
4. **Abilities.** Press an ability with a bleed or a stun (Gash, Hobble) and one that hits twice (One-Two). Effects
   show on the target.
5. **Being knocked out.** Let a few dogs take you down: the clinic wakes you and bills by combat level.
6. **A creature made of nothing but data.** `::spawn` works on any creature; the tests add a wolf and a halberd with
   one TOML file and no Rust. If you want to see that yourself, add them to a file under `content/data/`, run
   `cargo run -p content-check -- --write`, and `::spawn` the wolf.

## Gathering and making
`::item pry_bar` and `::item hand_line` give the tools.
1. **Salvage** a slag heap and **fish** a spot: the start line, the animation and progress, items and XP on the beat.
2. **Cook** the catch at a cookfire: the Make window, "all", and some fish burning at a low level.
3. **Fabricate** at a workbench, from the window and by using the ingredient straight on the bench.
4. **Walk away mid-turn**: work stops and nothing is given. A fight or a tram ride should stop it too.
5. **Fill your pack**: "Your inventory is full." and the work ends.

## Bank and shops
In Brakeman's Cross, with `::item scrip 500`.
1. **Bank** with Odile or at a booth: deposit one, some and all, take from the middle of the bank (the gap closes), withdraw
   into a nearly full pack.
2. **Buy** from Bel's stall: one, then more than you can pay for, then more than there are. **Sell** something back at half.
   A sold-out line comes back one every 30 seconds.
3. **Wear** a hard hat and a nail gun with nails, swap one worn thing for another, take one off with a full pack.
4. **Lose something, then buy it back**: be knocked out twice while carrying something (`::die`); the first lot is then at "Found goods" in the market (`::tele market`).
   Three times the price: fair, or too harsh?

Tell me what feels off. Nothing else waits.
