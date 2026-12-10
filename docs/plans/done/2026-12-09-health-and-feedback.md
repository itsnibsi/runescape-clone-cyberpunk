# Health regeneration, health display and feedback polish (2026-12-09)

Status: **done, tried in play 2026-12-11.** Earlier: built, waiting for you to play it. Follows `2026-12-09-combat-fight.md`. Mockups: `D:\Dev\Projects\rustbloom-mockups\`.

## Chosen by the user
- Health shown always as an **orb under the minimap**, beside the run orb (number inside, tooltip "Health 62 / 100").
- Info notices: **small, see-through plate, 14 px, no frame**; every notice **also goes to the chat** (Messages).
- XP: a **top-centre pill per skill with a running total** that grows while you work and fades about 3 s after the last gain.
- Overhead text: **no plates**; names smaller than speech but not big (about 17 px, so other players do not block the
  view); speech about 25 px in a **colour different from every name colour**; speech may carry text markup (open).

## Regeneration
- Out of combat (no hit dealt or taken for 6 beats): heal 1% of max health per beat, at least 1. In a **safe zone**:
  10% per beat (full in about 6 s). Zones are rectangles of tiles in map data (`zones = [{ rect, kind = "safe" }]`), not named in the UI;
  the junction town gets one. Zones are authored in the Godot area scene and exported with the map like other
  markers. Inside a safe zone nothing may start a fight (attack on a creature or player is refused with a notice).
- Server side only (stage 4, after swings); sends the existing `Health` message when it changes. No protocol change
  for zones in v1 (the client does not need to see them). Seeded RNG not involved.
- Tests first: rate out of combat, rate in a zone, no regen while fighting, no attack inside a zone, saved health.

## Eating feedback
- Eating always says something in chat: "You eat the canal fish." and, when it healed, "It heals 30." Never refused.

## Copper wire (and any stackable)
- Stacks cap at `MAX_STACK` = 2 147 483 647 and every add is checked (no overflow). At 20 g each, one full stack is
  ~43 000 tonnes, so weight already makes holding more than a few hundred absurd for running. Real limit on automation
  is the gather rate (one per beat at best). **No change now**; when an item gets real monetary value, the guard is
  economy sinks, the item audit log and trade limits (Exchange milestone). Noted in `docs/design/items.md`.

## Client
- `health_orb.gd` beside the run orb; `notice.gd` restyled and mirrored to chat; `xp_drops.gd` becomes the pill;
  `entity_view.gd` name and speech sizes and colours. Smokes and a screenshot of each.

## Open: text markup (all in-game text)
One parser in `shared`, used by chat, dialogue, notices, examine and overhead speech; the server strips or rejects
what players may not send (players get colour-free text; only content and scripts may colour).
- **A (chosen):** RS-style `<col=ff0000>red</col>`, plus `<b>`, `<i>`; unknown tags are shown as plain text.
- **B:** BBCode `[color=#ff0000]red[/color]`, Godot-native for windows; overhead needs a conversion layer anyway.
- **C:** named styles only `<warn>`, `<good>`, `<npc>`; no raw hex, so the palette stays ours; easiest to restyle.
Overhead labels (Label3D) cannot mix colours in one line, so there only one colour per line or a leading tag counts;
mixed colours need a SubViewport label, left for later.
