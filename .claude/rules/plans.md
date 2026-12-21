---
paths:
  - "docs/plans/**"
---
# Plans

Use `/plan` to write one. A plan is about 40 lines, no code, and waits for the user's approval before any code.
Frontmatter, kept current (`studio plans` reads it):

    ---
    status: proposed | approved | in-progress | playtest | done
    milestone: m3
    depends: [2026-12-14-other-plan.md]
    updated: YYYY-MM-DD
    ---

Then: title, a one or two line `Status:` in words, Goal, Steps (each small enough for one commit, tests named),
Risks, Out of scope (to `backlog.md`), Checking. Progress notes go in a `## Log` at the bottom, newest last, one line
each. When done: status `done`, then `git rm` it (git history is the archive), tick the milestone box (after the user's play sign-off), update
`docs/STATUS.md`.
