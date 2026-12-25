# Persistence

How characters are stored and when. Decisions and reasons: `docs/tech/decisions/0006-persistence-actor.md`.

## Data model (`server/migrations/`)
- `accounts(id, username, username_key UNIQUE, password_hash NULL, created_at, last_login)`: one per canonical name key.
- `characters(id, account_id, name, name_key UNIQUE, schema_version, data, created_at, updated_at)`: `data` is the JSON snapshot.
  Times are unix seconds.
- `exchange_offers(character_id, schema_version, data, updated_at)`: everything one character has at the Exchange (offers,
  what they hold, what waits to be collected, running buying limits) as JSON (`persist/offers.rs`). It is apart from the
  character because offers fill while their owner is away. A buying limit is stored as ticks left.
- `exchange_trades(at, tick, item, count, price, buyer_id, seller_id)`: every trade made; the last few of each item give
  its price.

## Snapshot versioning
`CharacterSnapshot` (`server/src/persist/snapshot.rs`) is what survives logout; its fields are documented there. Setting a
script var saves at once. A save made during a Line tram ride puts the character at the station they were going to.

While the rework runs old saves do not migrate (one player): the schema restarted at 1 on 2026-12-21 and `MIGRATIONS` is
empty. The machinery stays:
- Every write stores `CURRENT_SCHEMA`. Unknown extra JSON fields are ignored when reading.
- **To keep old saves through a change:** bump `CURRENT_SCHEMA`, append a `fn(&mut serde_json::Value) -> Result<(), String>`
  that turns schema *n* into *n + 1* to `MIGRATIONS`, and add a fixture test with hand-written JSON of the old version.
  Never edit an old step.
- A newer version (`FromFuture`) or unparseable data (`Corrupt`) makes the login fail with `DataUnreadable`; the row is
  left exactly as it was.

Offers have their own number (`OFFERS_SCHEMA`). A server that cannot read a row of them does not start, and leaves the row
as it was.

## When saves happen
| Trigger | Where |
|---|---|
| Player leaves (logout, disconnect, dropped connection) | `World` stage 1 |
| A line drops on a server for others: at once, and again when the character goes | `World` (`away.rs`) |
| Every 600 ticks (a minute) per player, offset by connection id so players spread out | `World::stage_autosave`, stage 7 |
| Server shutdown, for everyone still in the world | tick runner, then the actor drains |
| Dropping, picking up or being given an item: at once | `World` (`items.rs`) |
| Each turn of gathering or making, with its items, XP and vars: at once | `World` (`runs.rs`), for `skills/*.luau` |
| Being knocked out, recovering from the cache or losing it: at once | `World` (`combat.rs`, `cache.rs`) |
| Fitting or removing an implant, using a charge cell: at once | `World` (`implants.rs`) |
| Equipping, unequipping, depositing, withdrawing, buying or selling: at once | `World` (`equipment.rs`, `stored.rs`, `shelf.rs`) |

A trade between two people saves both at once in one transaction (`SaveRequest::with`), as does picking up what somebody else dropped.

### The Exchange
A `SaveRequest` carries a snapshot, offers, or both, so that somebody who is away can be written. In the actor's queue each
character has at most one unwritten snapshot and one unwritten offers blob, newer ones replacing older, and every log line.
Placing and collecting write the character and their offers in one transaction. A trade changes two people's offers, and
their saves name each other (`with`), so all of it is written or none. That matters even for a side with nothing new: if
Ann's placing is still unwritten when Bob fills it, Ann's character, Ann's offers and Bob's offers go together.
After a `kill -9` a character is at most one autosave interval (60 s) behind.

## Item audit log
`item_audit(id, at, tick, character_id NULL, item, count, reason)`. `count` is positive into a character's hands and
negative out of them or out of the world. A character's lines are written in the same transaction as the snapshot that
shows the change; if several saves are merged while the database is slow, every line is kept. Lines with no character
(`despawn`) are written on their own.

## Ordering guarantee
`try_save` records the snapshot in a shared map first; the actor writes that map before handling any command, including a
`Load`. The online claim of a leaving player is released only after its final save was recorded. So once a relogin is accepted,
it loads at least everything the previous session had saved. A character that is still in the world is never loaded: whoever signs in takes over
the living one (`world/away.rs`), decided in the tick thread, and `World::join` refuses a character id that is there already.

## Passwords
Only a server started with `--online` uses them (ADR 0036). `password_hash` holds an Argon2id string with its own salt and
settings. An account without one (made by a local game) cannot be opened or claimed on such a server. Making an account is a
single insert that fails if the name is taken, so two people cannot get the same one. There is no reset yet.

## Backups
Only a server started with `--online` makes them (`persist/backup.rs`); a local game gets no folder and no files.

- One an hour after the last, and one at a clean stop, after the final saves are written. A failed one (full disk,
  folder not writable) is an error in the log, leaves the older ones alone and is tried again after five minutes.
- Made with `VACUUM INTO` on a connection of its own, so saves go on beside it (the store's pool has one connection
  and they would wait behind it). The tick thread has no part in it.
- Written as `backups/<db stem>-<UTC>.db.tmp` beside the database, checked (`integrity_check`, the accounts and
  characters can be counted), synced, then renamed to `.db`. A file with a real name is always a good one. A leftover
  temporary file is removed by the next backup.
- Kept: the newest 24, and the newest of each of the last 14 days that have one (days the server was off do not use
  up the 14). Only files whose whole name fits `<stem>-YYYYMMDDTHHMMSSZ.db` are ever deleted (`backup_names.rs`).
  Two databases in one folder that differ only in extension would share names: give them different stems.

### Restoring
`server --db realm.db --restore backups/realm-20261225T013000Z.db`, with the server stopped. It checks the backup,
copies it (with `VACUUM INTO`, so a source that still has a journal is whole), moves the present `realm.db` and its
`-wal`, `-shm` and `-journal` to `realm.db.before-restore-<UTC>` (nothing is deleted) and puts the copy in its place.
To undo it, restore from that file.

It refuses while a server is using the database, seen two ways:
- an online server holds an operating system lock on `realm.db.lock` for as long as it runs. The system lets it go
  when the process ends however it ends, so a crash leaves nothing stuck; the empty file stays. A second online
  server on the same database will not start either.
- a local server takes no lock, but its open connection keeps SQLite's shared lock, so the restore cannot have the
  database to itself. This is why the pool always keeps a connection open.

## Not here yet
Several characters per account, password reset, Postgres.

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
