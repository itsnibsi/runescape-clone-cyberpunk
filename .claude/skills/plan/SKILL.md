---
name: plan
description: Write a feature or risky-change plan for this project and stop for the user's approval. Use before any feature, or any change to saves, items, economy or the protocol (CLAUDE.md "How to work").
---
# Plan

0. WIP gate: if 3 or more plans have `status: playtest` (`studio plans`), say so and offer `/playtest` or a fix
   first; write the plan only if the user says to go on (`docs/tech/workflow.md`).
1. Read only what the plan needs: `docs/STATUS.md`, the system's `docs/design/` file, `docs/tech/system-map.md`'s
   line for it, and the code it touches (grep for symbols; don't browse). Check `docs/tech/decisions/` for an ADR
   that already settles a question.
2. Write `docs/plans/YYYY-MM-DD-<feature>.md` in the format in `.claude/rules/plans.md` (frontmatter
   `status: proposed`). About 40 lines, no code. Each step is one commit, names its tests (tests first only for risky steps),
   and says which docs it updates. Mark risky steps (saves, items, economy, protocol) and their review.
3. Lore, names, tone and feel: list options with a recommendation; don't decide them.
3b. If steps are independent (no shared files, none needs another's result), say which can run as parallel sessions.
4. Add the plan to `docs/STATUS.md` > Waiting for you.
5. Stop. Give the user the plan's gist in a few lines and ask for approval. No code until they approve.
