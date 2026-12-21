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
3. Client sends `Login { name }`; the server answers `LoginReply::Accepted { fingerprint }` (a client whose maps give another fingerprint leaves; then `Welcome` arrives through the tick) or
   `LoginReply::Rejected(reason)` and closes the connection. `Ping` is answered at any point of the handshake. A `WalkTo`
   or anything else before `Login`, and a `Login` or `Hello` after it, is a protocol error. Login must arrive within the
   same 5 s window as the hello.
Nothing else is accepted before an accepted hello: a non-`Hello` first message gets `Disconnect { ProtocolError }` and
the socket is closed. A valid `Hello` must arrive within 5 s of connecting. After the handshake a second `Hello`, an
undecodable frame or an oversize length prefix is a protocol error: `Disconnect { ProtocolError }` (best effort), then
close.

`Ping` is answered with `Pong` by the connection task, not the tick thread. Everything else goes to the tick as an
intent. The server drops a connection whose outbound queue is full or whose write stalls for 10 s.

## Version history
- 13: client adds `Deposit { slot, amount }` (index 15), `DepositWorn { slot }`, `DepositAll { worn }`,
  `Withdraw { slot, item, amount }`, `BankMove { from, to, item }`, `BankClose` and `BankEquip { slot, item }` (21); `u32::MAX` is all, and `item` is
  what the client saw in the slot. Server adds `BankOpened { items }` (15), `Bank { items }` and `BankClosed` (17).

### Protocol 34 (departure notice)
Server adds `Departing { to, ticks }` (after `DialogueChoices`): the recipient will be moved to `to` in `ticks` ticks (a jump:
`::jump` on a dev server; later the clinic return, metros). `Teleported` follows when it happens. `ticks == 0` calls the jump
off (`to` is then where they stand); walking or any order, or a ride, calls it off. A second `Departing` replaces the first.
The client uses the wait to build the place (`MapView.prepare`) and to play the departure.

### Protocol 33 (stops found on foot)
`Departures` is now `{ name, x, y, stops: [Stop { object, name, distance, x, y, known }] }`: `name`, `x` and `y` are this
board's own, and each stop carries its board's tile (for the client's map) and `known`, whether the character has walked
to it. Unknown stops are still listed (reachable ones only) so the map shows where to go, but `Ride` to one is refused
with a game message. The server finds a stop when a player on foot (not riding) stands within 4 tiles of its board.

### Protocol 32 (hit kinds, locked options)
Server adds `HitKinded { attacker, target, damage, kind }` and `DialogueChoices { speaker, seq, options: [DialogueOption
{ text, locked }] }`, and sends them instead of `Hit` and `DialogueOptions`, which stay in the enum unused (indexes are
fixed). `HitKind` is `Hit`, `Miss` (damage 0), `Guarded` (a guard took something off a blow), `Sure` (an ability's sure
hit) and `OverTime` (bleeding: damage with no swing); append-only. `locked` is the reason an option cannot be chosen:
the server ignores a `DialogueChoose` for it, so the client greying it out is only a courtesy. Option numbers do not
change when others are locked.

### Protocol 31 (Line trams)
Client adds `Ride { stop }` (the content id of the departures board to ride to; the rider must stand within 4 tiles of
a board). Server adds `Departures { stops: [Stop { object, name, distance }] }` (the answer to the board's *Departures*
option: only stops with an unbroken track from here) and `RideStarted { entity, at, ahead, to, steps }` (a tram has been
called to the rail tile `at`, heading for `ahead`, for a ride of `steps` tiles to the stop called `to`; sent to the
rider and everyone who sees them just before `Riding { on: true }`). `Riding { entity, on }` is protocol 29's. The tram
pulls in for `RIDE_BOARD_TICKS`, then every tile takes `RIDE_STEP_TICKS` but the first and last `RIDE_EASE_TILES`
(`ride_step_ticks`), the doors stay open `RIDE_ALIGHT_TICKS`, and every order from a rider is refused with a game
message until they are out. Protocol 30 had removed the handcar's `GetOff` and never shipped the cargo bed.
### Protocol 28 (Ranged)
Server adds `Shot { attacker, target }` (the last message in the list), before the `Hit` of every shot, to those who see
either. `Stats { xp }` has one more entry, Ranged, at the end.

### Protocol 27 (implants)
Client adds `UseCell { slot }`: use up the charge cell in that inventory slot. Server adds, to the player alone,
`Implants { items }` (fitted implants by implant slot, when they change and on joining with any) and
`Charge { percent }` (on joining, then each change). An implant's ability is used with `UseAbility`.

### Protocol 26 (abilities)
Client adds `UseAbility { ability }` (content id): use it at once or as soon as it can be. Server adds, to the player
alone, `Adrenaline { percent }` (0 on joining, then each change), `Cooldowns { global, abilities }` (ticks left, when a
wait starts; the client counts down), `AbilityQueued { next, armed }` (what is waiting, each or `None`) and
`AbilityRefused { ability, why }`; and to those who can see the creature, `Effect { entity, effect, ticks }`
(`Bleeding`, `Stunned`, `Guarding`).

### Protocol 25 (recovery cache)
Client adds `RecoverCache { run }`: walk to your own cache and take what fits. Server adds `RecoveryCache { cache }`,
sent to its owner only, after joining and whenever its contents change: `None`, or the tile, how much of each item and
`ticks_left`, which the client counts down itself.

### Protocol 24 (combat style)
Client adds `SetCombatStyle { style }`: 0 Attack, 1 Strength, 2 Defence, 3 Controlled (all three, shared; added later
with no change on the wire) (`combat::STYLES`), what the player's hits train from then on. The server ignores any other number, keeps the choice in `var.combat_style` and so sends it back as a
synced var.

### Protocol 23 (synced vars)
Server adds `Vars { values }` (34): `(content id, value)` for the recipient's variables marked `sync = true` in
the `[var.*]` tables (`data/core/vars.toml`, or the quest's own file in `data/quests/`), all of them after joining and then each as it changes. The client uses them to show where a quest
wants it next; it never sets one.

### Protocol 22 (levels)
`TileCoord.plane` is now a signed `i16` (a postcard zigzag varint) instead of a `u8`: 0 is the ground, upper floors count
up and below ground counts down, with no cap. Level 0 encodes as the same single byte as before. `Teleported { at }`
may now move the player to another level; nothing on another level is ever sent.

### Protocol 21 (combat)
Client adds `Eat { slot }` (30). Server adds `Health { entity, current, max }` (32), sent to the creature itself (if a
player) and to everyone who sees it when its health changes, and `Hit { attacker, target, damage }` (33; protocol 32 sends `HitKinded` instead) for every swing
that is rolled (damage 0 is a miss), sent to those who see either side. Fighting is begun with the existing
`InteractNpc` and an NPC's `Attack` option; a client never states damage or health.

### Protocol 20 (teleport)
Server adds `Teleported { at }` (31), sent to a player moved by the `::tele` dev command: the client stands there at once,
no walking. Onlookers are told nothing new: they see the player leave and, a tick later, come into view at the new tile.

### Protocol 19 (facing)
Server adds `Facing { entity, at }` (30): sent to the actor and to everyone who sees them (or an NPC) when an action is
answered, never when the target cannot be reached. `at` is the nearest tile of the target's footprint; an NPC acted on
is told to face the player's tile.

### Protocol 18 (making)
Client adds `Make { recipe, amount }` (28; `u32::MAX` is as many as possible, ignored unless that recipe's station window
is open) and `MakeClose` (29). Server adds `MakeOpened { station }` (28; the station's object id) and `MakeClosed` (29).

### Protocol 17 (skills)
Server adds `Stats { xp }` (every stat's XP, by stat number (`StatId::index`); after joining when there is any, and on change),
`XpGained { skill, amount }` and `Working { entity, at }` (to the worker and those who see them: on change, and when
someone already working comes into view; `at` is `None` once they stop).

### Protocol 16 (conversations)
Client adds `DialogueContinue { seq }` (index 25), `DialogueChoose { seq, option }` (`option` from 0) and
`DialogueClose` (27). Server adds `DialogueSay { speaker, seq, text }` (22), `DialogueOptions { speaker, seq, options }`
and `DialogueClosed` (24). `seq` numbers what was shown; an answer carrying another number is ignored. `speaker` is the
NPC's entity id. Walking or acting ends a conversation and the server says so.

### Protocol 15 (dev view)
Server adds `DevStats { tick_avg_us, tick_max_us }` (index 21): how long the last 10 ticks took, once a second, sent by
the tick runner and only on a server started with `--dev`. The client also sends the existing `Ping` once a second while
its dev view is open.

### Protocol 14 (shops)
Client adds `Buy { slot, item, amount }` (22), `Sell { slot, item, amount }` and `ShopClose` (24); `u32::MAX` is all, and
`item` is what the client saw in the slot. Server adds `ShopOpened { shop, items }` (18), `Shop { items }` and
`ShopClosed` (20); a line the shop keeps but has none of is sent with a count of 0.
- 12: client adds `Equip { slot }` (index 13) and `Unequip { slot }` (14, a gear slot). Server adds `Equipment { items }`
  (index 13, your own, on joining and on change) and `Appearance { entity, worn }` (14): the item ids that show on a
  player you can see, after they come into view wearing something and on change.
- 11: client adds `MoveItem { from, to }` (index 9), `DropItem { slot }`, `PickUp { ground, run }` and
  `UseItem { slot, on, run }` (12); `on` is another slot, an NPC, an object or a ground item. Server adds
  `Inventory { items }` (index 11, all filled slots, on joining and on change) and `GroundItems { added, removed }`
  (12, per recipient). Ground ids are their own space, apart from entities.
- 10: client adds `Say { text }` (index 8) and server adds `Chat { speaker, name, text }` (index 10). `shared::chat`
  says what is accepted (one line, up to 300 characters); `Chat` goes to the speaker and to everyone who sees them.
- 9: client adds `SetLayout { layout }` (index 7) and server adds `Layout { layout }` (index 9): the interface layout,
  text the server stores and never reads (at most `MAX_LAYOUT_BYTES`, 8 KiB; a longer one is ignored). `Layout` follows
  `Welcome` when the character has one (ADR 0011).
- 8: `Overhead` removed again: nobody speaks unprompted, and a `GameMessage` with a `speaker` is shown over their head.
- 7: server adds `Overhead { entity, text }`: something said aloud by an entity the recipient sees.
- 6: server ticks are 100 ms instead of 600 ms (`tick` fields count them), and each `EntityMove` carries the single tile
  just started, glided over 600 ms walking or 300 ms running.
- 5: client adds `SetRun { run }`: walk or run from the next movement step, keeping the current path and pending action.
  Appended, but the version moved so that an out-of-date server is refused at the handshake.
- 4: `EntityState` has `kind` (`Player { name }` or `Npc { npc }`, the content id) instead of `name`; NPCs and players
  share one entity id space. Client adds `InteractNpc { entity, option, run }` and
  `InteractObject { object, x, y, option, run }`; server adds `GameMessage { text, speaker }` and `RunEnergy { energy }`
  (own energy, 0 to 10000, after joining and on change). The fingerprint also covers NPC definitions.
- 3: `LoginReply::Accepted` carries the map fingerprint.

## Versioning rules
- postcard encodes enum variants by **index**, so every message enum is **append-only**: new variants go last;
  never reorder, remove or change a field's type.
- Bump `PROTOCOL_VERSION` with every change, appends included, so an out-of-date peer is refused at the handshake.
- Anything that cannot follow the append-only rule bumps it too. Clients with another version are refused.
- `golden_bytes` in `codec.rs` pins the encoding; if it fails, either undo the accidental change or bump the
  version and update the bytes deliberately.

## Messages (skeleton)
Client: `Hello`, `Ping { nonce }`, `WalkTo { x, y, run }`. Server: `HelloReply`, `Pong { nonce }`,
`Disconnect { reason }`, `Welcome { player_id, tick, position }` (once, after an accepted hello), `Sync { tick, moves }`
(per-tick movement delta; `EntityMove { id, steps, run }` lists the tiles stepped, last = new position (one since protocol 6); only sent
when something moved). `Visibility { tick, entered: [EntityState { id, position }], left: [id] }` lists entities that entered or left the
recipient's view (radius `INTEREST_RADIUS` = 40 tiles, dropped beyond 42); it precedes the tick's `Sync` and is only sent when
non-empty. `Sync` is per recipient: it carries only movers the recipient sees, plus its own move. `Welcome`, `Sync` and
`Visibility` were appended to `ServerMessage` without a version bump. Messages are intents or sync data; the client never asserts game state.

### Protocol 2 (login and names)
`PROTOCOL_VERSION` is 2. `ClientMessage::Login { name }` (index 3) follows an accepted `Hello`; the server answers
`ServerMessage::LoginReply(Accepted | Rejected(InvalidName | AlreadyLoggedIn | DataUnreadable | ServerBusy))` (index 6).
`EntityState` gained `name`, which is why this is a version bump and not an append. Names follow `shared::names`:
3-16 characters of ASCII letters, digits, space, underscore and hyphen, at least one letter; `canonical_key` (lowercase,
no spaces, underscores or hyphens) decides uniqueness. The server validates the name, refuses a character that is already online
(`AlreadyLoggedIn`), loads it through the persistence actor and refuses an unreadable save (`DataUnreadable`) without
touching it. A fresh logout followed by an immediate login can briefly see `AlreadyLoggedIn`: the claim is released only
after the tick thread has handed the final save to persistence, so a client may retry.

## Intended
From the project brief: what the game is meant to be. The rest of this file describes what exists.

### Networking
- Desktop transport: TCP with length-prefixed binary frames, keeping QUIC as a possible upgrade behind a
  transport trait.
- Message schema lives in `shared::protocol` and is serialized with a compact binary format (pick one, e.g.
  `postcard` or `bincode`, and document why). Version the protocol and reject mismatched clients cleanly.
- Per-tick delta sync: player/NPC movement steps, appearance changes, hitsplats, animations, graphics,
  overhead text, and inventory/stat/var updates.
