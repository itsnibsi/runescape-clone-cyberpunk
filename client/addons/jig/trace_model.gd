@tool
extends RefCounted
## The Trace tab's logic, apart from its controls so it can be tested without an editor: reading a capture file's own
## summary, judging a replay's output, and writing answers down.

## `{error, ticks, inputs, complete}` of a `::trace capture` file's text.
static func describe_capture(text: String) -> Dictionary:
	var json := JSON.new()
	var parsed: Variant = json.data if json.parse(text) == OK else null
	if not parsed is Dictionary:
		return {"error": "not a capture file", "ticks": 0, "inputs": 0, "complete": false}
	return {
		"error": "",
		"ticks": int(parsed.get("ticks", 0)),
		"inputs": (parsed.get("inputs", []) as Array).size(),
		"complete": bool(parsed.get("complete", false)),
	}

## One line of the captures list: `<name without .json>   <what is in it>`.
static func capture_row(file: String, info: Dictionary) -> String:
	var name := file.get_basename()
	if info.error != "":
		return "%s   unreadable" % name
	return "%s   %d ticks, %d inputs%s" % [name, info.ticks, info.inputs, "" if info.complete else ", incomplete"]

## `{ok, text}` for what `studio replay` printed: it says "same world" when the replay ended where the recording did.
static func replay_verdict(result: Dictionary) -> Dictionary:
	var out: String = result.get("stdout", "").strip_edges()
	var err: String = result.get("stderr", "").strip_edges()
	if "same world" in out:
		return {"ok": true, "text": out}
	return {"ok": false, "text": err if err != "" else (out if out != "" else "replay printed nothing")}

## The file a `::trace capture` answer says it saved, or "".
static func saved_path(lines: Array) -> String:
	for line: String in lines:
		if line.begins_with("Saved ") and " (" in line:
			return line.substr("Saved ".length()).get_slice(" (", 0)
	return ""

static func is_inspect(command: String) -> bool:
	return command == "::inspect" or command.begins_with("::inspect ")

## A command and the server's answer, as the output pane keeps them.
static func written(command: String, lines: Array) -> String:
	var body := "\n".join(lines) if not lines.is_empty() else "(no reply)"
	return "> %s\n%s\n" % [command, body]

## A path with forward slashes and no `..` or trailing slash, so two spellings of one folder compare equal.
static func normal_path(path: String) -> String:
	return path.replace("\\", "/").simplify_path().trim_suffix("/")
