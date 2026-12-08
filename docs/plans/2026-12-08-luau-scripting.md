# Luau server scripting (M1 step 11)

Status: **awaiting approval**.

## Intent
Behaviour that data cannot express: conversations that wait for the player, remember what was said and move items. The
skills (step 12) and the quest (step 15) are built on this.

## Agreed with the user
- The step ends with **one small errand with Mara** playable: choices, Mara remembers them, and an item changes hands.

## Proposed (correct any of these)

### The errand (draft text; the story and voice are yours)
1. Talk to Mara. "Forty-one. It was forty-one yesterday."
   - "Forty-one what?" > "Crates. Paid for. Not collected." Back to the choices.
   - "Need a hand?" > "Bottom one's sitting in a puddle. Find me a plank."
   - "I'll leave you to it." > "Most do."
2. Talk again without a plank: "A plank. Long, flat, not already under something."
3. Talk with a plank: you hand it over and get **10 Scrip**. "There. Paid, against the cargo. Like the rest of us."
4. Mara then asks: "Ostrik wants to hear forty-two. You're passing. What's the number?"
   - "Forty-one." > "Good. Somebody should."
   - "Forty-two." > "Hm. Ostrik will sleep, at least."
5. Later talks open differently depending on that answer. Nothing happens with Ostrik yet.

The plank already lies in the yard and comes back after being taken. The errand is done once per character and is not a
quest: no journal entry. Everyone else keeps their current lines.

### Dialogue window
```
+--------------------------------------------------+
| [Mara's   ]  Mara                              x |
| [ face    ]  Forty-one. It was forty-one         |
| [         ]  yesterday.                          |
|              Space to continue                   |
+--------------------------------------------------+
        choices replace the text:  1. Forty-one what?
                                   2. Need a hand?
```
- Fixed, bottom centre, like the bank and shop panels. Not one of the movable windows.
- The face is the NPC's own model, drawn live.
- Click or `Space` continues; click or `1`-`5` chooses. `Esc`, x or walking away ends it.
- Lines are also written to Messages, so they can be reread.

## Approaches
How a script reaches the world:
- **Scripts ask, the world does (chosen).** Every API call, `say` or `exchange` alike, pauses the script and hands a
  request to the world, which does it and resumes the script. Things like `exchange` resume at once; `say` and `options`
  resume when the player answers. The world stays plain Rust, every change goes through one checked place, and
  tick-stepped tests need nothing special. A script cannot yield from inside a `table.sort` comparator or a metamethod,
  which content has no reason to do.
- Scripts get functions that borrow the world directly. Fewer moving parts per call, but a borrow cannot live across a
  pause, so conversations would need a second mechanism anyway.
- Dialogue as TOML trees. Simpler, and not scripting: the quest's checks and item steps would outgrow it.

## Design

### Runtime (`server/src/script/`, replacing the spike)
- One VM owned by the `World`. The world moves to the tick thread, so mlua gains its `send` feature.
- Files are `content/scripts/server/**/*.luau`, loaded in path order, each with its own globals. A file registers
  handlers: `on_npc("npc.dockhand_mara", "Talk to", function(player) ... end)`.
- A handler replaces the built-in reply for that option. Registering an unknown NPC or option, or the same one twice,
  is a load error, and the server will not start (as with broken content).
- **Removed from scripts:** `os`, `math.random` and `randomseed` (they would break determinism), `loadstring`,
  `getfenv`, `setfenv`, `coroutine`. Randomness, when needed, will come from the world's seeded RNG.
- **Budget** reset on every resume, so one script's use never counts against another. Over budget, the script is ended
  and logged. A memory limit covers the VM. A script error ends that conversation only.

### API, only what the errand needs
`say(text)`, `options(a, b, ...)` returning the chosen number, `message(text)`, `has(item, count)`,
`exchange{ take = {...}, give = {...} }` (all or nothing, returns whether it happened), `var(key)`,
`set_var(key, value)`.

`wait_ticks`, `walk_to`, object and item handlers, timers and area triggers arrive with the first content that uses them.

### Conversations
- One per player, run in stage 2 of the tick. A new walk or action, or leaving, ends it; the script is dropped.
- Each line has a number that the client sends back, so a double click cannot answer the next question.
- The NPC stays put while someone is talking to them.
- `exchange` saves the character at once and writes `script` audit lines.

### Vars
- Saved with the character (save schema 7), only where they differ from the default. First declarations in
  `content/data/vars.toml`. Not sent to the client, and no varbit access yet: nothing reads them there.
- `::var <name> [value]` in dev, so the errand can be replayed.

### Protocol 16
Server: a line, a list of choices, closed. Client: continue, choose, close.

### Tooling
- `.d.luau` definitions generated by `content-check --write`, with content keys as literal types so a misspelled
  `item.` or `var.` key is a type error. CI type-checks with `luau-lsp`.
- `content-check` also loads every script, so registration errors fail CI.
- Dev server only: saved script changes are picked up within a second, and `::reload` does it on demand. Open
  conversations end. A broken file leaves the old scripts running and logs why.

## Order of work (a commit or more each)
1. Runtime: sandbox, budget, memory limit, loading, pause and resume.
2. World: vars, conversations, `exchange`, protocol, the Mara script.
3. Client: the dialogue window.
4. Tooling: typings, checks, reload, docs.

## Files
`server` (`script/`, `world/dialogue.rs`, `world/interaction.rs`, `persist/snapshot.rs`, `tick.rs`), `shared`
(`protocol`), `client-ext`, `client` (`ui/dialogue_panel.gd`, `world_view.gd`), `content` (`scripts/`,
`data/vars.toml`), `tools/content-check`, CI. Docs: new `design/scripting.md` and an ADR; `tech/tick-order.md`,
`tech/protocol.md`, `tech/versions.md`, `design/persistence.md`, `economy.md`, CLAUDE.md.

## Tests (written first)
- An endless loop is ended, including one wrapped in `pcall`; the next script still runs. Memory hog likewise.
- Removed globals are absent; one file cannot see another's globals.
- The errand tick by tick, down every branch, and again after logout and login.
- Handing over with a full inventory, or without the plank, changes nothing.
- Stale, out-of-range or unasked-for answers are ignored; walking away mid-line drops the conversation.
- Same inputs give the same world digest. An old save loads with default vars.
- Godot smoke: talk, choose, close. A screenshot of the window at 1024 x 640.

## Not in this step
Client-side Luau, a quest journal, skill-check options, scripted shops or banking.

## Done when
You find the plank, take it to Mara, get paid, answer the question, log out and back in, and Mara remembers.
