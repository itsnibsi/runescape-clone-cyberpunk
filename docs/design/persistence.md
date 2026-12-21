# Persistence

How characters are stored and when. Decisions and reasons: `docs/tech/decisions/0006-persistence-actor.md`.

## Data model (`server/migrations/`)
- `accounts(id, username, username_key UNIQUE, password_hash NULL, created_at, last_login)`: one per canonical name key.
- `characters(id, account_id, name, name_key UNIQUE, schema_version, data, created_at, updated_at)`: `data` is the JSON snapshot.
  Times are unix seconds.

## Snapshot versioning
`CharacterSnapshot` (`server/src/persist/snapshot.rs`) is what survives logout: position, run energy, the interface layout,
the pack, what is worn, the bank, fitted implants and their charge, script vars that differ from their default (setting
one saves at once), XP for every stat (by stat number), the current value of each pool stat below its level (hit points, the pool of Constitution), the recovery cache (`combat.md`), the Line stops walked to
(`null` knows them all) and what the cutters hold for sale back. A save made during a Line tram ride puts the character at
the station they were going to.

**The schema restarted at 1 on 2026-12-21** with the rework: one player, no saves worth keeping, so the 16-step chain was
deleted and so were the old databases. The machinery stays (`MIGRATIONS` is empty). Rules:
- Every write stores `CURRENT_SCHEMA`. Unknown extra JSON fields are ignored when reading.
- **To change the snapshot:** bump `CURRENT_SCHEMA`, add a function `fn(&mut serde_json::Value) -> Result<(), String>` that turns
  schema *n* into *n + 1* to the end of `MIGRATIONS`, and add a fixture test with a hand-written JSON of the old version. Never
  edit an old step.
- An older version migrates forward on load once a step exists. A newer version (`FromFuture`) or unparseable data (`Corrupt`) makes the login fail
  with `DataUnreadable`; the row is left exactly as it was.

## When saves happen
| Trigger | Where |
|---|---|
| Player leaves (logout, disconnect, dropped connection) | `World` stage 1 |
| Every 600 ticks (a minute) per player, offset by connection id so players spread out | `World::stage_autosave`, stage 7 |
| Server shutdown, for everyone still in the world | tick runner, then the actor drains |
| Dropping, picking up or being given an item: at once | `World` (`items.rs`) |
| Each turn of gathering or making, with its items, XP and vars: at once | `World` (`runs.rs`), for `skills/*.luau` |
| Being knocked out, recovering from the cache or losing it: at once | `World` (`combat.rs`, `cache.rs`) |
| Equipping, unequipping, depositing, withdrawing, buying or selling: at once | `World` (`equipment.rs`, `bank.rs`, `shop.rs`) |
Economically important events (trades, Exchange) will save immediately when they exist.
After a `kill -9` a character is at most one autosave interval (60 s) behind.

## Item audit log
`item_audit(id, at, tick, character_id NULL, item, count, reason)`. `count` is positive into a character's hands and
negative out of them or out of the world. A character's lines are written in the same transaction as the snapshot that
shows the change; if several saves are merged while the database is slow, every line is kept. Lines with no character
(`despawn`) are written on their own.

## Ordering guarantee
`try_save` records the snapshot in a shared map first; the actor writes that map before handling any command, including a
`Load`. The online claim of a leaving player is released only after its final save was recorded. So once a relogin is accepted,
it loads at least everything the previous session had saved.

## Not here yet
Passwords,
several characters per account, Postgres.

## Intended
From the project brief: what the game is meant to be. The rest of this file describes what exists.

### Persistence
- Repository traits (`CharacterRepo`, `BankRepo`, `ExchangeRepo`, `AccountRepo`, …) with SQLite and Postgres
  implementations. Use `sqlx` migrations.
- Save on logout, on an interval (e.g. every 100 beats (a minute) per player, staggered), and **immediately** for
  economically important events (Exchange trades, player trades).
- **Item movements are transactional.** A trade or Exchange fill either fully happens or doesn't.
- Keep an **audit log** of item creation, destruction and transfer (source, reason, tick). This is useful for
  debugging now and essential for an online economy later.
- Snapshot schema versioning: while the rework runs saves do not migrate (one player); once a second person plays, an older save must migrate forward, never just fail.
