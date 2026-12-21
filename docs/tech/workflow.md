# How we work together (the loop, not the code)

The bottleneck is the user's play time and calls, not building. These rules keep work flowing to them in a form
they can judge fast. Skills: `/plan`, `/playtest`, `/handoff`.

## 1. Work-in-progress limit
- Count plans with `status: playtest` (`studio plans`; the session-start hook prints the count).
- **3 or more waiting: no new feature.** Say so, then do one of: bundle the waiting items into a playtest pack
  (`/playtest`), fix what the user already flagged, pay down Known debt, or work on something that needs no sign-off.
  The user can lift the limit by saying so.
- Bug fixes, docs and a step of an already-approved in-progress plan are exempt.

## 2. Commit per step, not per session
- Each plan step is one commit as soon as it compiles and its named tests pass. Never end a session with
  uncommitted work (`/handoff` checks `git status`); if a step is half-done, commit it on the branch with `wip:` and say so.
- Regenerated output (models, maps, `ids.lock`) goes in its own commit, apart from the code that caused it, so a bad
  regeneration reverts alone.
- "Done" means the user's play sign-off, not my last edit.

## 3. One playtest pack per session
- `/playtest` writes `docs/playtest.md` (overwritten each time): one launch command, then a checklist ordered by
  value, each line "do this, judge that". `STATUS.md` > Waiting for you points to it and keeps only the one-line
  headline per plan.
- When the user passes an item, `/handoff` closes the plan (`done/`) and deletes the line. An item unmentioned for two
  sessions gets one question ("keep, change or drop?"), then goes to `backlog.md` if dropped.

## 4. Decisions in one sheet
- Lore, names, tone and feel are the user's call (CLAUDE.md). Collect them in `docs/playtest.md` > Decisions: one
  question each, 2 to 3 concrete options, my recommendation. Work goes on with the placeholder meanwhile.
- A decided item moves to `decision-log.md`; the answer goes in the doc it affects the same session.

## 5. Parallel sessions
- Independent plans (no shared files, neither needs the other's result) may run in their own worktree session while
  the user plays. Propose each as a session card; the user starts it. Inside one change, work stays in one session.
- Subagents are fine for wide read-only searches and for the blueprint/review prompts in
  `docs/world/blueprints/how-to.md`; never for two writers on the same files.
- Branches: one per theme. Merge or close a branch before starting the next theme on top of it.

## 6. Art loop (cheap before costly)
Paper first (`world/blueprints/how-to.md`: plan, buildings, traffic, blockout), then a cropped `studio godot shot`
beside the reference board, then my own `--check` harness where one exists, and only then ask the user to launch.
Never ask for a playtest of something I haven't looked at in a shot.

## 7. Checks
Unchanged: `studio check --changed` at commit, full `studio check` for risky work and before a push; don't make the
user wait on checks while iterating (`quality.md`).
