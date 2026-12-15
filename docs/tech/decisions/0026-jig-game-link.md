# 0026: The Jig panel talks to the running game over the debugger channel

Status: accepted 2026-12-15.

## Context
The Trace tab (`plans/done/2026-12-15-trace-deck-jig-tab.md`) must run `::trace`, `::inspect` and the like in the game the
user started with F5 and show what the server answers. The server is a child process of that game, not of the editor.

## Decision
Same route as the gallery stage (ADR 0024): `EditorDebuggerPlugin` (`jig_link.gd`) in the editor, and an autoload in the
game (`addons/jig/game_side.gd`, `JigLink`) that answers on `EngineDebugger`, channel `jig_link:*`. The tab sends
`say [id, text]`; the world view says it as chat (so `::show` and the rest behave as typed); the lines the server
sends back are gathered until 600 ms of quiet (3 s at most) and returned as `lines [id, [text...]]`. Gathering and the
message names live in `link_model.gd`, tested headless. The autoload is inert outside the editor's debugger and in
non-debug builds, and the server still refuses commands unless it is a dev server.

## Alternatives
- A socket to the game or the server: a second protocol to secure and keep in step; the editor already has a session.
- Read the server's log or the `repro/` files: no way to ask, only to look afterwards.
- Make the editor a second client of the server: the server is single-player child, one connection by design.

## Consequences
Only an F5 run from this editor can be reached; a standalone game cannot. Answers are chat lines, so a reply is cut by
time rather than by an end marker, and unrelated game messages in the window can join it. If that proves a problem, a
dev-only end marker is the fix.
