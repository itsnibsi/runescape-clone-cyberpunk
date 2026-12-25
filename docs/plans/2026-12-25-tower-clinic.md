---
status: in-progress
---

# Tower Clinic (Footing stage after Water)

## Status
In progress 2026-12-25 (approved in chat). Builds on the Dead Tower pitch (`docs/world/tower/pitch.md`, `docs/world/tower/content.md`) and the existing Footing/Water implementation.

## Goal
Add the **Clinic** project to Footing: the next board stage after Water, so handing in clinic lines makes a visible place and moves two patients in. Test: after Water, can a player read the board, gather rags/med cases/fish, hand in, and see the clinic stand with people in it?

## Scope (content + scripts, no new engine)
- **Data (TOML):** `item.med_case` (bulky, tradeable, stand-in model like `empty_tin`). `object.pharmacy_cabinet` salvage source (Salvaging 5, gives med case, depleted like other tower sources). `object.pharmacy_grille` barrier (cleared when clinic opens) + bed/machine props as needed (reuse existing models). Two patient NPC defs (`npc.footing_patient_a/b`, `says` lines from content.md). Quest/vars: extend `quest.footing` with a `clinic` stage (and log/step/done text) plus vars `footing_clinic_open`, `footing_beds/_count`, `footing_machine/_count`, `footing_broth/_count` (synced ints), following the Water pattern.
- **Scripts (Luau):** extend `content/scripts/server/shared/footing.luau` with the 3 Clinic lines (BEDS 4 rags, MACHINE 4 med cases, BROTH 6 cooked canal fish; Cooking XP on broth per content.md). Extend `content/scripts/server/quests/footing.luau` `move_on()`/read()/Reeve dialogue for the post-Water -> clinic -> done flow (no Water/Clinic choice; Water is always first per decision log). Sutter gets a clinic-done line. No new script verbs.
- **Place to build (map):** in `content/maps/0_2.L-1.toml` (floor 1, east arcade behind the pharmacy grille): place the pharmacy cabinet source(s), the grille barrier (`cleared_by` clinic-open var), and the bed/machine props/patients that `appear_when` the clinic lines are done. In town (`content/maps/0_1.toml`) only if a visible clinic marker/patients belong there; prefer the pharmacy room as the new place (pitch names "pharmacy behind the arcade" + "two patients").
- **Text/names:** use content.md placeholders (Reeve/Sutter/patient lines as written). No new lore beyond it.

## Out of scope
- No Ibby, no Market/Lift/Beacon, no Water-vs-Clinic choice, no announcements-by-trigger, no wind-up changes, no new engine work.
- No new models (stand-ins only); art wishlist if a gap shows up.

## Checks
- `studio check --changed` green; `content-check` clean (new keys/ids locked).
- Add/extend server tests for the clinic board lines and stage advance (follow `footing`/board test patterns) and a content def test if needed.
- Manual: `studio godot world 1` / play Footing — hand in Water, read board shows Clinic, hand in beds/machine/broth, grille opens, cabinet salvageable, patients present, quest/journal advances.

## Risks / notes
- Reconcile content.md's 6-stage story (it assumed a choice) with the shipped 4-stage quest: add the minimum stages/vars so journal and board read true; don't rewrite finished Water text except where needed.
- Med-case source placement must be reachable but not free (behind arcade, near rats) to match the pitch's danger/reward.
- Rags already drop from tower rats; confirm drop rate is enough for 4 without making it a grind.
