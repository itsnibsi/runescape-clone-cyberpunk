@tool
extends RefCounted
## The Content Explorer's logic, kept apart from its controls so it can be tested without an editor: reading the
## `studio content-index` document, filtering it, and finding what refers to what.

const Model := preload("res://addons/jig/diagnostics_model.gd")

## The index shape this reads (`content-check --index`).
const VERSION := 1
## How the list can be ordered, with the words the picker shows.
const SORTS := {"key": "Key", "name": "Name", "file": "File", "id": "Id", "used": "Most used"}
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

## What refers to `key`: definition keys, `script:<path>` for scripts and `map:<square>` for placements.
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

## The file to open for a key, a `script:<path>` or a `map:<square>` reference, or "".
static func reference_path(index: Dictionary, ref: String, root: String) -> String:
	if ref.begins_with("script:"):
		return root.path_join("content/scripts/server").path_join(ref.trim_prefix("script:"))
	if ref.begins_with("map:"):
		return root.path_join("content/maps").path_join(ref.trim_prefix("map:") + ".toml")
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

## `entries` in the order `mode` (a key of `SORTS`) says; anything else is by key. Ties go by key.
static func sort_entries(entries: Array, mode: String, index: Dictionary) -> Array:
	var out := entries.duplicate()
	out.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		var order := 0
		match mode:
			"name":
				# Definitions without a name sort after the named ones.
				var na: String = a.name.to_lower()
				var nb: String = b.name.to_lower()
				if (na == "") != (nb == ""):
					return nb == ""
				order = _compare(na, nb)
			"file":
				order = _compare(a.file, b.file)
			"id":
				order = _compare(a.id, b.id)
			"used":
				order = _compare(used_by(index, b.key).size(), used_by(index, a.key).size())
		return order < 0 if order != 0 else a.key < b.key)
	return out

## Entries nothing refers to. Some are fine (a quest, an ability the engine reads), so this is a hint, not a fault.
static func unreferenced(entries: Array, index: Dictionary) -> Array:
	return entries.filter(func(e: Dictionary) -> bool: return used_by(index, e.key).is_empty())

## The list's rows: the entries, with `{header: file}` before each file's first entry when `group` is on. Files are in
## name order; inside a file the entries keep the order they were given in.
static func rows(entries: Array, group: bool) -> Array:
	if not group:
		return entries.duplicate()
	var files := {}
	for entry: Dictionary in entries:
		if not files.has(entry.file):
			files[entry.file] = []
		files[entry.file].append(entry)
	var names := files.keys()
	names.sort()
	var out := []
	for file: String in names:
		out.append({"header": file})
		out.append_array(files[file])
	return out

static func _compare(a: Variant, b: Variant) -> int:
	return -1 if a < b else (1 if a > b else 0)
