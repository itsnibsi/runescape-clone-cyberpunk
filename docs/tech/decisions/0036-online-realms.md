# 0036: Servers others can join

2026-12-24. Status: accepted. Plan: `docs/plans/2026-12-24-online.md`.

## Context
The user asked for an MMO of World of Warcraft's scale, made from what we have, with every choice written down. The server was
already authoritative and ran 1000 people in a tick, but anyone who knew a name could log in as it, everything went over the
wire in the clear, and it listened only to its own machine. Pillar 6 of `CLAUDE.md` had stopped such work until a second
person plays; the request lifts that.

## Decision
**The scale to steer by:** realms of 3000 people, many realms, no seams inside one. One process holds about 1000 today, and 2000 is over
the budget (`performance.md`), so a realm needs its regions in processes of their own (stage 5 of the plan). Nothing built now assumes
that there is only one process, but nothing prepares for it either.

**One server program, two ways in** (`server/src/access.rs`). Without `--online`, a name is enough and only this machine
can connect: the single-player game, unchanged. With it, `SignIn` needs a password, and limits apply. `--online` and `--dev`
exclude each other, since dev commands are for everyone.

**Passwords** are 10 characters to 128 bytes, stored as Argon2id with the crate's defaults (19 MiB, 2 passes), hashed off the
tick thread, four at once. An unknown name gets the same answer as a wrong password, though sooner:
names are no secret, `/who` lists them. A name from a server without
passwords cannot be claimed on one with them.

**TLS 1.3, inside the server** (rustls). Listening on anything but this machine demands a certificate: there is no way to
start a public server in the clear. The client trusts the public authorities, and one more file with `--server-ca=`. To its own
machine it speaks in the clear, unless given that file. It tries every address a name has: `localhost` alone has two, and the first
is often not listened on.

**Limits**, per address (an IPv6 /64 counts as one): 10 connections, 10 wrong passwords and 5 new accounts in 10 minutes. Per
connection 40 messages a second with 80 saved up; beyond that the server reads more slowly instead of throwing anyone out. In all
1000 players and 1500 connections (`--max-players`).

**Everything a player gets in a tick goes as one parcel**, one queue entry and one write. Before, joining a crowd meant more than
256 messages, which overflowed the queue and dropped whoever joined.

**In a crowd people see less far.** On an online server nobody is shown more than about 200 players: their sight for players shrinks
in steps from 40 tiles to 7, and grows back only with room to spare. Party members are always shown. Creatures and things are
not affected.

**Parties, whispers, the world channel and `/ignore`** are Rust, not scripts (ADR 0032 keeps rules in scripts): they carry
no game rules, and scripts have no notion of a connection. Shared credit and loot (stage 4) will be scripts.

## Consequences
- The protocol is version 39. The snapshot gained `ignored`, empty in older saves; the schema number stays.
- A host needs a certificate for a real name. `docs/guides/host.md` says how.
- **Not ready for the public:** nobody can be removed from a server, a lost password is lost for good, and SQLite is one file on
  one disk. Stage 3 of the plan comes first.
- rustls brings aws-lc, C code that is built with the server and the client: longer first builds.

## Rejected
- **TLS by a proxy in front:** one more thing to install and get wrong, and the limits would see only the proxy's address.
- **The `ring` provider of rustls:** deprecated there, and without the post-quantum key exchange.
- **A login service apart from the game server:** needed for many realms, not for one.
- **UDP or QUIC:** a 600 ms beat does not notice what TCP costs.
- **Creatures that stand still while nobody is near.** Built, measured and taken out. With 5544 creatures it saved 0.6 of 4.3 ms with 20 players, and
  *cost* 3 to 6 ms with 1000 to 2000, when looking up who is near whom is more work than the walking.
  Finding neighbours by place, built beside it, is what made creatures cheap.
