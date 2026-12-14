# Persistence

How characters are stored and when. Decisions and reasons: `docs/tech/decisions/0006-persistence-actor.md` and
`docs/tech/decisions/0014-bounded-persistence-backpressure.md`.

## Data model (`server/migrations/`)
- `accounts(id, username, username_key UNIQUE, password_hash NULL, created_at, last_login)`: one per canonical name key.
- `characters(id, account_id, name, name_key UNIQUE, schema_version, data, created_at, updated_at)`: `data` is the JSON snapshot.
  Times are unix seconds.

## Snapshot versioning
`CharacterSnapshot` (`server/src/persist/snapshot.rs`) is what survives logout: the position, run energy (since schema 2) and the interface layout (since schema 3, ADR 0011) the inventory's filled slots (since schema 4) what is worn (since schema 5), the bank (since schema 6) and script vars that differ from their default (since schema 7; setting one saves at once) XP per skill (since schema 8) health, absent when full (since schema 9) and the recovery cache, if there is one (since schema 10; `combat.md`) fitted implants and their charge (since schema 11; `items.md`) and nothing of the handcar, which came and went within schemas 12 and 13: schema 14 moves whatever an old save held on the cargo bed to the bank (or the inventory, or refuses the login rather than lose it) and drops the riding flag. Schema 15 adds `known_stops`, the Line stops walked to (by board id; `null` in an older save means all of them). A save made during a Line tram ride puts the character at the station they were going to. Rules:
- Every write stores `CURRENT_SCHEMA`. Unknown extra JSON fields are ignored when reading.
- **To change the snapshot:** bump `CURRENT_SCHEMA`, add a function `fn(&mut serde_json::Value) -> Result<(), String>` that turns
  schema *n* into *n + 1* to the end of `MIGRATIONS`, and add a fixture test with a hand-written JSON of the old version. Never
  edit an old step.
- An older version migrates forward on load. A newer version (`FromFuture`) or unparseable data (`Corrupt`) makes the login fail
  with `DataUnreadable`; the row is left exactly as it was.

## When saves happen
| Trigger | Where |
|---|---|
| Player leaves (logout, disconnect, dropped connection) | `World` stage 1 |
| Every 600 ticks (a minute) per player, offset by connection id so players spread out | `World::stage_autosave`, stage 7 |
| Server shutdown, for everyone still in the world | tick runner, then the actor drains |
| Dropping, picking up or being given an item: at once | `World` (`items.rs`) |
| Each item gathered, with its XP: at once | `World` (`skills/work.rs`) |
| Being knocked out, recovering from the cache or losing it: at once | `World` (`combat.rs`, `cache.rs`) |
| Equipping, unequipping, depositing, withdrawing, buying or selling: at once | `World` (`equipment.rs`, `bank.rs`, `shop.rs`) |
Economically important events (trades, Exchange) will save immediately when they exist.
After a `kill -9` a character is at most one autosave interval (60 s) behind.

## Item audit log
`item_audit(id, at, tick, character_id NULL, item, count, reason)`. `count` is positive into a character's hands and
negative out of them or out of the world. A character's lines are written in the same transaction as the snapshot that
shows the change; if several saves are merged while the database is slow, every line is kept. Lines with no character
(`despawn`) are written on their own.

## Bounded queues and backpressure

The persistence actor counts queued **and in-flight** character saves against
`PersistConfig.max_pending_saves` (4,096 by default) and audit entries against
`PersistConfig.max_pending_audit_entries` (16,384 by default). Repeated saves for a character already waiting in
the queue coalesce to the newest snapshot, but audit entries and standalone item-log entries are retained individually.

When a new character save or audit submission would exceed its budget, the tick thread waits until the actor
commits writes and releases capacity. Repeated saves for a character already waiting in the map replace its snapshot
without consuming another save slot. The actor continues retrying database writes independently. This deliberately
pauses world simulation during a prolonged database outage rather than growing memory without bound or dropping
economic history. A single indivisible audit batch may exceed the configured audit budget if it is the only
outstanding batch; later submissions wait for it to commit. During shutdown, blocked submissions are released so
the last tick can finish, after which the actor drains the queue using the configured shutdown attempts. Any records
still unwritten at that point are reported in an error log.

## Ordering guarantee
`submit_save` records the snapshot in a shared map first; the actor writes that map before handling any command, including a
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
- Snapshot schema versioning: a save from an older version must migrate forward, never just fail.
