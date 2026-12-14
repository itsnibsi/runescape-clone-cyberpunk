---
status: done
milestone: none
depends: []
updated: 2026-12-15
---
# Spring clean: docs, plans and session workflow

Status: Done 2026-12-15 (approved and widened by the user to cover code quality too).

Goal: a session finds what it needs in 1 to 3 reads, the process stays the same, and nothing gets read by accident.
Docs and config only, except steps 6 and 7 (small `studio` additions, tests first). One commit per step.

## What I found
- No single "where are we" file. State lives in long `Status:` paragraphs in 12 plans plus `docs/notes/`, so a
  session opens several plans just to learn what's next.
- `docs/jig.md` (61 KB, pasted from a PDF, broken headings) is named "source of truth" by 9 plans, which invites
  the biggest read in the repo. `m3-jig.md` already holds the settled version.
- `docs/tech/commands.md` (16 KB) is a handful of 1,500-character bullets; the daily commands are buried.
- `interface.md` (24 KB) and `maps.md` (14 KB) are read whole when a section would do.
- `backlog.md` is titled "out of scope for Milestone 1" and mixes eras; m1/m2 roadmaps are done but not in `done/`.
- `.claude/rules/` has no rule for `tools/**`, `client/addons/**`, `.github/**` or `docs/plans/**`.
- No project `.claude/settings.json`: no hooks, no skills, no shared allowlist.
- CLAUDE.md says Godot 4.7; versions.md says local and CI are 4.8 with the API pinned at 4.7. `project.godot`'s
  `config/features` flips between "4.7" and "4.8" (it is in today's WIP), so a Godot editor here is still on 4.7
  or the file is edited by hand. Needs one answer.
- Earlier governance attempt (PR #1) was reverted: it bundled code with 4 new process docs. Lesson: no new
  process docs to read; encode process in rules, templates and skills that load only when used.

## Steps
1. **`docs/STATUS.md`** (under 60 lines): current milestone, active plan and its next step, what waits for your
   play sign-off, open branches (e.g. `wip/gallery-restart-report`), and a "last session" handoff that is
   overwritten each time (history is git). Fold `docs/notes/` into it and remove that folder.
2. **Plans get frontmatter** (`status: proposed|approved|in-progress|playtest|done`, `milestone`, `depends`,
   `updated`) and a 2-line status; long progress text moves to a "Log" section at the bottom. m1/m2 roadmaps
   and `jig.md` move to `done/` (jig.md as `done/2026-12-14-jig-proposal.md`); links repointed to m3-jig.md.
3. **`docs/README.md`**: one line per doc: what it answers and when to read it. CLAUDE.md's "Read first" table
   points there; CLAUDE.md fixed for Godot versions, "read STATUS.md first", and loses anything duplicated.
4. **Split by need, not size**: commands.md becomes a 1-page quick reference plus `docs/tech/godot-tools.md`
   for screenshot, export and art flags. interface.md gets a section index at the top (split only if natural).
   backlog.md regrouped by area with a date per entry.
5. **Path rules** for `tools/**`, `client/addons/**`, `.github/**`, and `docs/plans/**` (carries the plan
   template, so it loads only when writing a plan).
6. **Project skills** (`.claude/skills/`, loaded only when invoked): `/handoff` (update STATUS.md, commit),
   `/plan` (template + approval stop), `/verify` (picks proportionate checks from the change list, per the
   table in CLAUDE.md). Plus a SessionStart hook printing STATUS.md's top section, branch and `git status -s`
   (about 1 KB, saves the usual 3 or 4 orientation calls).
7. **`studio plans`** (table of plan frontmatter) and **`studio check --changed`** (only the crates and
   checks the diff touches; full `check` stays the pre-push gate).
8. Settle the `project.godot` version churn (record as an ADR) and line endings (CRLF warnings on `.gd` files
   despite `eol=lf`: renormalise once).

## Out of scope / for later
- LSP code navigation (rust-analyzer via a Claude Code plugin) to cut file reads; trial it separately.
- Pushing the 30 local commits to origin: worth doing soon as a backup, your call.
- `docs/world/world-design-prompt.md` is a one-off prompt; archive it unless you still use it.

## Checking
Links checked by a grep for dead `docs/` paths; `studio check` passes; steps 6 and 7 tested.

## Log
- 2026-12-15: all steps built, and more: `docs/STATUS.md`, `docs/README.md`, plan frontmatter, archive, split
  commands (`godot-tools.md`), regrouped backlog, `tech/quality.md`; rules for tools, addons, CI, plans; skills
  `/plan`, `/verify`, `/handoff`; session-start and format hooks; `studio plans`, `studio check --changed`;
  workspace lints, `forbid(unsafe_code)`, cargo-deny (found a yanked serde), CI concurrency, permissions, timeouts,
  Dependabot; `.editorconfig` and 45 CRLF files fixed; `GODOT` pointed at 4.8 (ADR 0025); rust-analyzer LSP plugin.
  Line endings needed no renormalise: the index was LF, only working copies were CRLF.
- Left as debt (backlog > Code quality): the numeric casts audit and typing 434 GDScript loop variables.
