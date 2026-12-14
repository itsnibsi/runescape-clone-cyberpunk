# Celebrating level-ups and finished quests

Status: **finished 2026-12-14 (UI v1 closed by user; moved to `done/`).** Billboard quest card and RS3-style level-up badge with sparks built 2026-12-14; Skills tile pulse and gallery states roll into UI Atlas v2. Client only, plus a little quest data. No protocol or save change.
Everything here may be changed later.

## Today
- A level-up is a 3.5 s banner ("Fishing level 15" and what it opens) and an amber line in Messages. It shares the one
  banner with "New quest", and queues behind it.
- A finished quest is **nothing**: the journal row turns green. `_announce_quests` only notices not started -> begun.
- What RuneScape does, for reference: a level-up gets fireworks, a chime and a box naming the new level and what it
  opens; a finished quest gets its own full interface: name, a line of ending, the rewards (XP, items, points), and it
  waits for a click.

## 1. Quest complete (the main gap)
- The client notices a quest moving **active -> done** (same place as "New quest"), and opens a **Quest complete card**:
  centred, not full-screen, the game keeps running behind it. It holds: a "Done" stamp line, the quest name, the
  ending (the quest's last log line, which we already write per ending), a **Rewards** list, and a Continue button
  (Enter, Space, Esc or a click also close it). It never takes input from the world beyond its own rectangle.
- **Rewards are listed from data, not guessed.** `quests.toml` gets an optional `[[quest.<key>.done]]` per ending
  (`at = [4]`, `rewards = ["120 Scrip", ...]`). The scripts still grant the real things; this is the text shown.
  `content-check` checks every `at` is a state the quest can end in. A quest without one shows no reward list.
- Also: an amber Messages line ("Quest complete: ..."), the tracker card for it unpins and the journal page keeps the
  ending. Quests already done at login do not trigger anything (the first sync is ignored, as for "New quest").
- If two things finish at once, cards queue; each is closed by the player, none times out.

## 2. Level-up (look decided 2026-12-14)
- Top middle, over the game, never blocking: a **LEVEL UP** title with some flair, **sparks** going up and out from behind
  it, and the **skill ring from the XP ring work underneath it**, showing the new level. Under that, what the level
  opens as a short list (today a run-on sentence). About 5 s; a click or key dismisses it.
- Sparks, not confetti: grinder and welding sparks (short, hot, falling with some weight) suit a salvage world and
  keep the colour to amber. Reduced motion (Accessibility): no sparks, the title fades in.
- Several levels from one gain show as one card ("14 -> 17"). **Milestones** (10, 25, 50, 75, 99) get a bigger burst
  and a longer hold; 99 waits for a click. The Skills tile and the ring pulse once.
- Quests and levels stop sharing one queue: each queues among itself, and the quest card wins the middle of the screen.

## 3. Look of the quest card (decided: billboard)
Dismissal decided: **waits for a click** (Continue, Enter, Space, Esc). Look: not the plain steel Notice; something
in the world's own idiom that shows the details. Options, with the recommendation first:
(a) **Billboard** (recommended): a wide landscape lit sign in a worn bezel, quest name as the headline, the ending as
small tagline copy, rewards as a price-tag strip, switching on with a short flicker. One frame to start; later each
region can dress it in its own house style (hoa notice, rail board, scrap sign) as that region's tone is decided.
(b) **Departures board**: split-flap rows (QUEST, STATUS: COMPLETE, REWARDS) flipping into place. Reuses `board.gd`,
fits the Line, very tactile; less room for the ending text.
(c) **Receipt**: monospace lines printing out one by one, torn edge, a stamp. Cheap and grounded; reads small.
(d) **Case file**: a folder and a stamp (the earlier "filed form"). Best for satire, hardest on serious quests.
Sound: no audio system yet, so a chime goes to `docs/backlog.md`; the cards are built to take one.

## Order and checks
1. Quest complete card + data + content-check, with UI smoke and a gallery state. 2. Level-up card. 3. Pulses.
Each: a screenshot at 1920 x 1080 looked at; the unit test for "active -> done is noticed exactly once".

## Not in this plan
Quest points or a quest-point total, a "quests done" count, titles or cosmetic rewards, sound.
