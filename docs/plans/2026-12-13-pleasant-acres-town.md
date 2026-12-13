# Pleasant Acres as a second town

Status: **approved as recommended and built 2026-12-13; to be judged in play (`::tele acres`, `::die`).** Closes "A second town" in `m2-roadmap.md`. Names and tone are
yours (section 3); the rest is technical. Not a protocol change.

## What is already there
Acres has Dell and the estate commissary (`shop.acres_commissary`), so **the shop needs nothing new**. It has
Marjorie, Gus, a platform warden, residents and the tram stop. It has **no bank and no clinic**.

## 1. A clinic that is a respawn point (the only code change)
Today the clinic is "wherever `npc.clinic_medic` stands" (`server/src/main.rs`), and `WorldConfig::clinic` is one tile.
- **Content:** an NPC may say `clinic = true` in `npcs.toml`. The loader checks the flag only on NPCs that are placed
  on the map. `npc.clinic_medic` gets it, and so does the new Acres NPC.
- **Server:** `WorldConfig::clinic: Option<TileCoord>` becomes `clinics: Vec<TileCoord>`, sorted so ties are stable.
  A player who is knocked out wakes at the clinic **nearest to where they fell**, by tile distance on the same level;
  with none on that level, the nearest overall, then `spawn`. No menu, no saved choice (that waits for three or more).
- **Tests first** (`combat_tests`): falling near each of two clinics wakes you at that one; equal distance picks the
  same one every time; a fall on another level still finds a clinic; no clinics still means `spawn`. The existing
  "wakes at the clinic with full health" test keeps passing with one clinic.
- **Docs:** `design/combat.md` (death and respawn), `tech/tick-order.md` if a stage text mentions it.

## 2. Acres' bank
A bank is an NPC with the `Bank` option; no new code. One clerk at a window in the commissary or a spare office, with
its own `says` lines. It shares the player's bank with the junction's (one bank, two counters): confirmed in a test that
deposits at one are found at the other.

## 3. The people (your call; recommendation first)
- **Clinic:** *the estate nurse*, run by the Association, who needs a form before treating you and treats you
  anyway. Name: **Nurse Pruitt** (recommended) or **Dr. Ames**. Talk only: no implant fitting, that stays with Lask.
- **Bank:** the residents' *credit union*, a hatch in the Association hall. Clerk: **Walt** (recommended) or **Ines**.
  Satire target: fees with a committee's name on them. Odile's receipts joke is not repeated.
- **Places:** clinic beside the commissary near (471, 21); bank in the hall near Marjorie (476, 18). Positions are
  adjusted against the map when built.

## Order and checks
1. Tests for section 1, then the loader flag and the server change, then the two NPCs on `7_0.toml`.
2. `cargo run -p content-check -- --write` (new keys and ids), `pwsh tools/check.ps1`.
3. Dying near Acres wakes you at Acres; dying at the junction still wakes you there (try `::die` after `::tele acres`).
4. Tick the roadmap box only once you are satisfied in play.

## Not here
Quests for Acres (waits on the quest overhaul), a respawn chooser, a second shop, implants at the Acres clinic.
