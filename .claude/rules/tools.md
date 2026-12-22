---
paths:
  - "tools/**"
---
# Studio CLI and content-check

Read `docs/tech/commands.md` first (what each command promises); ADRs 0021 and 0022 for why.

- `studio` stays a thin, cross-platform orchestrator: logic that the server or loader owns stays there and is called,
  not copied. No shell-specific behaviour (PowerShell and bash both run it).
- Every `--json` output is a contract the Jig panel reads: add fields, never rename or remove them without updating
  `client/addons/jig/*_model.gd` and its `model_test.gd` in the same commit.
- `LN-CONTENT-*` codes never change meaning; new ones go at the end of the table in `docs/design/content.md`.
- Pure functions (parsing, diff-to-steps, frontmatter) get unit tests in the same file; commands that spawn processes
  get one integration test or a documented manual check.
- Update `docs/tech/commands.md` in the same commit as a new command or flag.
