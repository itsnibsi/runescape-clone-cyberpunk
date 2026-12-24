# 0038: Running a realm for strangers

2026-12-25. Status: accepted. Plan: `docs/plans/2026-12-24-running-a-realm.md` (in git once it is done).

## Context
ADR 0036 let others join a server, but nobody could be removed from one, a dropped line lost your place, and the only copy of the
world was the database itself. A game played alone runs the same program and must not notice any of this.

## Decision
**One owner of a character.** The set of names that are in (`online.rs`) and the tick thread decide together: a name is in once, and its claim
is let go only after its last save is on its way. Signing in with the right password while the character is still in the world hands that same
character to the new connection inside one tick (`world/away.rs`); it is never loaded a second time. The old connection is told why it ends.

**Leaving is not a way out of a fight.** On an online server a character whose line drops stays 30 seconds, and longer while something is after
it, five minutes at the most. A goodbye outside a fight takes effect at once; inside one it waits like a dropped line. Alone (`linger` off) both
are at once, as before.

**Rank is given on the server's command line** and nowhere else, so a stolen account cannot raise itself or others. Moderators warn, mute and
eject; operators also ban, announce and save. Nobody acts on their own rank or above. `::` commands stay with `--dev`, which `--online` excludes.

**Sanctions are lines, never edits.** Each names who, whom, why, from when and until when, on the account; lifting one is a line of its own.
A ban is checked after the password, so a stranger learns nothing about an account by asking.

**The server backs itself up** with SQLite's own copy (`VACUUM INTO`), checks what it wrote by opening it, and throws away old copies only
after a new good one. Postgres waits: one process and one disk are enough until stage 5, and storage is behind traits.

**A full server queues.** The place is held by the open connection, so there is nothing to forge or to clean up.

**Numbers on this machine only.** A page in Prometheus' format on the loopback address, without names of people in it.

## Revisit if
A realm is spread over several processes (stage 5): the claim on a name then needs an owner outside any one of them.
