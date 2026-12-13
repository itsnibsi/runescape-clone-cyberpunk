# Hits by kind and locked dialogue options

Status: **approved and built 2026-12-13; to be judged in play, then moved to `done/`.** Closes the last two items of "Interface from the design books"
(`m2-roadmap.md`). Protocol change, so: tests first, `PROTOCOL_VERSION` 31 to 32, one review of the diff.

## 1. Hits by kind
Today `ServerMessage::Hit { attacker, target, damage }` says only a number; 0 means a miss. The client cannot tell a
guarded hit or poison from an ordinary one.

- **Kinds** (`shared`, `HitKind`): `Hit`, `Miss`, `Guarded` (a guard took part of it off), `Sure` (a sure hit from an
  ability), `Over time` (poison and the like). Final list is whatever `strike` and `hurt` and their callers truly
  distinguish; I will not invent kinds the server cannot tell apart.
- **Wire:** `Hit` is a message variant and cannot be retyped, so a new variant `HitKinded { attacker, target, damage,
  kind }` is appended and the server sends it instead of `Hit`. The old variant stays in the enum, unused, so the
  indexes hold.
- **Server:** `Event::Hit` gains a kind. `strike` knows miss, sure and landed; `hurt` knows whether the guard applied.
  Over-time damage is whatever calls `hurt` without `strike` (to be confirmed in the code).
- **Client:** `session/mod.rs` passes the kind on; the hitsplat takes colour and shape per kind (screen 05 of the book).
  Colour is never the only cue: each kind also has its own shape or glyph.

## 2. Locked dialogue options
Today an option the player cannot take is simply not offered, so they never learn that it exists.

- **Script:** an option may be a table: `{ text = "...", locked = "Needs Smithing 20" }` beside the plain strings.
  The script decides, using the calls it already has (`level`, `var`, `has`). Nothing new for the sandbox.
- **Wire:** appended variant `DialogueChoices { speaker, seq, options: Vec<DialogueOption> }`, with `DialogueOption
  { text, locked: Option<String> }`. `DialogueOptions` stays, unused.
- **Server:** `Waiting::Choice` remembers which indexes are locked; `DialogueChoose` for a locked index is ignored
  (the server validates, the client greying it out is only a courtesy). The numbering stays the same, so a script
  gets the same index whether or not earlier options are locked.
- **Client:** a locked option is grey, shows its reason beside it or on hover, and a click does nothing and says why
  in the chat line.

## Order and checks
1. Tests first: kinds for a miss, a landed hit, a guarded hit, a sure hit and an over-time hit; a locked option cannot
   be chosen even when the client sends it; indexes stay stable; `golden_bytes` updated on purpose.
2. Server and shared, then the client, then `docs/tech/protocol.md`, `docs/design/combat.md` and the script docs.
3. `pwsh tools/check.ps1`, then one look in play at both. Tick the roadmap boxes only once you are satisfied.

## Not here
Reworking quest variables, journal or dialogue prose (the quest overhaul, later). Locked options are kept to the wire
and the grey display so that the overhaul can change what feeds them without touching this.
