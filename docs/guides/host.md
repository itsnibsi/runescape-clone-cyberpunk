# Hosting a server others can join

For friends, not the public yet: there is no way to remove a person from a server (`docs/plans/2026-12-24-online.md`, stage 3).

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
5. **Back up:** the server does it itself (below).

Chat: `/help` lists the commands. To try it alone, on one machine and without a certificate: `server --online --port 43600`, then
join `127.0.0.1` with two clients.

## Backups
An online server copies its database into a `backups` folder beside it every hour and when it stops cleanly (ctrl-c),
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
| `people_online` | characters in the world |
| `login_queue` | people waiting to be let in (0 until a full server queues) |
| `ticks_total`, `ticks_over_budget_total` | ticks run; those over 50 ms |
| `tick_average_seconds`, `tick_worst_seconds` | over the last whole minute of ticks; absent in the first |
| `unwritten_saves` | characters with a save not yet in the database; should stay near 0 |
| `sent_bytes_total`, `received_bytes_total` | game messages, not counting TLS |
| `seconds_since_backup`, `backup_failures_total` | age of the last good backup (absent before the first) |

Worth watching: a `seconds_since_backup` over two hours, `unwritten_saves` that keeps growing, and ticks over budget.
