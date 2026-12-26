# Hosting a server others can join

One program, one machine, about a thousand people (`docs/tech/performance.md`). It has been tested with bots and has never yet run for
strangers or for a week: start with people you know, and look at its log and its numbers (below) while you do.

**Before you let strangers in:** make yourself an operator, copy the backups to another disk, and try restoring one. There is no way yet to
reset a forgotten password, and nobody can appeal a ban but by writing to you: tell people where.

1. **Build:** `cargo build --release -p server`. Take `target/release/server` and the `content/` folder. Every player needs a
   client built from the same version, with the same maps. (For a realm split in processes, below, the `region`
   binary from the same build must sit beside `server`.)
2. **A certificate** for the name people will type. With a domain of your own, any ACME client makes one (`fullchain.pem`,
   `privkey.pem`). To try it at home, make your own and give `cert.pem` to the players:

   ```
   openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout key.pem -out cert.pem -days 90 -subj "/CN=localhost" -addext "subjectAltName=DNS:localhost" -addext "basicConstraints=critical,CA:FALSE"
   ```
3. **Start it:**

   ```
   server --online --bind 0.0.0.0 --port 43600 --tls-cert cert.pem --tls-key key.pem --db realm.db --content content
   ```
   `--bind ::` listens on IPv6. `--max-players` is 1000 unless given. Let TCP port 43600 through the firewall. A renewed
   certificate is read at the next start.
4. **Join:** tick "Join a server" on the login screen, type the address (the port only if it is not 43600), a password, and
   the first time tick "Make a new account". With a certificate of your own, start the client with `-- --server-ca=<path to cert.pem>`.
   If the server is full the screen shows the place in line and goes in by itself.
5. **Back up:** the server does it itself (below).

6. **Stop it** with ctrl-c, or `systemctl stop` and the like on Linux: everybody is saved and a last backup made. Killing it outright loses up to a minute.

**When a line drops,** the character stands where it was for 30 seconds, longer in a fight, and the client goes on trying for two minutes. A
restart of the server shorter than that is only a pause to those who play. **When the server is full,** people wait in a line and are told
their place; moderators and operators do not.

Chat: `/help` lists the commands. To try it alone, on one machine and without a certificate: `server --online --port 43600`, then
join `127.0.0.1` with two clients.

## A realm in several processes
One process holds about a thousand people; for more, split the world by `content/regions.toml` across processes:

```
cargo build --release -p server
server --realm --online --bind 0.0.0.0 --port 43600 --tls-cert cert.pem --tls-key key.pem --db realm.db --content content
```

`server --realm` is the gate (logins, passwords, queue, the database). For each region in `regions.toml` it starts a
`region` process beside its own binary — so the `region` binary must be in the same folder as `server` (copy both
when deploying) — and people walk across region borders without signing in again. Stopping the gate (ctrl-c) stops
every region with its saves sent; killing the gate outright loses whatever the regions had not yet sent, and the
regions exit instead of running on without it. Regions talk to the gate on this machine only, under a token invented
per start. The regions' log lines mix with the gate's on stderr, each tagged with its region. A region that dies while
running is not restarted for you: its people are stranded until the gate is started again. Not yet tried with real
people: start with people you know (as above).

## Keeping order
**The first operator.** Join the server once to make your account, then on the server's machine (it may keep running):

```
server --db realm.db --operator <name>
```

`--moderator <name>` and `--no-operator <name>` work the same way. Ranks are given nowhere else. A new rank counts from that
person's next sign-in; a rank taken away stops their commands at once.

There are three ranks: player, moderator, operator. Nobody acts on themself, or on somebody of their own rank or above.
Commands are typed in chat, and `/help` lists those you may use.

| Command | Who | What it does |
|---|---|---|
| `/report <name> <what>` | everyone | Keeps the words with the last 10 lines that person said aloud, to the world, or in whispers to you (from the last 5 minutes). One every 30 s, 5 open at most. |
| `/reports` | moderator | The oldest open reports and how many wait. Those about you are left out. |
| `/close <number>` | moderator | Marks a report as dealt with. Not one about yourself. |
| `/look <name>` | moderator | Rank, last sign-in and record of an account, online or not. |
| `/mute <name> <time> <why>` | moderator | They cannot speak or whisper to anybody. Playing and trading go on. |
| `/unmute <name>` | moderator | Lifts it. |
| `/eject <name> <why>` | moderator | Puts somebody off the server. They may sign in again. In a fight the character stays until it is over. |
| `/ban <name> <time> <why>` | operator | Puts them off at once, also out of a fight, and refuses sign-ins until the time is up. |
| `/unban <name>` | operator | Lifts it. |
| `/announce <text>` | operator | Says it to everyone online. |
| `/save` | operator | Writes everybody to the database now. |

A time is `10m`, `2h` or `3d`, at most a year, or `forever`. A name with spaces that belongs to somebody offline may need
quotes: `/ban "Mara Voss" 2d why`. (`/kick` is something else: a party leader putting somebody out of the party.)

Every command of a moderator or operator is in the `operator_log` table of the database, and every mute, ban and eject
is also in `sanctions`. Nothing there is deleted.

## Backups
An online server copies its database into a `backups` folder beside it every hour and when it stops cleanly (see 6 above),
and checks each copy. It keeps the last 24 and one a day for 14 days. **They are on the same disk as the database:**
copy the folder somewhere else now and then, or a dead disk takes both. Files there are whole and can be copied while
the server runs. A failed backup is an error in the log and is tried again after five minutes.

To go back to one: stop the server, then

```
server --db realm.db --restore backups/realm-20261225T013000Z.db
```

(times are UTC). The database that was there is kept as `realm.db.before-restore-<time>`. The restore refuses while a
server is running on the database. `realm.db.lock` beside it is how it knows; leave that file be.

## Numbers
`--metrics 9100` serves how the server is doing at `http://127.0.0.1:9100/metrics`, in Prometheus's text format
(`curl` shows it). It listens on this machine only; to read it from elsewhere, use an SSH tunnel or a scraper that
runs here. No names or addresses are in it.

| Name (after `last_neon_`) | What it is |
|---|---|
| `start_time_seconds` | when the server started (unix time) |
| `people_online` | characters in the world, also one left standing by a dropped line |
| `login_queue` | people waiting in line for a place on a full server |
| `ticks_total`, `ticks_over_budget_total` | ticks run; those over 50 ms |
| `tick_average_seconds`, `tick_worst_seconds` | over the last whole minute of ticks; absent in the first |
| `unwritten_saves` | characters with a save not yet in the database; should stay near 0 |
| `sent_bytes_total`, `received_bytes_total` | game messages, not counting TLS |
| `seconds_since_backup`, `backup_failures_total` | age of the last good backup (absent before the first) |

Worth watching: a `seconds_since_backup` over two hours, `unwritten_saves` that keeps growing, and ticks over budget.
