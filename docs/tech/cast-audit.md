# Numeric cast audit (2026-12-21)

Closes the backlog item "Numeric casts audit". Result: **0 unchecked casts remain in `shared`, `server`, `tools` and `client-ext`**, and
five cast lints are `warn` in `[workspace.lints.clippy]` (CI denies warnings): `cast_possible_truncation`,
`cast_sign_loss`, `cast_possible_wrap`, `cast_lossless`, `cast_precision_loss`.

Method: `cargo clippy --workspace --exclude client-ext --all-targets -- -W <those five>`. Before: **156 warnings at
~140 sites** (the backlog said 67; the other lints and test code made up the difference). After: 0. Every fix keeps
behaviour for valid inputs; no save format, protocol or `PROTOCOL_VERSION` change.

How sites were resolved: `try_from`; saturating helpers in `shared::numeric` (`sat_u8`, `sat_u32`, `sat_u32_from_u64`,
`sat_u64`, `sat_i32`, `sat_i64`: clamp, never wrap); `From` for lossless widening; `cast_signed`/`cast_unsigned` for
intentional bit reinterpretation (state hash); `#[expect(..., reason)]` where the range is proven.

Verdict key: **safe** (proved by range), **hardened** (safe today, a latent wrap if an invariant changes: now checked),
**fixed** (real risk, changed and tested).

| Area | Sites | Verdict |
|---|---|---|
| `shared/xp.rs` table build (`f64`→`u64`, `u64`→`u32`) | 4 | safe (level ≤ 99, values < 2^24); one `#[expect]`, rest `try_from` |
| `shared/xp.rs` `level_for_xp`, `clamp_xp` | 3 | hardened: `try_from`; proptests (monotone, in 1..=99, clamp exact) |
| `shared/inventory.rs` `room_for`, `items()` slot `usize`→`u8` | 2 | hardened: slot > 255 is dropped, not wrapped (test: slot 261 no longer aliases 5); stack-add proptest: never above `MAX_STACK`, refused add changes nothing |
| `shared/combat.rs` hit chance `u64`→`u32` | 1 | safe (0..=1000), now clamped; proptest over all inputs |
| `shared/collision.rs` window maths (`i32`↔`usize`) | 6 | hardened: negative size is an empty window (was a huge `as usize` allocation); `FlagWindow::get` bounds-checked |
| `shared/coords.rs`, `map.rs` tile/square size, `local()` | 8 | safe (64 and 8 fit); new `MAP_SQUARE_SIZE`, `CHUNK_SIZE` constants; test `local()` at `i32::MIN/MAX` |
| `shared/pathfinding.rs` window index | 13 | hardened: untrusted coords already went through `i64`; index conversions now `try_from` |
| `shared/protocol/codec.rs` frame length prefix | 1 (+4 tests) | hardened: `try_from`, error instead of truncation (already capped at 64 KiB) |
| `shared/content/ids.rs` count | 1 | safe |
| `server` tick/audit timestamps (`u128`/`u64`→`u64`/`i64`) | 8 | safe (saturating helpers; audit `tick` and `unix_now` can no longer go negative) |
| `server` ticks per beat (`u64`→`u32`) | 6 | safe: `TICKS_PER_BEAT_U32` (test pins equal) |
| `server/world/combat.rs` damage roll, XP split, drop counts | 6 | hardened: roll bounded by `max_hit`, drop counts validated by content (`from 1, not falling`); now saturate; `parts` forced ≥ 1 |
| `server/world/items.rs` give-command free slots | 1 | safe (≤ 28) |
| `server/world/shop.rs` slot `usize`→`u8` | 2 | safe (`SHOP_SLOTS` ≤ 255) |
| `server/world/mod.rs` state digest (`as u64`/`as u32`) | 15 | safe: same bits via `cast_unsigned`/`u64::from`; digest values unchanged (scenarios still pass) |
| `server/world/npc.rs` RNG `between` | 2 | **fixed**: `between(0, u64::MAX)` divided by zero and `high < low` underflowed; now defined (test) |
| `server/world/player.rs` guest id `-(conn as i64)` | 1 | hardened: saturates, stays negative |
| `server/script/mod.rs` timer beats (`f64`→`u32`) | 3 | safe, now one helper `whole_beats` with NaN/inf/range checks; tests for NaN, 1e300, values that would wrap as `u32` |
| `server/script/request.rs` whole number `f64`→`i64` | 1 | safe (`abs < 1e15`), isolated behind a reasoned `#[expect]`; count test with values that wrap as `as u32` |
| `server/world/devplay.rs`, `tools/sim` `f64` conversions | 4 | safe (reports only) |
| test code (`*_tests.rs`, scenario, harness) | ~60 | safe: small literals/slot indices; per-file `#![expect]` with a reason, or `try_from` |
| `client-ext` (33 sites) | 33 | **fixed**: new `client-ext/src/numeric.rs`. Variant `i64`s use `From` (u32/i32/i16) or saturating `sat_i64`/`usize_i64` (u64/usize), never wrap; entity ids in `PackedInt32Array` clamp at `i32::MAX`. f32/f64 render maths goes through `tile_f32`, `count_f32`, `bytes_f64`, three `#[expect(cast_precision_loss)]` with reasons (tiles < 2^24 are exact). Test casts became `try_from`/`From`. Unit tests for every helper |

## Real bugs found
None that duplicates or deletes items or creates money; arithmetic on counts and prices was already checked
(`MAX_STACK = i32::MAX`, `checked_add`, `n * price` bounded by the purse). Defects fixed that could panic or accept bad
data from outside:
1. `Rng::between(0, u64::MAX)` → divide by zero; `between(5, 2)` → underflow.
2. A save's skill XP above `MAX_XP` was accepted on load (and by the dev-play loader); now clamped.
3. Migration 14 (`retire_handcar`) panicked on a non-object cargo entry; now refuses the save.
4. `CollisionMap::window` with a negative size cast to a giant `usize` allocation.

## indexing_slicing review (network, save and content indices only)
Audited all non-test sites in `server` and `shared`. Indices from the wire are bounds-checked before use
(`DialogueChoose` option `< count ≤ 5` before the shift; shop/bank slots through `.get`; frame length ≤ 64 KiB before
slicing). Remaining sites index fixed-size arrays by enum (`StatId::index`), map-local coordinates (`rem_euclid(64)`),
or maps keyed by ids just inserted. The lint stays off globally. Found and fixed: item 3 above (`stack["slot"] =` on
untrusted JSON). Shop stock arithmetic now uses `saturating_sub`.

## Open
- Coordinate arithmetic such as `TileCoord::offset` and `from.x - half` still assumes positions near the world, not
  `i32::MAX`; server-owned positions never get there, but nothing proves it.
