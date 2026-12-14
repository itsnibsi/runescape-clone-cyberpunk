# Combat feedback, XP ring, quest pins, abilities grid

Status: **approved 2026-12-14. All four parts built (to be judged in play). Part 3 leaves the quest page's header block and requirements ticks in `docs/backlog.md`: the quest data has no giver region, difficulty, length or requirements yet.** Decisions below are the user's answers. No server or
protocol change except where marked. Four parts, each shippable alone, built in this order. Each: UI smoke test, gallery
state, a screenshot looked at. Everything here may be changed later (nothing is final).

## 1. Combat feedback
- **Hit splats:** a dark-backed badge with a white outlined number, drawn at waist height of whoever was hit, floating
  upwards. Shape by kind (hit, miss, guarded, sure, over time) as well as colour. Bigger than today's numbers.
  Simultaneous hits fan out so they do not overprint. Lifetime about 1.2 s.
- **Enemy info strip** (replaces the big target box): one row, about 200 x 34: name, level badge with attack-style icon,
  a bar with the number inside. Effect icons in a second row only while the target has any. Changed on playing: not movable, it stands over the target's head (no drag, no padlock). **Hides at once** when the target dies or despawns, or the server ends
  your combat with it (one idle beat); no lingering, no fade.
- **Overhead bar:** bar only, no name (name and level live on the strip), so the two never overlap. Keeps its 8 s
  after a creature is hurt. The large bar variant goes.

## 2. XP ring (replaces globes and drops as separate things)
- The skill globe becomes a **ring that fills toward the next level**, skill icon and **level inside**; hover shows
  XP, XP to next level, next unlock.
- The **+XP floaters rise below the ring.** Hide delays differ: each floater about 2.5 s, the ring about 10 s after your
  last XP and never while hovered, so the ring does not keep popping in and out.

## 3. Quest pins and tracker
- **Pin** (not "focus"): a toggle on every quest, in the journal overview page and on the tracker card. Set
  automatically on accepting a quest; opt-in afterwards. **No cap.**
- **Tracker window** (movable, lockable) replaces the objective text over the minimap. Cards with a coloured left
  stripe and number badge. **One card is open** (title, next step, progress bar, hint line); the rest are one line
  (title, next step). Expanding a card, or pinning from the overview, opens it and collapses the other. Scrolls past a
  maximum height.
- **Journal/list rework** (approved): status filters (Not started, Active, Done), sort, search, a "next step" line under
  each active quest; page with a header block (giver, region, difficulty, length), requirements with ticks (red when
  unmet), the log, a highlighted "Next:" box. The map pointer is in `docs/backlog.md`.
- Pinned quests are saved per character as opaque client text (ADR 0011), so no server change.

## 4. Abilities grid book (approved)
Tabs by style, a grid of icons, locked ones dimmed with the level and what unlocks them on hover, a detail strip (cost,
cooldown, effect). Dragging to the bar stays.

## Not in this plan
The raised track bed, tunnels and fade-out travel (a world and protocol plan, with a diff review); the staged
new-player UI; scaling.

## Risks
Only 1920 x 1080 is supported until 1.0: do not check smaller sizes. The ring touches the minimap area and the skills window.
