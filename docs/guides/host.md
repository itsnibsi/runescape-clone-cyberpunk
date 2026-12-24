# Hosting a server others can join

For friends first: the rest of what running a server for strangers needs is being built (`docs/plans/2026-12-24-running-a-realm.md`).

1. **Build:** `cargo build --release -p server`. Take `target/release/server` and the `content/` folder. Every player needs a
   client built from the same version, with the same maps.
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
5. **Back up** `realm.db` with `sqlite3 realm.db ".backup copy.db"`; copying the file while the server runs can miss the newest saves.

Chat: `/help` lists the commands. To try it alone, on one machine and without a certificate: `server --online --port 43600`, then
join `127.0.0.1` with two clients.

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
