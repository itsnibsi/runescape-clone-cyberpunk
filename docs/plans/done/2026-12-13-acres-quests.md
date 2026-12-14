# Reasons to go east: quest proposals

Status: **approved 2026-12-13 and built (quests 2 and 3), judged fine by the user 2026-12-14; more quests come in a separate plan; names are drafts (Foreman Odum, the Hostess, Gus, the Line Co. Estates tag).** Correction: quest 1 below is the existing level crossing quest (`crossing.luau`), so nothing was built for it; scripts cannot award XP yet and Infiltration does not exist, so rewards are Scrip and a lore item only. Closes "A reason to go" in `m2-roadmap.md`. No code in
this plan. The quests are Luau scripts and content like "Mara's count"; none needs a protocol change.
Sources: `regions/cul-de-sacs.md` (hooks 1 to 3), `regions/rust-belt.md`, `factions.md`.

## Recommended set (3 quests and one standing job)

### 1. Violation notice (Acres, Infiltration ~10, about 15 minutes)
Marjorie fines you for walking on a lawn. **Pay it** (Scrip, a form from Dell, a stamp from Walt) or **appeal it**
(a hearing you must find evidence for). Paying opens the estate; appealing sends you into the old clubhouse archive.
- Teaches the town's voice: every office sends you to the next one.
- Choice is remembered in a var; later Acres dialogue reflects it. Locked options show for the unpaid.
- Reward: Infiltration XP, access to the Infiltration trainer in the estate, a small stipend of Association "credit".

### 2. The cokeworks job board (Cokeworks, Salvaging 15, Fabrication ~12)
Not a story quest: a **repeatable board** at the cokeworks. The foreman wants coke slag and pipe runs, paid in Scrip
and a slow Union reputation word. A place to level that the junction does not offer. Fits "skills feed each other":
slag feeds Fabrication, pipe runs consume it.
- Uses the existing contract/shop systems if there are any; otherwise a quest-per-job script, three jobs to start.

### 3. The model home (Acres, a short mystery, level ~20, story-bearing)
Someone mows, dusts and sets the table every morning at the empty model home. Follow the schedule, find the
maintenance drone, learn the Line Company built the estate. Ties to "the light up the line" (a drone that nobody
sends any more) and sets up the Line Company as the spine. Grim-funny, with one unsettling beat.
- Reward: first Line Company lore, a drone part, a hint of the next region east (Gatehouse).

### Standing: better prices out east (no quest)
Dell buys what the junction underpays for and sells a Fabrication part the junction lacks. Content only.

## Not now
- **The Mountain moves** (hook 3): wait for the Mountain to be real geometry.
- **The convoy** (Ranged and Defence on the dead highway): next milestone.
- **Mara's count follow-up**: could end in Acres, but it needs a second look at the tally first.

## Decisions for you
1. Which of the three, and in what order. **Recommendation: 1, then 2, then 3.** 1 is cheapest and sets the voice, 2
   gives the grind, 3 carries the story and benefits from you having seen the other two.
2. Violation notice: is paying or appealing the better default? **Recommendation:** appealing is longer and richer;
   paying is quick. Both complete the quest.
3. Names for the cokeworks foreman and the model-home drone.

## Order after approval
Quest scripts and content first, tests for requirements, rewards and the paying/appealing branch, then
`cargo run -p content-check -- --write` and `pwsh tools/check.ps1`.
