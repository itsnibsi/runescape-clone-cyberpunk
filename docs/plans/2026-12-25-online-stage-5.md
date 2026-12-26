---
status: in-progress
milestone: m3
depends: [2026-12-24-online]
updated: 2026-12-25
---

# Online stage 5: regions in their own processes

Goal: one realm, several region processes, players cross borders without a new login. Done when: 3000 bots spread over a realm, p99 tick under 50 ms (`performance.md` method). Plan: `2026-12-24-online.md` stage 5. Sequence note: STATUS sequences this after editor/UI plans, implants, Tower Clinic; this plan is written now at the user's request.

## Choices (documented, not asked)
- **Region = a fixed rectangle of map squares** in `content/regions.toml` (static; no rebalancing). Each region process owns its squares' World/tick. Borders are whole-square edges; no split square.
- **A gate process** owns auth, the name claim (answers ADR 0038), the login queue, realm metrics, and routes each connection to its region. Regions never accept players directly from the public internet.
- **Handover = snapshot + connection retarget.** On a border step the source region freezes the player, ships a character snapshot + session token to the target over an internal authenticated channel, target spawns the player, gate retargets the live socket. Client keeps the same connection to the gate; gate proxies to the active region. (Option A, recommended: gate-proxied connection, simplest client/no reconnect. Option B: client reconnects to target region - rejected, exposes topology and breaks on NAT.)
- **Cross-region social** (whisper/party/world/who/ignore) routed through the gate; local say/combat/items stay region-local. Exchange stays on its home region in stage 5 (global market is a later stage-6/economy problem).
- **Persistence** remains one realm store (SQLite now) owned by the gate; regions send save snapshots to it over the internal channel (extends the existing persistence-actor shape). Risky.
- **Internal channel**: TCP + TLS with a shared realm token, length-prefixed frames, a small versioned message set (separate from client protocol). Risky.

## Steps (each = one commit; risky marked)
1. **Region map + config (no behaviour change).** Add `content/regions.toml` + `shared/src/regions.rs` (square->region lookup, border detection). Validate in `content-check` (coverage, no overlaps, borders touch). Docs: `docs/design/maps.md`, `system-map.md`, `content/ids.lock` if needed. Tests: unit tests for lookup/border; `content-check` pass.
2. **Internal realm protocol + gate skeleton.** New `shared` (or `server::realm`) message types for hello/claim/route/handover/save; gate process that owns `OnlineSet`/auth/queue and forwards client frames to a single region (parity with today). Risky (protocol). Docs: `docs/tech/protocol.md`, new ADR 0043. Tests: integration test gate+one-region login/move/logout over loopback.
3. **Save routing through the gate.** Regions emit save snapshots to gate; gate writes via existing persist actor; claim release only after ack (keeps ADR 0038 invariant). Risky (saves). Docs: `persistence.md`, ADR 0043. Tests: persist test + crash test (kill region mid-handover, no item/XP loss).
4. **Border handover.** Detect border crossing in movement; freeze+handoff+spawn+retarget; idempotent token so a retry doesn't dupe. Risky (saves/items/position). Docs: `protocol.md`, `maps.md`. Tests: integration test walks a bot across a border (position, inventory, vars preserved); crash-during-handover test.
5. **Cross-region social routing.** Gate routes whisper/party/world/who/ignore to the right region(s); party membership is realm-global. Docs: `system-map.md`. Tests: two bots on different regions whisper/party.
6. **Bot load + realm runner.** `bench_tick`/load harness that spawns N region processes + gate and spreads 3000 bots; measure p99. Docs: `performance.md`. Tests: the bench run (not CI-gating, but recorded); confirm single-region path unchanged.

## Rejected / later
- Dynamic rebalancing / seamless same-square split (needs spatial ownership). 
- Cross-region combat/aggro and global Exchange (needs distributed transactions or a home-region authority).
- Client reconnect-on-handover.

## Docs updated per step
`system-map.md`, `protocol.md`, `persistence.md`, `performance.md`, `docs/tech/decisions/0043-*.md`, `docs/guides/host.md` (realm run).

## Log
- 2026-12-25: step 1 done - `content/regions.toml` (west/mid/east split by x), `shared/src/regions.rs` (lookup/borders/coverage validation), schema + `content-check` validation; no behaviour change.
- 2026-12-25: step 2 done (skeleton) - `server/src/realm/{proto,wire,gate,region}.rs`: internal framed channel + gate (owns OnlineSet/auth/profile load, proxies client frames) + region bridge (admits into tick, forwards server frames). Integration test `server/tests/realm_gate.rs` passes (login/move/logout over loopback). Not wired into CLI/main; take-over/queue/linger/TLS/metrics parity still to fold in as steps 3-5 land.
- 2026-12-25: step 3 done (skeleton) - save routing through gate: region gets a forwarding `PersistHandle` (saves/records forwarded as realm messages), gate applies them to its real persist actor; claim is released only after region sends `ClaimRelease` following the forwarded final save (same ordered channel, so save is queued before release, ADR 0038 invariant). `server/tests/realm_gate.rs` covers save routed + claim released, and region-kill after logout does not lose the save. Audit reason strings are not preserved across the wire yet (`unknown` on forwarded audit lines). Not wired into CLI/main.
- 2026-12-25: step 4 done (skeleton) - border handover: movement detects a region crossing, freezes the player on the source side (belt-and-suspenders save queued), emits a `HandoverOffer` with an idempotent token and JSON profile; gate retargets the session to the target region and commits the source. `server/tests/realm_gate.rs` covers cross-border walk (position preserved into target region) and crash-during-handover (save not lost). Not wired into CLI/main.
- 2026-12-25: step 5 done (skeleton) - cross-region social routing at gate: gate tracks name->session/region, relays cross-region whispers directly, and broadcasts `/` and `!` Say commands to all regions (owning region executes). `server/tests/realm_gate.rs` covers cross-region whisper. Party membership is not yet realm-global (world-owned); cross-region party remains follow-up. Not wired into CLI/main.
- 2026-12-25: step 6 done (skeleton) - `server/src/realm/runner.rs` starts a realm (gate + one in-process region bridge/tick runner per `content/regions.toml` region, shared in-memory store); `server/src/bin/bench_realm.rs` splits bots across regions and measures per-region p99 (same load model as `bench_tick`) and has `--smoke` to boot/stop the gate+regions. Debug smoke (3 regions, 50 players/30 NPCs each, 30 ticks) started cleanly, p99 ~6.7-6.9 ms (debug, not budget-comparable); single-region `bench_tick` path confirmed unchanged. 3000-bot release p99 still to record on target hardware.
- 2026-12-25: minimal CLI wiring - `server --realm` starts the in-process realm (local only; no --online/--tls/takeover/linger/queue parity yet). Uses configured --db/--port/--bind/--dev. `--metrics` allowed for realm. Gate chat routing narrowed to world-chat broadcast only (`/world`, `/g`, `!`); party/invite commands no longer broadcast to every region (safer, but party still not realm-global).
- 2026-12-26: realm party follow-up - gate owns realm-global party state (invite/accept/decline/leave/kick/list/party chat) and intercepts party commands; cross-region invite/chat works. Added internal \RealmMsg::PartySync\ so regions mirror local members for loot/credit. Handover now resyncs party mirrors after retarget (gate -> both regions). Same-region-only parties still handled by local world when no gate party is involved.
- 2026-12-26: gate parity slice - gate accepts TLS (optional) and is generic over client streams; realm runner/main now wire `--online`, access limits, TLS certs and DB lock for `--realm`. Takeover/linger/queue still missing because gate drops session/name mapping on disconnect (no reconnect resume path).
- 2026-12-26: takeover/linger/queue parity - the gate keeps its session/name/claim/party mappings through a dropped line until the region tick reports the character actually gone (`ForwardMsg::Gone`, queued after its final save on the same forwarding channel; the bridge's `ClaimRelease` then forgets the session at the gate). An owner sign-in that finds the name claimed asks the holding region to take the character over (`RealmMsg::TakeOver`, session/claim/party remapped at the gate, old client told `Disconnect(TakenOver)`), retrying until `load_timeout` as `net::enter` does; a full realm queues through `OnlineSet::wait` with `Queued`/`Pong` answered while waiting, and the accept ticket, `may_try`/`forgive` and `Pace` are wired at the gate. Tests: live-connection takeover, reconnect during linger resuming the same player id, queue place then admitted on leave (`server/tests/realm_gate.rs`). Remaining for stage 5: record the 3000-bot release p99 on target hardware.
