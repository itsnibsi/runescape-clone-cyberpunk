---
paths:
  - "server/src/persist/**"
  - "server/migrations/**"
---
# Saves and the database

Read `docs/design/persistence.md` first. This is a risky change: plan it, test it, review the diff.

- An older save migrates forward, never fails. Bump `CURRENT_SCHEMA`, add a step to `MIGRATIONS` and a fixture test with
  hand-written old JSON. Never edit an old step.
- Item movements are transactional: they fully happen or don't.
- Item creation, destruction and transfer go in the audit log (source, reason, tick).
- Economically important events (trades, Exchange fills) save immediately.
- Access goes through repository traits, so Postgres can follow SQLite.
