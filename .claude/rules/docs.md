---
paths:
  - "docs/**"
  - "AGENTS.md"
  - "CLAUDE.md"
  - "CONTRIBUTING.md"
  - ".github/**"
---
# Documentation and project process

Read AGENTS.md and docs/engineering/workflow.md.

- Distinguish implemented behavior from intended design. Do not present a plan, backlog entry or aspiration as shipped functionality.
- Keep docs/plans/m1-roadmap.md as the single milestone status source; avoid duplicate checklists in agent briefs or design documents.
- Update the closest design/technical document in the same change as behavior. Update the system map for ownership/data-flow changes, tick order for stage changes, protocol history for wire changes and versions for tool/dependency changes.
- Write an ADR only for durable architectural decisions, not routine coding choices.
- Keep plans outcome-focused, short and code-free. Record scope, non-goals, boundaries, compatibility, acceptance criteria and verification.
- Ensure commands, paths, versions and workflow claims match the repository. If a check was not run, say so plainly.
- Keep contributor process lightweight. Do not add mandatory templates, meetings, coverage percentages or tooling without a demonstrated benefit.
