@tool
extends RefCounted
## The Content Explorer's logic, kept apart from its controls so it can be tested without an editor: reading the
## `studio content-index` document, filtering it, and finding what refers to what.

const Model := preload("res://addons/jig/diagnostics_model.gd")

## The index shape this reads (`content-check --index`).
const VERSION := 1
## What `studio new` can make.
const NEW_KINDS := ["item", "npc", "object", "recipe", "quest"]

## {error, entries: [{key, kind, name, file, id}] sorted by key, used_by: {key: [referrer keys]}}
static func parse_index(text: String) -> Dictionary:
	var out := {"error": "", "entries": [], "used_by": {}}
	var json := JSON.new()
	if json.parse(text.strip_edges()) != OK or not json.data is Dictionary:
		out.error = "`studio content-index` did not print JSON: %s" % text.left(200)
		return out
	var data: Dictionary = json.data
	if int(data.get("version", 0)) != VERSION or not data.get("definitions") is Dictionary:
		out.error = "The content index has version %s; this Jig reads version %d." % [str(data.get("version", "?")), VERSION]
		return out
	var definitions: Dictionary = data.definitions
	var keys := definitions.keys()
	keys.sort()
	for key: String in keys:
		var def: Dictionary = definitions[key]
		out.entries.append({
			"key": key,
			"kind": str(def.get("kind", "")),
			"name": str(def.get("name", "")),
			"file": str(def.get("file", "")),
			"id": int(def.get("id", 0)),
		})
	var used: Dictionary = data.get("used_by", {}) if data.get("used_by") is Dictionary else {}
	for key: String in used:
		var from: Array = used[key].duplicate()
		from.sort()
		out.used_by[key] = from
	return out

static func kinds(entries: Array) -> Array:
	var found := {}
	for entry: Dictionary in entries:
		found[entry.kind] = true
	var out := found.keys()
	out.sort()
	return out

## Entries of `kind` ("" for all) whose key, name or file contains `text`, in the order given.
static func filter(entries: Array, kind: String, text: String) -> Array:
	var needle := text.strip_edges().to_lower()
	var out := []
	for entry: Dictionary in entries:
		if kind != "" and entry.kind != kind:
			continue
		if needle == "" or needle in entry.key.to_lower() or needle in entry.name.to_lower() or needle in entry.file.to_lower():
			out.append(entry)
	return out

## What refers to `key`: definition keys, and `script:<path>` for scripts.
static func used_by(index: Dictionary, key: String) -> Array:
	return index.used_by.get(key, [])

## What `key` refers to.
static func uses(index: Dictionary, key: String) -> Array:
	var out := []
	for target: String in index.used_by:
		if key in index.used_by[target]:
			out.append(target)
	out.sort()
	return out

## The file to open for a key or a `script:<path>` reference, or "".
static func reference_path(index: Dictionary, ref: String, root: String) -> String:
	if ref.begins_with("script:"):
		return root.path_join("content/scripts/server").path_join(ref.trim_prefix("script:"))
	for entry: Dictionary in index.entries:
		if entry.key == ref:
			return Model.resolve_path(entry, root)
	return ""

## Why `name` cannot be a key name, or "".
static func name_problem(name: String) -> String:
	var ok := RegEx.create_from_string("^[a-z][a-z0-9_]*$")
	if ok.search(name) == null:
		return "Use lowercase letters, digits and _, starting with a letter."
	return ""

static func new_args(kind: String, name: String) -> PackedStringArray:
	return PackedStringArray(["new", kind, name])
