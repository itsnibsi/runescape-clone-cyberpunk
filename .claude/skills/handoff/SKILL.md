---
name: handoff
description: End-of-session handoff for this project. Updates docs/STATUS.md and the touched plans' frontmatter and Log, then commits the docs. Use when the user says to wrap up, hand off, or end the session, or after finishing a plan step.
---
# Handoff

Keep it small: this should cost a few edits, not a re-read of the project.

1. From this session's work (not by re-reading files you haven't touched), update `docs/STATUS.md`:
   - **Now** and **Waiting for you**: what changed, what's next, what needs the user's play sign-off or approval.
   - **Open branches** and **Known debt** if they changed.
   - **Last session**: overwrite with 2 to 5 lines: what was done, what was left half-way and where to pick it up.
   Keep the file under 60 lines; anything longer belongs in a plan's Log or `backlog.md`.
2. For each plan you worked on: set `status` and `updated` in its frontmatter, rewrite its one-line `Status:`, and
   add one dated line to its `## Log`. If finished and signed off: `status: done`, `git mv` to `docs/plans/done/`.
3. Anything parked: one line in the right `docs/backlog.md` section, dated, with who asked.
4. If the user told you something durable about how they want to work, save it to memory.
5. Commit only these docs (`docs: handoff ...`), or include them in the last code commit if it is not yet made.
6. Tell the user in three lines or fewer: done, waiting on them, next.
