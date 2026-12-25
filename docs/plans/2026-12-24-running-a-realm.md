---
status: playtest
milestone: m3
depends: [2026-12-24-online.md]
updated: 2026-12-25
---

# Running a realm: stage 3 of the online road

Status: built, waits for the user's play. Same standing request and same way of deciding as `2026-12-24-online.md`: choices are Claude's, logged, reversible.

## Goal
Somebody can run a server for people they do not know: remove who misbehaves, keep the world safe on disk, see how it is doing, and a
player whose line drops is back where they were in seconds. Playing alone changes in nothing.

## Rules
- **Operators** are accounts with a rank, given only on the server's own command line (`server --db realm.db --operator <name>`, and
  `--no-operator`), never over the network. Two ranks: moderator (mute, kick) and operator (also ban, announce, save). Nobody acts on
  someone of their own rank or above.
- **Commands** typed like the rest: `/kick`, `/mute <name> <time> <why>`, `/unmute`, `/ban <name> <time|forever> <why>`, `/unban`, `/announce`,
  `/look <name>` (online or not, sanctions so far). They are for a server started with `--online`; `::` stays for `--dev`.
- A sanction is on the **account**, names who gave it, when, until when and why, is never deleted (lifting is a line of its own), and works on
  somebody offline. A ban ends the session at once with its save, and a banned sign-in is told until when and why, after the password only.
- **Reports:** `/report <name> <what>` stores the words and the last lines that person said in public or to the reporter. Operators see how many wait at sign-in; `/reports` lists them.
- **A dropped line:** the character stays for 30 s (longer in a fight: until 6 beats after it), and signing in as the same account takes it over
  where it stands, with no waiting. The client tries by itself, says so, and gives up after two minutes. Leaving on purpose out of a fight is still at once.
- **Backups** by the server itself: a consistent copy every hour and at a clean stop, the last 24 and one a day for 14 days, checked by opening the copy.
- **A full server** queues people and tells them their place, instead of refusing.
- **Numbers:** a page of plain text (Prometheus format) on this machine only (`--metrics <port>`): people, queue, tick times, unwritten saves, bytes, and age of the last backup.

## Steps
1. Ranks and sanctions: migration, repository, command line, ban at sign-in. Tests first.
2. Commands and reports in the world, with an audit line for every act.
3. Taking over a dropped session; the client's own reconnect. Tests first: no copy of a character, no lost item, no way to escape a fight.
4. Backups and restoring one (written down and tested).
5. The queue, and the numbers. A soak: bots coming, going and being cut off for ten minutes at 300 people, counted at the end.
6. Docs: `docs/guides/host.md` rewritten for strangers, ADR, protocol, persistence, playtest.

## Out of scope (to `backlog.md`)
Postgres (one process and one disk are enough until stage 5 asks for more; the repositories are traits), password reset (needs e-mail or an operator's
word), appeals, a web page for operators, filters on words, automatic detection of bots.

## Risks
- Two sessions of one character. One owner decides, in the tick thread, and the old connection is cut before the new one is answered.
- An operator's account stolen: ranks do not come with items or `::` commands, and every act is logged with who did it.

## Checking
Full `studio check` and Godot smokes; two real clients over TLS; the soak. "A week untended" cannot be shown here and stays open.

## Log
- 2026-12-25: steps 1 to 6 built (protocol 46). `server/tests/soak.rs`, run for ten minutes: 300 bots sign in, trade, are cut off, taken over and leave, and the money in the
  database is the same afterwards. `client-ext/tests/realm.rs`: a cut line and a restarted server are come back to. Not tried: real people, a slow
  line, a week untended, and `systemctl stop` on a Linux machine (compiled only).
