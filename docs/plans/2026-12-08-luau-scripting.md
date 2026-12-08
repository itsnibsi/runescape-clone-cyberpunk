# Luau server scripting (M1 step 11)

Status: **approved 2026-12-08**.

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

---

# Implementation tasks (inline on `main`, tests first, a commit each)

Spec: everything above. Tech: `mlua` 0.12.3 (`luau`, `vendored`, and now `send`), no other new crates.

## Global constraints
- Same inputs, same world digest. No wall clock or unseeded randomness reaches a script.
- Item changes are all or nothing, saved at once, with `script` audit lines.
- Protocol enums are append-only; `PROTOCOL_VERSION` becomes 16. Save schema becomes 7.
- `cargo test --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` pass
  at every commit.

## Review focus
1. Two players talking to Mara at once get separate conversations.
2. Spamming `Space` or a number key never answers a line the player has not been shown.
3. Logging out mid-conversation leaves nothing behind, and the errand resumes where its vars say.
4. Using an item on a scripted NPC still answers "Nothing interesting happens."
5. A script that fails mid-conversation closes the window and leaves the NPC free to be talked to again.

## 1. Runtime (`server/src/script/mod.rs`, `prelude.luau`, `tests.rs`)
Produces:
- `ScriptSource { name: String, code: String }`, `read_sources(content_dir) -> io::Result<Vec<ScriptSource>>` (path order).
- `ScriptHost::load(&[ScriptSource], &Content) -> Result<ScriptHost, Vec<String>>`; `handles(npc: u32, option: &str)`;
  `start(npc: u32, option: &str, player: &str) -> Option<Script>`; `resume(&mut Script, Answer) -> Step`.
- `Answer { Go, Yes(bool), Number(i32), Choice(u8) }`; `Step { Ask(Request), Finished, Failed(String) }`.
- `Request { Say(String), Options(Vec<String>), Message(String), Has { item, count },
  Exchange { take: Vec<(u32, u32)>, give: Vec<(u32, u32)> }, Var { var, default }, SetVar { var, value, default } }`,
  ids as `u32`, var values as `i32` (bool vars 0/1, and booleans again on the Lua side).
- Limits: `BUDGET = 100_000` interrupts per resume, `MEMORY_LIMIT = 32 MiB`, 1 to 5 options.

Tests: a handler runs to its requests in order; answers come back as return values; loop, `pcall`-wrapped loop and
memory hog fail and a later script still works; removed globals are nil; files do not share globals; load errors for
unknown NPC, unknown option, duplicate handler and syntax error, all reported together; unknown item or var key, a zero
or fractional count, a wrong var type and six options fail that script.

## 2. Vars (`persist/snapshot.rs`, `world/vars.rs`, `world/scene.rs`, `world/player.rs`, `net.rs`)
Produces: `PlayerProfile.vars` and `CharacterSnapshot.vars: Vec<(u32, i32)>` (schema 7); `Scene.vars:
BTreeMap<u32, VarInfo { name: String, default: i32 }>`; `Player.vars: BTreeMap<u32, i32>` holding non-defaults only;
`World::set_var(PlayerId, var, value, default)`; `::var <name> [value]`.
Content: `content/data/vars.toml` with `var.mara_errand` and `var.mara_told` (both `int`), ids written.
Tests: schema 6 loads with no vars; join then save round-trips; a default value is not stored; the command reads,
writes and refuses unknown names and non-dev servers; digest covers vars.

## 3. Conversations and the errand (`shared/protocol`, `world/dialogue.rs`, `dialogue_tests.rs`, `main.rs`)
Produces:
- Client `DialogueContinue { seq: u16 }`, `DialogueChoose { seq: u16, option: u8 }` (0-based), `DialogueClose`.
- Server `DialogueSay { speaker: u32, seq: u16, text: String }`,
  `DialogueOptions { speaker: u32, seq: u16, options: Vec<String> }`, `DialogueClosed`.
- `World::set_scripts(ScriptHost)`. The server refuses to start on a script load error.
- `content/scripts/server/junction/mara.luau`, the lines as drafted above. `var.mara_errand`: 0 not asked, 1 asked,
  2 plank handed over and the question open, 3 done. `var.mara_told`: 41 or 42. Later talks open with
  "Forty-one. Ostrik's stopped asking me." or "Forty-one. Ostrik says forty-two. I let it stand."
- Mara's `says` is removed from `npcs.toml`.

Tests: the "Tests" list above that concerns conversations, plus review focus 1 to 5.

## 4. Client (`client-ext`, `client/scripts/ui/dialogue_panel.gd`, `world_view.gd`, smoke, screenshot)
Produces: `GameConnection.dialogue_continue(seq)`, `dialogue_choose(seq, option)`, `dialogue_close()`; events
`dialogue_say`, `dialogue_options`, `dialogue_closed`; the panel as sketched; `--talk` for screenshots.
Tests: UI smoke shows a line and choices and emits the right signals; world smoke talks to Mara and closes.

## 5. Tooling and docs
Produces: `content/scripts/types/server.d.luau` written by `content-check --write` and checked for staleness without
it; `content-check` loads the scripts; CI type-check with `luau-lsp` (verify the release and flags first, record in
`tech/versions.md`); dev-server reload on file change and `::reload`; `design/scripting.md`, ADR 0013, and the other
docs listed above.
Tests: generated typings list every item and var key; a broken edit keeps the old handlers; reload closes open
conversations.
