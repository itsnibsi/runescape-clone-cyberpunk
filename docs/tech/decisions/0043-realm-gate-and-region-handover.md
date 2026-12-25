# 0043: Realm gate and region handover

2026-12-25. Status: proposed. Plan: `docs/plans/2026-12-25-online-stage-5.md`.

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

## Consequences
- Single-process mode (`--dev` / local) remains the default and unchanged.
- Internal channel is trusted only with a shared realm token (TLS on non-loopback, like public).
- Global Exchange and cross-region combat are deferred.

## Revisit if
- Proxying all traffic through the gate becomes a bandwidth bottleneck (then move to client retarget with a signed token).
- Regions need dynamic rebalancing.
