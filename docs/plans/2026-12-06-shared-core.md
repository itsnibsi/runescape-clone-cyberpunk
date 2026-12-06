# Plan: Shared core (M1 step 2)

Status: **approved 2026-12-06**

## Goal
The pure, deterministic, IO-free logic that server and client-ext both need, fully unit-tested before anything
builds on it: XP/level math, tile coordinates and collision flags, RS-semantics pathfinding, and the protocol
skeleton (postcard 1.x, versioned handshake, length-prefixed framing). All in the `shared` crate. No tokio, no
sockets, no Godot.

## Spec
CLAUDE.md §2 (World representation, Networking), §5.2 (XP curve), §11 (process). ADRs 0001 (tile size, planes)
and 0002 (postcard 1.x).

## Global constraints
- `shared` stays dependency-light and sync: `serde`, `postcard` 1.x, `thiserror`. Dev-only: `rand` (seeded).
  Exact versions are verified with `cargo search` / crates.io when added, then written to `docs/tech/versions.md`.
- Tick = 600 ms; walk = 1 tile/tick, run = 2 tiles/tick; 64×64 map squares, 8×8 chunks, 4 planes (existing
  constants in `shared/src/constants.rs`).
- Deterministic: no `HashMap` iteration order in results, no wall-clock, no global RNG.
- Display name "Rustbloom" appears only in `branding.rs`.

## File structure
```
shared/src/
  xp.rs            level <-> XP math
  coords.rs        TileCoord, Direction, chunk/map-square helpers
  collision.rs     CollisionFlags (bitflags as u32), CollisionMap (sparse, per map square), step legality
  pathfinding.rs   BFS, nearest-reachable fallback, walk/run stepping
  protocol/
    mod.rs         PROTOCOL_VERSION, ClientMessage, ServerMessage
    handshake.rs   Hello / HelloReply
    codec.rs       encode/decode + length-prefixed frame buffer
```

## Tasks (each: failing tests first, run to see them fail, implement, run, commit)

### Task 1: XP and levels (`xp.rs`)
- API: `xp_for_level(level: u8) -> u32`, `level_for_xp(xp: u32) -> u8`, consts `MAX_LEVEL = 99`,
  `MAX_XP = 200_000_000`.
- Formula: `floor(sum_{x=1}^{L-1} floor(x + 300·2^(x/7)) / 4)`. Use a computed table built once with integer-safe
  floats, validated by the known values below.
- Tests: level 1 = 0; 2 = 83; 10 = 1_154; 50 = 101_333; 92 = 6_517_253 (the RS "half way to 99" point); 99 =
  13_034_431. `level_for_xp` is the inverse at every boundary (`xp_for_level(l)` → `l`, `xp_for_level(l)-1` →
  `l-1`); XP above 13_034_431 stays level 99; XP above `MAX_XP` is clamped by a `clamp_xp` helper. Property:
  monotonic over all levels.
- Commit: `feat(shared): classic xp curve and level lookup`

### Task 2: Coordinates (`coords.rs`)
- `TileCoord { x: i32, y: i32, plane: u8 }` (serde), `Direction` (8 compass dirs with `delta() -> (i32, i32)`),
  `map_square(self) -> (i32, i32)`, `chunk(self) -> (i32, i32)`, `local(self) -> (u8, u8)` (0..63).
- Tests: negative coordinates floor correctly (`x = -1` is square -1, local 63); chunk of local (8,0) is 1;
  `Direction::delta` for all 8; `TileCoord::offset(dir)`.
- Commit: `feat(shared): tile coordinates and direction helpers`

### Task 3: Collision (`collision.rs`)
- `CollisionFlags(u32)` bit set: `BLOCKED`, `WALL_N/E/S/W` (wall on that edge of the tile), `WALL_NE/SE/SW/NW`
  (corner walls, block diagonal movement), `BLOCK_PROJECTILE`, `WATER`. `CollisionMap` stores one
  `Box<[CollisionFlags; 64*64]>` per (map square, plane), created lazily; **unloaded squares count as BLOCKED**.
  API: `get(TileCoord) -> CollisionFlags`, `set/add/remove`, `can_step(from: TileCoord, dir: Direction) -> bool`.
- RS semantics for `can_step`: destination not `BLOCKED`/`WATER`; leaving a tile through a wall on that edge is
  blocked, entering through the destination's opposite edge wall is blocked; a **diagonal step needs both
  orthogonal neighbours open and the corner walls clear** (no cutting corners).
- Tests: open field steps in all 8 dirs; each single wall blocks only its edge, from both sides; diagonal blocked
  by either orthogonal blocker; diagonal blocked by corner wall; crossing a map-square boundary; unloaded square
  blocks; planes are independent.
- Commit: `feat(shared): collision flags and step legality`

### Task 4: Pathfinding (`pathfinding.rs`)
- API: `find_path(map: &CollisionMap, from: TileCoord, to: TileCoord) -> PathResult` where
  `PathResult { steps: Vec<TileCoord>, reached: bool }` (`steps` excludes `from`). Plus
  `advance(path: &[TileCoord], run: bool) -> usize` (tiles consumed this tick: 1 walking, 2 running, capped at
  remaining) and `run_step_positions` so the server can know the intermediate tile of a 2-tile run.
- Algorithm: **BFS** (not A*; it matches RS and is cheap on a 128×128 search window). Neighbour order is fixed
  (W, E, S, N, then diagonals) so results are deterministic. Search window 128×128 centred on `from`; target
  outside the window is treated as blocked.
- Blocked/unreachable target: return the path to the explored tile with the **smallest Euclidean-squared distance
  to the target**, ties broken by the shortest path, then by fixed tile order; `reached = false`. If that is
  `from` itself, `steps` is empty.
- Tests (tick-stepped): straight line; around a wall; no corner cutting; target on a blocked tile reaches the
  adjacent tile nearest it; target in an enclosed pocket walks to the closest reachable tile; target on another
  plane or outside the window gives `reached = false`; run consumes 2 tiles/tick, odd-length path ends with a
  1-tile tick; tick count for a 9-tile path is 9 walking and 5 running. **Seeded property test**
  (`StdRng::seed_from_u64`): 200 random maps; every returned path is contiguous, every step passes `can_step`,
  and the path is minimal in length (cross-checked against a reference flood fill).
- Commit: `feat(shared): bfs pathfinding with nearest-reachable fallback`

### Task 5: Protocol skeleton (`protocol/`)
- `pub const PROTOCOL_VERSION: u16 = 1`. `Hello { protocol_version: u16, client_name: String }`,
  `HelloReply { Accepted { server_version: u16 } | VersionMismatch { server_version: u16 } }`.
- `ClientMessage { Hello(Hello), Ping { nonce: u32 }, WalkTo { x: i32, y: i32, run: bool } }`,
  `ServerMessage { HelloReply(HelloReply), Pong { nonce: u32 }, Disconnect { reason: DisconnectReason } }`.
  Intents only, never state (§2 server rules). **Enums are append-only** because postcard encodes variants by
  index; documented in the module.
- `codec`: `encode<T: Serialize>(&T) -> Result<Vec<u8>, CodecError>`, `decode<T: DeserializeOwned>(&[u8])`, and
  `FrameBuffer` (`push(&[u8])`, `next_frame() -> Result<Option<Vec<u8>>, CodecError>`). Frame = `u32` little-endian
  length + payload; `MAX_FRAME_BYTES = 64 * 1024`, oversize rejected **before** allocating.
- Tests: round trip of every variant; **golden bytes** for `Hello` and `Ping` (guards accidental wire changes);
  a frame split across several `push` calls and several frames in one `push`; oversize length prefix errors;
  truncated and garbage payload return `CodecError`, never panic; a version-mismatch exchange
  (`PROTOCOL_VERSION + 1` hello → `VersionMismatch`) via a small pure `negotiate(&Hello) -> HelloReply`.
- Commit: `feat(shared): protocol skeleton with versioned handshake and framing`

### Task 6: Docs and housekeeping
- `docs/tech/protocol.md` (wire format, framing, versioning rule, append-only rule),
  `docs/design/pathfinding.md` short note, update `docs/tech/versions.md` and CLAUDE.md §12.
- CI: bump `actions/checkout` to the newest major (verified on the actions releases page; v4 uses Node 20), and
  check `Swatinem/rust-cache` and `dtolnay/rust-toolchain` for the same warning.
- CI: add a Godot headless smoke job: Linux on every PR, all three OSes on pushes to `main` (approved; the Rust
  matrix already runs on all three because the extension, vendored Luau and float math are per-platform): download Godot 4.7.2 Linux, `cargo build -p
  client-ext`, run `--headless --path client -- --quit-after-smoke`, assert `EXT_OK:` in the output. Pin the
  download by SHA-512 from the official release page.
- Commits: `docs: protocol and pathfinding notes`, `ci: bump checkout`, `ci: godot headless smoke test`

## Decisions I'll make (one-liners per §11.5)
- BFS, not A*, for movement (RS parity; deterministic; cheap at this scale).
- Entity size is 1×1 only for now; larger NPCs go to the backlog.
- Collision flags are a plain `u32` newtype with consts, no `bitflags` crate dependency.
- Wire enums are append-only; breaking changes bump `PROTOCOL_VERSION`.

## Out of scope
Run energy and weight, entity-vs-entity blocking, doors/dynamic collision, projectile line-of-sight, TCP
transport, auth. All come with the systems that need them.

## Open questions
1. Nearest-tile tie-break as above (distance, then path length). OK, or prefer RS's exact quirks?
2. A 128×128 search window: acceptable, or tune it later?
3. `MAX_FRAME_BYTES = 64 KiB` fine for now (chat and intents are tiny; larger bulk sync can raise it later)?
4. Should the Godot smoke job run on all three OSes, or Linux only as proposed?
