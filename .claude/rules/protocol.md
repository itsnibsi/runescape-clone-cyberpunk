---
paths:
  - "shared/src/protocol/**"
---
# Wire protocol

Read `docs/tech/protocol.md` first. This is a risky change: plan it, test it, review the diff.

- Bump `PROTOCOL_VERSION` with a change, so a mismatched client is refused at the handshake.
- postcard encodes enum variants by index: message enums are append-only. Never reorder or remove. To retire a
  message, keep its name and place, drop its fields and mark it "Retired in protocol N".
- `golden_bytes` in `codec.rs` pins the encoding; update it only on purpose.
- Update `docs/tech/protocol.md` in the same commit.
- Messages are intents or sync data; the client never asserts game state.
