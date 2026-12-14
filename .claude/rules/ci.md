---
paths:
  - ".github/**"
---
# CI

- Every downloaded tool is pinned by version and SHA-256 (or SHA-512) checksum; versions match `docs/tech/versions.md`
  and `studio doctor` reads its pins from `ci.yml` (ADR 0021): keep the `env:` names it parses.
- Actions are pinned to a major tag from a trusted publisher; the workflow token stays read-only.
- What CI runs is listed in `docs/tech/quality.md` > What runs where: update it in the same commit.
