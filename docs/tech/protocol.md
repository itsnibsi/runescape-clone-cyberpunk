# Wire protocol

Code: `shared/src/protocol/`. The messages and their fields are documented on `ClientMessage` and `ServerMessage` in
`mod.rs`; this page holds only what spans several of them. Format: **postcard 1.x** (ADR 0002). Messages are intents
(client to server) and sync data (server to client); a client never asserts game state.

## Framing
`[u32 LE payload length][payload]`. A payload above `MAX_FRAME_BYTES` (64 KiB) is rejected as soon as the prefix is
read. `decode` also rejects trailing bytes. After a framing or decode error the stream is out of sync: close the
connection.

## TLS and limits (ADR 0036)
A server given a certificate speaks TLS 1.3 from the first byte, with the same frames inside. The client uses it for every
address but its own machine. Limits per address and per connection are `access::Limits`; someone sending too much is read more
slowly, not dropped. Too many connections from an address are closed before a word.

## Handshake and login (`server/src/net.rs`)
1. `Hello { protocol_version, client_name }`, within 5 s of connecting. The server answers `HelloReply::Accepted`, or
   `VersionMismatch` followed by `Disconnect`.
2. `Login { name }`, within a further 5 s, or `SignIn { name, password, create }` on a server started with `--online`; the
   other one is refused with `PasswordNeeded` or `NoAccounts`. Names follow `shared::names`; `canonical_key` decides uniqueness. The server
   answers `LoginReply::Accepted { fingerprint }` (a client whose maps give another fingerprint leaves), then `Welcome`
   through the tick, or `Rejected(reason)` and closes, or `Banned`. `AlreadyLoggedIn` can briefly follow a logout on a server without
   accounts: the name is released once the final save is handed to persistence, so a client may retry.
3. On a server with accounts: a full one answers `SignIn` with `Queued { place }`, again whenever the place changes, until `Accepted`;
   the client may only `Ping` or go meanwhile. Moderators do not wait. If the character is in the world already, the new connection goes on
   with it (same entity id) and the old one gets `Disconnect { TakenOver }`. Everything is told again, as after any login.
4. `Goodbye` says that leaving is meant. Without it the character stays 30 s for its player; in a fight it stays either way
   (`world/away.rs`). On a player's own server every end of the connection is a leave.

Any other message out of turn (before `Hello` or `Login`, or a second one after), an undecodable frame or an oversize
prefix gets `Disconnect { ProtocolError }` (best effort) and a close. `Ping` is answered with `Pong` by the connection
task, not the tick. A connection whose outbound queue is full or whose write stalls for 10 s is dropped.

## Behaviour that spans messages
- **Movement:** `Visibility` precedes the tick's `Sync`; who is seen is in `tick-order.md`. Each `EntityMove` carries the
  tile just started, which the client glides over 600 ms walking, 300 ms running (`Pace`).
- **Containers:** `u32::MAX` as an amount means all. Where a message names both a slot and an `item`, `item` is what the
  client saw there, because banks and shelves change. `ShopOpened` lists a kept but empty line with a count of 0.
- **Conversations:** `seq` numbers what was shown; an answer with another number is ignored, as is choosing a locked
  option. The server sends `DialogueChoices` (not `DialogueOptions`) and `HitKinded` (not `Hit`); the old variants stay
  because indexes are fixed.
- **Shots:** `Shot` precedes the `HitKinded` of the same shot.
- **Trams:** `RideStarted` (or `CartStarted`) goes to the rider and onlookers just before `Riding { on: true }`. Riding
  timings are in `shared::constants`. `Ride` to a stop not yet found on foot is refused.
- **Picked clean:** `Exhausted` lists placed objects by content id and anchor tile. All that are empty go to someone who joins, each
  change goes to everyone, near or far. The state is the world's and is not saved.
- **Wind-ups:** `WindUp { entity, at, ticks }` says a creature in view will strike that tile in `ticks`; `ticks == 0` calls it off. `WindUpWide` adds
  `reach`, the tiles each way it takes in; a `WindUp` of 0 calls that off too.
- **Retired messages** (abilities, charge, steering, parry and dodge; ADR 0041) keep their name and place in the enums without fields: indexes are fixed. Nobody
  sends them, and both sides ignore them.
- **Jumps:** `Departing { to, ticks }` announces a move, `Teleported` performs it, `ticks == 0` calls it off.
- **Layout:** the server stores `SetLayout` unread (at most `MAX_LAYOUT_BYTES`, ADR 0011) and sends it back after `Welcome`.

- **Trading:** `TradeRequest { entity }` asks another player, or answers their request (`/accept` does too). `Trade` is the
  whole state, sent to both after every change: each offer names its owner's inventory slots, `marked` the slots of theirs
  that changed after an acceptance. `TradeAccept { revision }` accepts the screen with that number and is ignored for any
  other, so nobody accepts what they have not been shown; both accepting moves `stage` from `Offer` to `Confirm`, and both
  accepting again swaps. `TradeOffer`/`TradeWithdraw` count only in `Offer`. `TradeClosed { done }` ends it either way.
- **The Exchange:** there is no intent to open it: a script does, from a clerk (`open_exchange()`), and `ExchangeOpened
  { slots, offers }` says so. `ExchangePlace`, `ExchangeCancel` and `ExchangeCollect` name an offer slot and are refused with
  a `GameMessage`; `Exchange { offers }` follows every change while the window is open, the other person's trade included,
  and `ExchangeClosed` when the server shuts it (walking off). The client sends `ExchangeClose` when it shuts it itself.
  `ExchangeAsk { item }` is answered by `ExchangePrices`. An offer's `items` and `scrip` are what waits to be collected.
- **Channels:** `Chat` carries everything typed, and a line starting with `/` is a command (`shared/src/social.rs`). `ChannelChat` is
  what the world, a party or a whisper says; `WhisperTo` is the echo to the one who sent it. Answers come as `Notice`s.
- **Keeping order** (only `--online`): there are no messages for the commands, which are lines in `Say` like the other `/` words.
  `world/orders.rs` checks the words and the asker's rank and queues an act; `desk.rs` reads the ranks again from the database,
  writes the sanction and its line of the log, and only then sends an order back as an input of the world. Answers are
  `GameMessage`s. Somebody put off gets `PutOff { text }`, a full sentence with the operator's words, then
  `Disconnect { PutOff }`; a client does not try again by itself. A ban written after a sign-in read the account's standing is
  still obeyed: the tick runner remembers it and refuses at the door of the world (`LoginReply::Accepted` may then be followed
  by `PutOff`), and the standing is read again after a wait in the queue.
- **Parcels:** everything the server has for a connection in one tick is written at once, still as separate frames.

## Internal realm channel (stage 5, separate)
Gate <-> region processes use a different, versioned length-prefixed JSON frame (`server/src/realm/proto.rs`, `wire.rs`,
`REALM_PROTO`). It carries admit/release, forwarded client/server frames, and (planned) save/handover messages. It is not
the client protocol: do not mix the two. Bump `REALM_PROTO` on breaking changes.

## Changing the protocol
- postcard encodes enum variants by **index**, so message enums are **append-only**: new variants go last; never reorder,
  remove or change a field's type.
- Bump `PROTOCOL_VERSION` with every change, appends included, so an out-of-date peer is refused at the handshake.
- `golden_bytes*` tests in `codec.rs` pin the encoding; if one fails, undo the accidental change or bump the version and
  update the bytes deliberately.
