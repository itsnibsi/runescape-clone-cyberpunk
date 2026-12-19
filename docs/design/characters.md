# Characters

- **Art:** Quaternius "Ultimate Modular Men / Women" (CC0). Both builds share one 62-bone skeleton and the same 24 clips,
  so this is the game's humanoid skeleton: animations and later gear fit both. Art from elsewhere needs retargeting.
- **Cast:** players are `models/characters/traveller.tscn` (jacket rust orange for you, moss green for others); Mara is
  `models/characters/worker.tscn`. NPCs name their model in content. A painted variant is a scene instancing a build with
  `metadata/build` (for stride) and `metadata/paint` (material name to colour); choosing your own is in the backlog.
- **Code:** `client/scripts/character.gd` loads, repaints by material name and cross-fades clips. `client-ext` reports
  standing, walking or running from the step being drawn (`EntityTable::motion_at`), with 100 ms of grace so a late step
  does not read as a stop.
- **Feet:** each model's `STRIDE` entry is the ground speed its clips were made for, measured from the planted foot. A
  new model needs its own entry, or its clips play unscaled and the feet skate.
- **Gear:** `character.gd`'s `wear` takes the worn models; each says in its metadata where it goes
  (`client/tools/make_item_models.gd` builds them):
  - `bone`: hung on that bone, placed in the bone's own space (from the wrist: +y down the hand, +z away from the body).
  - `fitted`: instead placed around the body as the mesh was skinned, for things shaped to it (the hard hat). The bind
    pose has the arms straight out, so this is no use for hands.
  - `body_part`: shows a part the build already has. Players' backpack is hidden until a pack is worn.
  - `hair`: `trim` leaves out the hair wholly above `brim` metres; `hide` leaves out all of it.
- Not yet: action clips (the pack has Interact, Wave, combat), clothing on the body and legs (backlog).

## Visual families (direction, not built)
Six broad reads from `../world/art-direction.md` > People, told by silhouette first: scavenger (bulky pack, layers,
tools), technician (goggles, belt, apron), mercenary (reinforced shoulders, visor), civilian (ordinary clothes, one
low-grade mod), corporate remnant (identical, clean, advanced gear), outcast (asymmetric, exposed machinery). They
are NPC roles more than classes; an NPC takes the family its job suggests (dockhand, medic, clerk, guard).

## Cybernetics
Ordinary people wear ordinary modifications: a repaired hand, a lens, a jaw plate, a spine port, a breathing rig, a
socket. High-end augmentation is the exception, not the default. Gear attachment points already exist (above), so a
visible mod is a worn model like any other piece of gear; the implant *system* is in `items.md` and `skills.md` >
Cybernetics. What is built today has no augmented models: this is a direction for the character pass.
