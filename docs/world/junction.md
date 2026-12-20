# Brakeman's Cross (first area)

The town is **Brakeman's Cross**, in **Cinder Valley** (the Rust Belt), and its salvage yard is **Pell's Yard** (decided
2026-12-11, from the concept books, since removed). "The junction" stays as a working label in code and docs. The medic is
**Dr. Lask**, who will also fit implants. Other names of people below are drafts.

## Premise
The town lives on loading salvage onto a freight train, and the train has not come. People were paid in scrip **against
that cargo**, so no train may mean worthless scrip. Mara keeps the count. Nobody wants to be the first to say the line
is dead, so the salvagers keep hauling and the cargo keeps piling up.

## Tone
Grim but human, dry humour. The worry shows in small talk, never in speeches. Nobody explains the premise to the player.

## Purpose and level
The starting area, levels 1 to about 20. Salvaging, Fabrication, Fishing, Cooking and first fights.

## Layout
The full drawing, to scale and with the views and places numbered, is `blueprints/brakemans-cross.png`.
```
                          signal box ▲
  tunnel ▐═ cargo ════════ crossing ╪═════════════ the Line ════════ →
            cargo stacks            │  loading dock + newest cargo
                houses      street  │  ticket office (bank)   billboard
                               Bel's┘                      market lane →
              ┌──────────┐     ┌──────────┐
              │  Pell's  │     │  square  │ clinic
              │   Yard   :gate │  scales  │
              └──────────┘     └────┐     │
                          houses     ╲ lane
  ≈≈≈ canal ≈≈≈╲                  cookfire + loading step ╱≈≈≈ canal ≈≈≈
                ╲≈≈≈≈≈≈≈≈≈≈≈≈ footbridge ≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈╱
```

## Landmarks
| Place | What it is | Used for |
|---|---|---|
| Platform | A loading dock level with a wagon floor, stacked, tarped, unsold cargo beside an empty track; the departures board stands by the crossing west of it, so trams stop at the crossing ramp | The first thing you understand |
| Signal box | Tall, lit, visible from anywhere in town | Finding your way; the quest later |
| Square | Scales and Mara's count | Where people meet; spawn after the arrival ride |
| Shop | Open-fronted stall with an awning, Bel behind it | Bel's general store |
| Bank | The old ticket office: a barred window repainted DEPOSITS, lockboxes beside it, a staff door behind | Banking |
| Clinic | Open-fronted shed with a lamp | Respawn (step 13) |
| Salvage yard | The old test yard's role: heaps and wrecks | Salvaging; a workbench for Fabrication |
| Canal | Dirty water bending south round the town, a footbridge, a loading step at the end of the lane | Fishing; the cookfire is by the step |
| Forest edge | Trees swallowing the line, a rough patch past them | Room for 3 to 4 fightable NPC types |

## People (drafts)
| Who | Role | Moves | Says, when spoken to |
|---|---|---|---|
| Mara | Dockhand, keeps the count | Stands at the scales | Totals |
| Ostrik | Stationmaster, still updates the timetable | Paces the platform | The train being merely late |
| Bel | Shopkeeper, deciding whether to keep taking scrip; buys most things | Stays at the stall | Prices |
| Odile | Bank clerk: a receipt for everything, a guarantee for nothing | Stays at the window | Receipts |
| The watcher | Insists they saw a light up the line | Circles the foot of the signal box | The light |
| Two haulers | Carry loads from yard to platform | A set route | Their backs, their pay |
| Dr. Lask (medic) | Runs the clinic, fits implants | Stays near it | What they are out of |
| Yard Guard (two) | Keeps the dogs off the town; cannot be attacked | Posts on the line, north-east | The dogs, the missing relief |
| Canal fisher | Fishes, sells nothing | Wanders the bank | The water |

## Look
After sundown, sodium lamps as the main light (`docs/design/maps.md`), but not the only story. The junction is the Rust
Belt's salvage frontier: amber human light over rust, concrete and tarps; one working cyan thing people depend on (the
signal box relay, a terminal, the platform scanner); dead screens, cables and patched power everywhere; moss and oil in
the cracks. Neon only as a rare City-made sign. Three layers, palette and rules: `art-direction.md`.

Composition (storyboard review, 2026-12-20): the track corridor runs diagonally through the background as the
scale cue, with cabinets, barriers and cargo stacks as a midground rhythm along it; the town is mostly dark,
with the lit signal box and one working signal (red/green) plus a single cyan relay/screen as its lights.
Cold asphalt and puddles on the ground, dark windows mixed with lit ones (`art-direction.md` > Lighting).
