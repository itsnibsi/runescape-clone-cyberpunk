---
paths:
  - "server/src/persist/**"
  - "server/migrations/**"
---
# Saves and the database

Read `docs/design/persistence.md` first. This is a risky change: plan it, test it, review the diff.

- While the rework runs (one player, 2026-12-21) saves do not migrate: change the shape, delete the local database.
  Once a second person plays, an older save migrates forward: bump `CURRENT_SCHEMA`, add a step to `MIGRATIONS` and a
  fixture test with hand-written old JSON. Never edit an old step.
- Item movements are transactional: they fully happen or don't.
- Item creation, destruction and transfer go in the audit log (source, reason, tick).
- Economically important events (trades, Exchange fills) save immediately.
- Access goes through repository traits, so Postgres can follow SQLite.
