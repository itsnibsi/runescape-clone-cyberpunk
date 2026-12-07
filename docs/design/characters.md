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
- Not yet: action clips (the pack has Interact, Wave, combat), equipment on the body.
