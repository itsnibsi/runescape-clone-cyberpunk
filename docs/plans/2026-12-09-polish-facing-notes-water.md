# Facing, notices, shores

Status: **approved 2026-12-09** (popups above the action area; examine text included). Three items from the 2026-12-09 playtest, each small, each shippable alone. Built before combat part 1
(`2026-12-09-combat-fight.md`), because combat's facing and messages lean on the first two.

## 1. Always face what you are interacting with (bug)
Today a character turns only when working (`working` message) and an NPC turns only when it speaks. Talking to a
station, opening the bank or shop, picking up, using an item on an object, or being traded with leaves everyone staring
the way they walked.
- **Server decides, everyone sees it.** One new outbound message, `Facing { entity, at }`, sent to the actor and to
  everyone who sees them when `stage_actions` answers an action (any outcome that is not "cannot reach"). `at` is the
  target's tile; for a big target, the nearest tile of its footprint. Sent to NPCs too: the one traded with turns to you.
- **No early turn on the client.** The click only starts a walk; the turn belongs to the moment of arrival, which
  only the server knows, and its message lands within one tick. Protocol 19, documented in `docs/tech/protocol.md`.
- A character keeps its facing until it walks or something else claims it. Combat (part 1) sends the same message each
  swing, so a fight faces its opponent with no further protocol.
- Tests first: each outcome (talk, bank, shop, pick up, gather, make, use-on) emits one `Facing` to actor and watcher,
  none to someone out of view; a refused reach emits none; round trip in the codec. World smoke: talk to Mara, her
  rotation points at you.

## 2. Notices as popups (feature)
Anything the game tells you that is not speech (level requirements, "You cannot reach that", "Your inventory is full",
level-ups, "The fish have moved on", examine text) appears as a short-lived notice, and **also** stays in Messages
so it can be read back. Speech from NPCs and other players stays chat-only.
- **Look (proposed):** one line in the worn-steel style, centred above the action area, fades after about 3 s plus
  0.05 s per character over 60, newest replaces older (a short stack of 3). Muted amber text only for level-ups. No icons.
- **Source:** the client already splits the server's `GameMessage` into spoken (has a speaker) and plain. Plain ones go
  to a new `ui/notice.gd`; no protocol change. Examine text, which is client-side, uses the same call.
- Per `.claude/rules/ui.md`: sizes from `ui_theme.gd`, UI smoke checks it shows and fades, a screenshot to look at.

## 3. Shores and foam on water (polish)
Water is a separate flat mesh with hard tile edges (`map_view.gd`, `water.gdshader`), while land blends softly.
- **A shore mask per square**, built like the land weight map: water tiles 1, others 0, then blurred over about 1.5 tiles
  on the CPU, reading the neighbouring squares' edge rows so a join has no seam. It is a texture, not geometry.
- **Water shader:** shallower, lighter and greener near the shore; a thin foam line that drifts in and out slowly with
  the noise already there; no foam in the deep middle of a wide canal.
- **Land shader:** a darker, damp band on the bank side of the mask, so the join reads as wet mud instead of a cut.
- Stays subtle (pillar 2). Reeds, ripples around objects and splashes are not in this step.
- Check: `content-check` unchanged; a screenshot of the canal in daylight to look at; the F1 render figures stay level.

## Order and cost
1, then 2, then 3. Each is its own commit with docs in the same commit (`interaction.md`, `interface.md`, `maps.md`).

## For you to decide
- Notice style above is a proposal; say if you would rather have it by the cursor or bottom-centre.
- Should plain **examine text** be a popup too, or only chat? I propose both, as it is a note about what you clicked.
