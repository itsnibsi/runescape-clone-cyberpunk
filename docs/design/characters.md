# Characters

- **Art:** Quaternius "Ultimate Modular Men / Women" (CC0). Both builds share one 62-bone skeleton and the same 24 clips,
  so this is the game's humanoid skeleton: animations and later gear fit both. Art from elsewhere needs retargeting.
- **Cast:** players are `models/characters/traveller.tscn` (jacket rust orange for you, moss green for others). NPCs name
  their model in content; the builds are in `client/models/characters/`. A painted variant is a scene instancing a build with
  `metadata/build` (for stride) and `metadata/paint` (material name to colour); choosing your own is in the backlog.
- **Code:** `client/scripts/character.gd` loads, repaints by material name and cross-fades clips. `client-ext` reports
  standing, walking or running from the step being drawn (`EntityTable::motion_at`), with 100 ms of grace so a late step
  does not read as a stop.
- **Standing about:** an NPC with an entry in `client/life/people/poses.json` takes a pose while it stands; one without
  stands as before. An entry is keyed by the NPC's tile (`"x,y"`, with `who` naming its kind) or by kind (`keys`): `pose`,
  `face` (quarter turns from south, or a tile), `at` (where the body is drawn, in tiles with fractions: the stool), `seat`
  (its height, m) and `prop`. The pack has no sit, lean or work clips, so `life_shapes.gd` builds them on the skeleton (hips,
  hands and feet placed, knees and elbows solved over `Idle`) and bakes each into an animation once, so a sitter costs what
  a stander does. `life.gd` gives each its own speed and phase, a look round or a scratch now and then, and what it holds.
  Walking ends the pose; being talked to or struck ends it for a few seconds. A new scene: move the NPCs on the map
  (take their `wander` off), add the entries, and look from the ordinary camera and from close.
- **Feet:** each model's `STRIDE` entry is the ground speed its clips were made for, measured from the planted foot. A
  new model needs its own entry, or its clips play unscaled and the feet skate.
- **Gear:** `character.gd`'s `wear` takes the worn models; each says in its metadata where it goes
  (players' gear is built by `tools/blender/neon/items.py`, what townsfolk wear by `people.py`):
  - `bone`: hung on that bone, placed in the bone's own space (from the wrist: +y down the hand, +z away from the body).
  - `fitted`: instead placed around the body as the mesh was skinned, for things shaped to it (the hard hat). The bind
    pose has the arms straight out, so this is no use for hands.
  - `body_part`: shows a part the build already has. Players' backpack is hidden until a pack is worn.
  - `hair`: `trim` leaves out the hair wholly above `brim` metres; `hide` leaves out all of it.
- **Dressing an NPC:** beside `build` and `paint`, a variant scene's metadata may set `wears` (worn models, such as
  `neon/people/*`), `skin`, `shine` (material name to glow), `sleeves` (a colour: covers bare arms), `drop` (materials of the
  head to leave out), `shave`, `scale`, and a worn model may ask to be held upright (`hold`: umbrellas, lanterns).
- **Cost:** people far off are animated every few frames and not at all off screen (`character.gd`, `tend`).
  The skinned parts of a person are drawn as one mesh with the colours in its vertices (`character_merge.gd`), a
  surface and one more for each thing that glows; the parts stay in the tree, only out of drawing range.
  Building a person is the dearest thing at login, so what people dressed alike share is worked out once: materials,
  cut hair and sleeves, mesh readbacks and the merged mesh. The nearest people are built first.
  Per frame, someone standing still is placed only when their tile or the ground changes, someone settled and out of
  the picture is left alone, and the hover describes only those the pointer's ray goes through.
- Not yet: attack and wave clips (working plays `Interact`), clothing on the body and legs (backlog).

## Visual families (direction, not built)
Six broad reads from `../world/art-direction.md` > People, told by silhouette first: scavenger (bulky pack, layers,
tools), technician (goggles, belt, apron), mercenary (reinforced shoulders, visor), civilian (ordinary clothes, one
low-grade mod), corporate remnant (identical, clean, advanced gear), outcast (asymmetric, exposed machinery). They
are NPC roles more than classes; an NPC takes the family its job suggests (dockhand, medic, clerk, guard).

**Silhouette rule:** a modification must change the silhouette by at least about 20 cm, or it will not read at
20 m in rain. An eye lens alone fails; pair it with a goggle/visor band. A mod is a worn model on the existing
sockets (head, hands, back, body_part above), plus a repaint by material name — no new skeletons.

First build list (storyboard review, 2026-12-20; worn gear, cheapest first):
- **Salvage technician:** bulky pack, headlamp, thickened prosthetic forearm (segmented steel sections and joint
  spheres, one amber charge dot), utility belt of tools. Reads: broad shoulders, rectangle pack.
- **Civilian / vendor:** ordinary clothes with one low-grade mod — goggle band with a cyan lens bar, or a pale
  jaw-plate panel. Reads: normal figure, one hard metal/tech detail.
- **Medic:** clean apron over rust clothes, spine-port strip down the back with a cable to the med bay, lamp head.
- **Corporate guard / clerk:** identical clean pale uniform (`#C9CBC4`), shoulder pads, visor band, one cyan
  chest badge. No dirt: cleanliness and identical silhouettes are the signal.
- **Fixer (underground):** asymmetric hood or mask, relay pack with a whip antenna, forearm terminal (small cyan
  screen panel, thickened to read). Dark teal/black; magenta only as a tiny strip, underground and in the City.
- **Bio-grown farmer:** tank pack with two canisters and tubes, acid-green sensor dots, heavy gloves.

Faction read at a glance, over the existing families in `../world/art-direction.md` > Faction visual families:
clean corporate = pale composite + cyan seams/badge + identical shapes; salvage = rust/amber + mismatched layers
+ packs; underground = black/teal + masks + antennae; bio-grown = dusty green + acid-green dots + tubes/tanks.
The faction palette shows in signage, paint and one or two worn items, not in recolouring the whole figure.

## Cybernetics
Ordinary people wear ordinary modifications: a repaired hand, a lens, a jaw plate, a spine port, a breathing rig, a
socket. High-end augmentation is the exception, not the default. Gear attachment points already exist (above), so a
visible mod is a worn model like any other piece of gear; there is no implant system (ADR 0042), so what is built today has no augmented models: this is a direction for the character pass.
