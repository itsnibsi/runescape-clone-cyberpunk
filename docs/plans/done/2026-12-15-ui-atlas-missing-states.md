---
status: playtest
milestone: m3
depends: [2026-12-14-ui-atlas-v2-widgets.md, 2026-12-15-ui-atlas-gallery-tab.md]
updated: 2026-12-15
---
# Jig 3a, session 2: the gallery shows every panel

Status: approved by me under the standing instruction (`decision-log.md`); steps 1-6 built and checked (gallery, jig, plugin, changed checks green; contact sheet looked at). Click through the new states in your editor.
(m3-jig item 7). Client and Jig only: no protocol, save or server change.

## Goal
Every panel the player can open has gallery states, so the later v2 work (variations, widgets, item tooltip
comparison, interface scale) can be checked in one place. Today the gallery covers 9 families; these are missing:
journal, quest book, quest tracker, quest-complete card, level-up card, level banner, ability book, combat HUD,
character, departures and help.

## Steps
1. **A `screen` place** in `gallery.gd`: a full 1920 x 1080 overlay for things that cover the screen (the quest card,
   level card, banner, combat HUD). The side window frame also learns the journal, character and abilities tabs.
2. **Quest states from shipped content** (`library.quests()` through a real `quest_guide.gd`, vars set by the state):
   Journal: nothing started / one in hand / all done / search with no hits; Quest book: a quest page;
   Tracker: nothing pinned / three pinned; Quest card: finished with rewards. Each also at the smallest window
   where it lives in a window.
3. **Progress and combat:** Level card (a level with unlocks), Banner (long title and line), Ability book (each
   tab), Combat HUD (a target with effects; yourself at low health, warning on).
4. **The rest:** Character (all styles, long figures), Departures (all known; some not visited), Help (commands and
   places, long lists).
5. **Jig UI tab:** `gallery_model.gd` maps the new families to their scripts ("Open script" works for each);
   `model_test.gd` covers the new mapping.
6. **Docs:** `design/interface.md` (Gallery), this plan's log, the v2 plan's scope line.

## Risks
- Panels built outside `world_view.gd` may lean on wiring it does (signals, `unlocks`, a shared `AbilityState`):
  each state wires what the game wires, and a panel that cannot be built alone is a finding, not a workaround.
- Shipped quest data changes: states pick quests by position, not by name, so new content does not break them.

## Out of scope
XP floaters and the XP ring are drawn by `world_view.gd` over the 3D view, not by a panel. Showing them needs a camera
stand-in, so they go to `backlog.md` (decision log). Long-text stress comes with each family rather than as a group of its own.

## Checking
`studio godot gallery` (every state builds, all at once too), `studio godot jig` (model tests), `studio check
--changed`; one contact sheet looked at by eye. The milestone box ticks only once the user is satisfied in play.

## Log
- 2026-12-15: written and approved (self).
- 2026-12-15: built. 11 families, 29 states added (38 -> 67 with the sizes). Findings, not fixed: Departures labels overlap when a stop sits near "You are here" (my fixture's positions are artificial; real stops are not yet this close); Combat: the enemy strip sat at the top of the sheet cell instead of over the given head point (the sheet's viewport differs from the stage; check on the stage before treating as a bug).
