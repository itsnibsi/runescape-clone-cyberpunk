# Wire protocol

Code: `shared/src/protocol/`. Format: **postcard 1.x** (see ADR 0002).

## Framing
`[u32 LE payload length][payload]`. Payloads above `MAX_FRAME_BYTES` (64 KiB) are rejected as soon as the 4-byte
prefix is read, before anything is buffered. After a framing or decode error the stream is out of sync: close the
connection. `decode` also rejects trailing bytes after a message.

## Handshake
1. Client sends `ClientMessage::Hello { protocol_version, client_name }`.
2. Server answers `HelloReply::Accepted` or `HelloReply::VersionMismatch { server_version }` (via `negotiate`),
   followed by `Disconnect { VersionMismatch }` on a mismatch.
Nothing else is accepted before an accepted hello.

## Versioning rules
- postcard encodes enum variants by **index**, so every message enum is **append-only**: new variants go last;
  never reorder, remove or change a field's type.
- Anything that cannot follow that rule bumps `PROTOCOL_VERSION`. Clients with another version are refused.
- `golden_bytes` in `codec.rs` pins the encoding; if it fails, either undo the accidental change or bump the
  version and update the bytes deliberately.

## Messages (skeleton)
Client: `Hello`, `Ping { nonce }`, `WalkTo { x, y, run }`. Server: `HelloReply`, `Pong { nonce }`,
`Disconnect { reason }`, `Welcome { player_id, tick, position }` (once, after an accepted hello), `Sync { tick, moves }`
(per-tick movement delta; `EntityMove { id, steps, run }` lists the 1 or 2 tiles stepped, last = new position; only sent
when something moved). `Welcome` and `Sync` were appended to `ServerMessage` without a version bump. Messages are intents or sync data; the client never asserts game state.
