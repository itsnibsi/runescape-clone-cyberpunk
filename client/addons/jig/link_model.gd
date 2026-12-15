@tool
extends RefCounted
## The Jig panel's link to the running game, apart from its nodes so it can be tested without an editor. A tab sends a
## command line (anything the chat takes, `::` commands too); the game says it as chat and sends back what the server
## answers. The messages travel the debugger channel (ADR 0026): `jig_link:<name>`.

const CHANNEL := "jig_link"
## Tab to game.
const CMD_SAY := "say"  # [id, text]
## Game to tab.
const REP_READY := "ready"  # [] the game has the link
const REP_LINES := "lines"  # [id, [text, ...]] what the server said after the command

## Replies are gathered until the server has said nothing for this long, or this long in all.
const QUIET_MS := 600
const MAX_MS := 3000

static func message(name: String) -> String:
	return CHANNEL + ":" + name

## The game's side of a command: which are waiting for their answer, and what has been heard since.
class Exchange extends RefCounted:
	var _open: Array[Dictionary] = []

	func ask(id: int, text: String, now_ms: int) -> void:
		_open.append({"id": id, "text": text, "since": now_ms, "last": now_ms, "lines": []})

	## One line the server said. It goes to every command still waiting; with none waiting it is dropped.
	func hear(text: String, now_ms: int) -> void:
		for entry in _open:
			entry.lines.append(text)
			entry.last = now_ms

	## The answers that are done: `[{id, lines}]`, each once.
	func ready(now_ms: int) -> Array:
		var done := []
		var waiting: Array[Dictionary] = []
		for entry in _open:
			if now_ms - entry.last >= QUIET_MS or now_ms - entry.since >= MAX_MS:
				done.append({"id": entry.id, "lines": entry.lines})
			else:
				waiting.append(entry)
		_open = waiting
		return done
