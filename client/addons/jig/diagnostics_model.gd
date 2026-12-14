extends RefCounted
## Turns `studio ... --json` output into plain dictionaries and arrays the dock can show. No editor or UI code
## in here, so `model_test.gd` can run it headless.
##
## Contract (docs/tech/decisions/0023-editor-studio-bridge.md): one JSON document on stdout; unknown fields are ignored.

const DEFAULT_EDITOR := "code --goto {file}:{line}"

## `studio check --json` -> {ok, error, steps, rows, counts}. `error` is empty when the text was a check document.
## steps: [{name, status, output, diagnostics}]. rows: every diagnostic, flat, with its step.
## counts: the content-check step's counts, or {}.
static func parse_check(text: String) -> Dictionary:
	var result := {"ok": false, "error": "", "steps": [], "rows": [], "counts": {}}
	var document: Variant = _parse(text)
	if not (document is Dictionary) or not (document.get("steps") is Array):
		result.error = "studio did not print a check document: " + text.strip_edges().left(300)
		return result
	result.ok = document.get("ok") == true
	for entry in document.steps:
		if not (entry is Dictionary):
			continue
		var step := {
			"name": str(entry.get("name", "")),
			"status": str(entry.get("status", "")),
			"output": _strings(entry.get("output")),
			"diagnostics": 0,
		}
		var found: Variant = entry.get("diagnostics")
		if found is Array:
			for item in found:
				if item is Dictionary:
					result.rows.append(_row(item, step.name))
					step.diagnostics += 1
		var counts: Variant = entry.get("counts")
		if counts is Dictionary:
			result.counts = _int_counts(counts)
		result.steps.append(step)
	return result

## `studio doctor --json` -> {ok, error, tools: [{name, pin, found, status}]}.
static func parse_doctor(text: String) -> Dictionary:
	var result := {"ok": false, "error": "", "tools": []}
	var document: Variant = _parse(text)
	if not (document is Dictionary) or not (document.get("tools") is Array):
		result.error = "studio did not print a doctor document: " + text.strip_edges().left(300)
		return result
	result.ok = document.get("ok") == true
	for entry in document.tools:
		if entry is Dictionary:
			result.tools.append({
				"name": str(entry.get("name", "")),
				"pin": _text(entry.get("pin")),
				"found": _text(entry.get("found")),
				"status": str(entry.get("status", "")),
			})
	return result

static func categories(rows: Array) -> Array:
	var seen := {}
	for row in rows:
		seen[row.category] = true
	var names := seen.keys()
	names.sort()
	return names

## Rows in `category` (empty means all) whose code, category, file, key or message contains `text`, ignoring case.
static func filter_rows(rows: Array, category: String, text: String) -> Array:
	var needle := text.strip_edges().to_lower()
	var kept := []
	for row in rows:
		if category != "" and row.category != category:
			continue
		if needle != "":
			var haystack: String = "%s %s %s %s %s" % [row.code, row.category, row.file, row.key, row.message]
			if not haystack.to_lower().contains(needle):
				continue
		kept.append(row)
	return kept

## content-check names files relative to `content/`; `root` is the repository folder. "" when the row has no file.
static func resolve_path(row: Dictionary, root: String) -> String:
	if row.file == "":
		return ""
	return root.path_join("content").path_join(row.file)

## How a file opens: "scene" and "script" inside the editor, "external" for everything else.
static func target_kind(path: String) -> String:
	match path.get_extension().to_lower():
		"tscn", "scn":
			return "scene"
		"gd":
			return "script"
	return "external"

## `res://...` for a path inside the Godot project folder `client_dir`, else "".
static func to_res_path(path: String, client_dir: String) -> String:
	var base := client_dir.trim_suffix("/") + "/"
	var clean := path.replace("\\", "/")
	if not clean.begins_with(base):
		return ""
	return "res://" + clean.substr(base.length())

## [program, [args]] from a template such as `code --goto {file}:{line}`; [] when the template is empty.
## Windows runs it through `cmd /c`, because editors such as VS Code are .cmd files there. Lines start at 1.
static func external_command(template: String, path: String, line: int, windows: bool) -> Array:
	var words := template.strip_edges().split(" ", false)
	if words.is_empty():
		return []
	var args: Array = []
	for word in words:
		args.append(word.replace("{file}", path).replace("{line}", str(maxi(line, 1))))
	var program: String = args.pop_front()
	if windows:
		return ["cmd", ["/c", program] + args]
	return [program, args]

static func _row(item: Dictionary, step: String) -> Dictionary:
	return {
		"code": str(item.get("code", "")),
		"severity": str(item.get("severity", "error")),
		"category": str(item.get("category", "")),
		"file": _text(item.get("file")),
		"key": _text(item.get("key")),
		"line": int(item.get("line", 0)) if item.get("line") != null else 0,
		"message": str(item.get("message", "")),
		"action": _text(item.get("action")),
		"step": step,
	}

## The parsed JSON, or null. Unlike `JSON.parse_string` it does not print an engine error for prose (cargo failures).
static func _parse(text: String) -> Variant:
	var json := JSON.new()
	if json.parse(text.strip_edges()) != OK:
		return null
	return json.data

static func _text(value: Variant) -> String:
	return "" if value == null else str(value)

static func _strings(value: Variant) -> Array:
	var out := []
	if value is Array:
		for item in value:
			out.append(str(item))
	return out

static func _int_counts(counts: Dictionary) -> Dictionary:
	var out := {}
	for key in counts:
		if counts[key] is float or counts[key] is int:
			out[str(key)] = int(counts[key])
	return out
