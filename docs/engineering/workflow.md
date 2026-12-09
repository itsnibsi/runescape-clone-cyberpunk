# Engineering workflow

The process should make complex changes safer without making small changes expensive. Use judgment; the categories below are risk guides, not ceremony.

## 1. Classify the change

| Class | Examples | Process |
|---|---|---|
| Small | Typo, wording correction, obvious local bug, safe constant tweak | Make the focused change; run the nearest check/test |
| Feature | New player-facing behavior, new system, new content pipeline capability | Write a short plan, get user approval, implement in reviewable steps |
| Risky | Save schema, wire protocol, item ownership/economy, determinism, auth/security, architecture boundary, dependency/runtime change | Plan before coding; identify compatibility and failure modes; test at the affected boundary; perform a deliberate diff review |

A feature plan should be concise (usually one page), not a code dump. It must state:

- Problem and intended player/developer outcome.
- Scope and explicit non-goals (especially what remains out of the vertical slice).
- Existing systems/docs to reuse and the proposed ownership boundaries.
- Data/protocol/save compatibility implications.
- Acceptance criteria and the tests/visual checks that will prove them.
- Sequencing, dependencies and rollback/migration considerations where relevant.

Do not ask for approval on trivial fixes. Do not start implementation on feature/risky work until the user accepts the plan.

## 2. Keep work reviewable

- Work on a focused branch; never push directly to main. Suggested prefixes: feat/, fix/, refactor/, docs/, chore/.
- Keep one coherent purpose per pull request. Split unrelated work rather than creating a broad cleanup branch.
- Prefer small Conventional Commits: feat(server): add salvage action, fix(shared): reject invalid map bounds, docs(tech): clarify tick order.
- Do not rewrite shared history or force-push unless the user explicitly asks.
- Never merge a PR without explicit human approval.

## 3. Pull request expectations

A PR description should answer: **what changed, why, how it was verified, and what could break?**

Include:
- Concise problem statement and approach.
- Player-visible impact (or state that it is internal-only).
- Exact commands/checks run and their outcomes; list unrun checks honestly.
- Save/protocol/content compatibility notes when relevant.
- Screenshot(s) or short capture for visual changes.
- Follow-up work only when it is genuinely out of scope; link it to the backlog or an issue.

Before requesting review, read the diff as a whole. Look for accidental scope, generated/cache files, secrets, unchecked error paths, outdated docs, brittle tests and regressions at layer boundaries.

For a solo contributor, the same standard applies as a self-review: take a fresh pass over the diff and verify the stated acceptance criteria. Do not invent an approval from another reviewer.

## 4. Plans, roadmap and backlog

- Active plans live at docs/plans/YYYY-MM-DD-<topic>.md.
- Move a plan to docs/plans/done/ only after its acceptance criteria are satisfied. Add a short outcome note if implementation differed materially from the plan.
- docs/plans/m1-roadmap.md is the single source of truth for the current milestone, completed work and next proposed step; proposals do not become accepted scope until the user approves them.
- Put worthwhile but out-of-scope ideas in docs/backlog.md, with enough context to understand the value. Do not let the backlog become a second roadmap.
- Keep work in progress small. Finish or explicitly defer the current vertical slice before opening parallel feature threads.

## 5. Technical decisions and documentation

Write an ADR in docs/tech/decisions/NNNN-<title>.md when a choice has long-lived consequences or changes an architecture boundary. Include context, decision, alternatives considered, consequences and migration/compatibility implications. Do not create an ADR for routine implementation details.

Update the closest design/technical document in the same PR as the behavior change. Keep the distinction between **implemented** and **intended** behavior explicit. Update docs/tech/system-map.md when module ownership, data flow or system boundaries change; update docs/tech/tick-order.md when tick stages/order change.

## 6. Completion and release hygiene

Use [the quality bar](quality-bar.md) and [the quality gates](quality-gates.md) as the definition of done. Keep docs/tech/versions.md current when a toolchain or dependency version changes. Do not change runtime, dependency, packaging or release policy without checking current vendor documentation and the impact on all supported platforms.
