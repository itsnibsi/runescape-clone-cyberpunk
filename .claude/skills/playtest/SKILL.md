---
name: playtest
description: Bundle everything waiting on the user into one playtest pack and decision sheet (docs/playtest.md) with a single launch command. Use when work is ready to judge, when the playtest queue reaches 3, or when the user asks what to try.
---
# Playtest pack

Goal: the user plays once and answers once. Rules: `docs/tech/workflow.md`.

1. Run `studio plans`. Collect plans with `status: playtest` and the "Waiting for you" lines of `docs/STATUS.md`.
2. Check each is built and committed (`git status` clean, a build exists). Anything not built is not in the pack.
3. Overwrite `docs/playtest.md`:
   - **Launch**: the one command that starts the game (`docs/tech/godot-tools.md` > Playing) and the `::tele` or
     dev commands to reach each place, in the order to visit them.
   - **Try**: a checklist, most valuable first, at most 10. Each line: where, what to do, what to judge
     (look, scale, feel, numbers). One line each, no background.
   - **Decisions**: lore, names, tone questions, one each, 2 to 3 concrete options, a recommendation.
4. Point `STATUS.md` > Waiting for you at `docs/playtest.md`; keep one headline line per plan.
5. Launch the game for the user (CLAUDE.md "How to work") and tell them in three lines: what to try first, how many
   items, and which decisions are open.
6. After their answers: record passes in the plans (`/handoff` closes them), record decisions in `decision-log.md`
   and the affected doc, and file rejected items as fixes.
