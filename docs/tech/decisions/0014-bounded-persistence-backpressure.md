# 0014 Bounded persistence queues and tick backpressure

Status: accepted (2026-12-09)

## Context

The persistence actor originally coalesced character snapshots by ID, but the actor's audit vectors could continue to
grow while the database was unavailable. Coalescing alone also does not bound snapshots for an arbitrary number of
distinct characters. A prolonged database outage could therefore consume unbounded memory while the simulation kept
accepting mutations whose durable state had not been written.

Dropping audit rows or accepting economic mutations without their audit trail is not an acceptable overload policy.
An unbounded queue is also not acceptable. The world must keep database IO outside `World::tick`, but it does not
have to keep advancing when its durable-state backlog reaches a defined safety limit.

## Decision

- Bound queued **and in-flight** distinct character saves with
  `PersistConfig.max_pending_saves` (4,096 by default).
- Bound queued **and in-flight** audit entries with
  `PersistConfig.max_pending_audit_entries` (16,384 by default).
- Coalesce repeated saves for a character already waiting in the shared queue to the newest snapshot. Retain every
  audit entry, including entries associated with saves and standalone item-log entries.
- When a new submission would exceed either budget, block the tick-thread producer on a condition variable until
  the persistence actor successfully commits writes and releases capacity. This is intentional backpressure: the
  simulation pauses rather than dropping state/audit data or allowing memory to grow without bound.
- A single indivisible audit batch may exceed the configured audit budget when no audit entries are outstanding.
  Subsequent submissions wait for that batch to commit.
- Count entries being written as pending until their database transaction succeeds. On failure, restore the original
  audit entries for retry. When an older in-flight save fails and a newer snapshot for that character is already
  queued, merge the older audit entries before the newer ones and retain the newer snapshot.
- Before stopping the tick thread, open a drain that wakes blocked producers. The thread completes its final tick and
  queues final saves, then joins. Only after producers stop does the actor drain pending writes. Explicit shutdown
  and command-channel closure both retry up to `shutdown_attempts` and log any remaining unsaved snapshot/audit
  counts; they do not claim those writes succeeded.

## Alternatives considered

- **Drop excess audit entries or reject individual mutations:** rejected because it can lose economic history or
  leave gameplay outcomes without their matching audit trail.
- **Keep an unbounded queue:** rejected because a database outage can grow process memory without a defined limit.
- **Continue ticking and only pause producers asynchronously:** rejected for the current single-threaded world loop;
  it would require a more involved admission/transaction model to prevent later gameplay from depending on mutations
  whose persistence budget was not reserved.
- **Fail the whole server immediately at the first full queue:** safer than dropping data but less useful than pausing
  until SQLite recovers, and less graceful for transient stalls.

## Consequences

- A prolonged database stall causes visible simulation slowdown or a pause once either budget fills. This is an
  availability trade-off in favor of bounded memory and audit integrity.
- The configured limits are operational defaults, not proven production capacity. Load-test sustained and bursty
  writes, database recovery, and shutdown behavior before exposing the server to external multiplayer or a larger
  player population.
- Tick-thread blocking must remain isolated to the persistence hand-off. Do not move database operations into
  `World::tick`, and do not silently bypass the limits.
- A single oversized audit batch can temporarily exceed the audit budget; the next producer waits until it is
  committed. Consider a separate hard per-tick audit-batch limit if future game systems can generate unusually large
  indivisible batches.
