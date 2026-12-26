# 0043: Realm gate and region handover

2026-12-25. Status: accepted (separate region processes landed 2026-12-26). Plan: `docs/plans/2026-12-25-online-stage-5.md`.

## Context
One server process holds about 1000 players (ADR 0036, `performance.md`). Stage 5 needs one realm across several region
processes with no visible seam inside one. ADR 0038 requires a name claim owner outside any one region process.

## Decision
- A **gate** process owns auth, the name claim (`OnlineSet`), the login queue, realm metrics, and the public connection.
- **Region** processes own world ticks for a fixed set of map squares (`content/regions.toml`).
- The gate proxies the client connection to the player's active region over an internal length-prefixed channel
  (`server/src/realm/`, versioned). The client keeps one connection to the gate.
- A border crossing is a handover: source region freezes the player, sends a snapshot + session token to target via gate,
  target spawns the player, gate retargets the proxy. Idempotent token prevents dupes. Step 4 skeleton: movement emits
  a `HandoverOffer` (token, target region, profile) over the ordered channel; gate forwards/retargets and commits the
  source; the crossing tile lands in the target region.
- Saves are routed through the gate to one realm store; a claim is released only after the save ack (ADR 0038 invariant). Step 3 skeleton: regions use a forwarding `PersistHandle` that emits `Save`/`Record` realm messages; the gate applies them to its persist actor and releases the name claim on `ClaimRelease` (sent by the region after the final save was forwarded on the same ordered channel).
- Cross-region whisper/party/world/who/ignore are routed by the gate; local say/combat/items remain region-local.
- A region runs as its own `region` process (`server/src/bin/region.rs`): `server --realm` is the gate and spawns one
  child per region beside its own binary, reads the child's `LISTENING <addr>` line, and shares a fresh token for the
  start (sent in the realm `Hello`, checked before the gate connects its books; a bad token fails the gate start). The
  internal channel stays on loopback; a region process exits when its gate connection drops, so killing the gate does
  not leave regions ticking orphaned (their unsent saves are then simply lost, as with any hard kill). The runner
  respawns a dead region at the same reserved loopback address and the gate redials it, dropping that region's
  sessions with `Disconnect(ServerShutdown)` so they can sign in again onto the last save the gate received (unsent
  tail is lost, as with any hard kill). In-process regions remain only as a test/bench mode (`RealmConfig::separate_processes`).

## Consequences
- Single-process mode (`--dev` / local) remains the default and unchanged.
- Internal channel is loopback-only, today guarded by the shared per-start token (TLS on non-loopback, like public, if
  regions ever leave the machine; a non-loopback region bind refuses to start without a token).
- Global Exchange and cross-region combat are deferred.

## Revisit if
- Proxying all traffic through the gate becomes a bandwidth bottleneck (then move to client retarget with a signed token).
- Regions need dynamic rebalancing.
