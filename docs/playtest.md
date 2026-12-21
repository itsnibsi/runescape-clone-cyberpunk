# Playtest sheet

One place for everything that waits on the user's eyes and hands. **Why it exists:** `STATUS.md` had grown a list of
about fifteen "waiting for you" items, each in a different plan, so no one could clear it in one sitting and work queued
behind it (`docs/strategy.md`). This sheet is the single list, in the order to play it, about 30 minutes in all.

## Rules for this sheet
- **Claude adds an item only when** the game starts, `studio check --godot` passes and the change is committed. An item
  names the command to see it, what to look at, and the **default** if you say nothing.
- **Defaults win after 7 days.** An item with no answer a week after it was added is marked `accepted-by-default` in its
  plan and the next work builds on it. Say "revert X" any time and it is reverted; nothing is final.
- **Judge only look, feel and fun.** Whether it works is Claude's job, proven by the checks before the item is added.
- **Answer in one line each**: `keep`, `change: <what>`, or `cut`.
- When you've played, Claude moves the answers into the plans, updates `STATUS.md` and clears the sheet.

## The 30-minute route
Start the game (`studio build`, then F5 on `client/`, or `docs/tech/godot-tools.md` > Playing).

| # | See it | Look at | Default if no answer | Plan |
|---|---|---|---|---|
| 1 | Make a new character. The ride in from the tunnel; `Space` skips | Pace of the shots; do the two camera moves feel good? | keep | `plans/2026-12-17-intro-shots.md` |
| 2 | Walk east to the market, then `::tele market` | Does the town feel like a place? Scale of buildings against people | keep, scale fixes continue | `plans/2026-12-16-first-street.md` |
| 3 | Fight a dog with one ability right-clicked to automatic | Does auto feel relaxing? Can you read what fired? | keep | `plans/2026-12-16-auto-abilities.md` |
| 4 | Open a skill, pin a goal, open the journal, press `M` | Can you decide what to do tonight within a minute? | keep | `design/progression-ladders.md` |
| 5 | `::tele solar`, then `lastlight`, `parliament`, `grainhold`, `greenhouse`, `sheep`, `siding`, `portal` | Look, distances, placeholder names and lines | keep, names stay placeholders | `plans/2026-12-16-grainlands.md` |
| 6 | Die on purpose (`::hurt 999`), read the bill and countdown, buy your things back from the Finder | Is death annoying enough and not cruel? | keep numbers | `plans/2026-12-16-death.md` |
| 7 | `Esc` > Settings > Graphics and Developer; `::view wireframe` | Should film colour or light in the air be part of High? | yes, in High | `plans/2026-12-16-settings-rework.md`, `plans/2026-12-16-render-modes.md` |
| 8 | `::jump` five times in a row; take the Line from a departures board | Any freeze or hitch before the animation? | keep, performance plan continues | `plans/2026-12-15-client-performance.md`, `plans/2026-12-15-departure-notice.md` |
| 9 | Look across the valley from the market | Haze: as it is, or pushed back (`HAZE_FROM` 28 to 50, `HAZE_TO` 170 to 215 in `world_view.gd`)? | pushed back | `docs/world/review-2026-12-16.md` |
| 10 | `::reset`, `::save`/`::load`, `::god`, `::speed 10`, `::help` | Are the dev commands what you need? | keep | `plans/2026-12-16-dev-commands.md` |
| 11 | `::tele` near (-270, 25), then east and west along the Line; canal at (100, 10) | Walk to the far west and east ends: new salvage sources at levels 30 to 99 (west -270..-574, east 330..530) and fishing spots at levels 20 to 99 (canal 100..330, lakes and rivers beyond). `::setlevel` to try each. Do they sit sensibly, and are the stand-in models readable? | keep | `design/progression-ladders.md` |
| 12 | `::tele market` and `::arrive`, then walk Brakeman's Cross | Re-judge the market pilot and the crossing after the step-0 fixes (board, car, solar field, stalls at the edges) | keep | `plans/2026-12-20-places-in-order.md` |
| 13 | `::tele -100 40`, walk through the cut; `::arrive` and watch the tram climb | Look, ramps and cut of the underpass | keep | `plans/2026-12-20-underpass.md` |
| 14 | `::tele city`, zoom in and look up; launch twice, even two at once | The Axis: scale, look, sound, speed; the launch freeze should be gone (Phase A) | keep, names and lines stay placeholders | `plans/2026-12-20-city-properly.md`, `world/megacity.md` |
| 15 | `::tele undercroft`, walk east to the Stall Court; or `& $env:GODOT --path client res://workbench.tscn -- --set=sector1.json`, then Walk | The Lantern Stair: look and scale, sector 1's courts and stalls against its brief | keep | `world/city/sectors/s1-tenements.md` |
| 16 | Read `world/art-direction.md`, `art-direction-references.md`, the boards; look at `world/market-pilot-before-after.png` and `blueprints/market-square.svg` | The look, the references, the pilot corner and its layout | keep; Phase B builds on it | `plans/2026-12-20-art-direction.md`, `plans/2026-12-21-phase-b-street-corner.md` |

## Questions only you can answer (each has a default so work continues)
| Question | Default |
|---|---|
| Game title | stays "Rustbloom" in code; display name is one constant (`shared/src/branding.rs`) |
| Names for regions, factions, townsfolk | placeholders, logged in `decision-log.md`, renamed in one pass when you choose |
| What unlocks at 25, 40, 55, 70 in each skill | the ladders in `design/progression-ladders.md` stand until you change them |
| Is the target a finished 15 to 30 hour game or an open-ended one? | **finished game first**; open-ended is what you add after it ships (`docs/strategy.md`) |

## Done and answered
(Claude moves cleared items here with the date, then prunes this table monthly.)
