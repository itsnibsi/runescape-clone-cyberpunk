## Everything that can be placed, as plain dictionaries for the panels, read from `content/` through `ContentLibrary`.
## An entry is `{kind, key, name, category, model, width, length, wall, blocks_walk, size, examine, options}`, the
## shape of `MapDocument.catalogue()` with the two texts the inspector shows added. `kind` is "object", "npc" or "item".

const CommandPalette := preload("res://scripts/editor/panels/command_palette.gd")
const KINDS := ["object", "npc", "item"]

## In kind order, then category, then name.
var entries: Array = []
var error := ""
var _by_key := {}

## The content folder next to the project.
static func content_dir() -> String:
	return ProjectSettings.globalize_path("res://").path_join("../content").simplify_path()

## Read the definitions under `dir`. False (and `error`) if they are broken.
func load_content(dir := content_dir()) -> bool:
	var library: RefCounted = ClassDB.instantiate("ContentLibrary")
	if library == null:
		error = "the client extension is not loaded"
		return false
	if not library.load(dir):
		error = library.last_error()
		return false
	var ids := lock_ids(FileAccess.get_file_as_string(dir.path_join("ids.lock")))
	var list: Array = []
	for key: String in library.object_keys():
		var def: Dictionary = library.object(key)
		list.append(_entry("object", key, def, def.category, def.width, def.length, def.wall, def.blocks_walk))
	for key: String in ids.get("npc", {}):
		var def: Dictionary = library.npc(ids.npc[key])
		if def.is_empty():
			continue  # retired: the lock keeps its number
		var made := _entry("npc", key, def, _npc_category(def), def.size, def.size, false, false)
		list.append(made)
	for key: String in ids.get("item", {}):
		var def: Dictionary = library.item(ids.item[key])
		if def.is_empty():
			continue
		list.append(_entry("item", key, def, _item_category(def), 1, 1, false, false))
	set_entries(list)
	return true

func set_entries(list: Array) -> void:
	entries = list.duplicate()
	entries.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return [KINDS.find(a.kind), a.category, a.name.to_lower(), a.key] < [KINDS.find(b.kind), b.category, b.name.to_lower(), b.key])
	_by_key.clear()
	for entry: Dictionary in entries:
		_by_key[entry.key] = entry

## The entry of a content key, or empty.
func find(key: String) -> Dictionary:
	return _by_key.get(key, {})

## The categories of one kind, in order.
func categories(kind: String) -> PackedStringArray:
	var seen := PackedStringArray()
	for entry: Dictionary in entries:
		if entry.kind == kind and not seen.has(entry.category):
			seen.append(entry.category)
	seen.sort()
	return seen

## The entries matching every word of `query` (in the name, key or category), best first: the name itself, names that
## start with it, words of a name that do, then the rest; the shorter name first, being nearer to what was typed. `kind` "" means all kinds, `category` "" all categories.
func search(query: String, kind := "", category := "") -> Array:
	var ranked: Array = []
	for entry: Dictionary in entries:
		if (not kind.is_empty() and entry.kind != kind) or (not category.is_empty() and entry.category != category):
			continue
		var score := CommandPalette.score(query, entry.name, entry.key + " " + entry.category)
		if score >= 0:
			ranked.append([score, 0 if query.is_empty() else entry.name.length(), ranked.size(), entry])
	ranked.sort_custom(func(a: Array, b: Array) -> bool:
		return a[0] < b[0] or (a[0] == b[0] and (a[1] < b[1] or (a[1] == b[1] and a[2] < b[2]))))
	return ranked.map(func(r: Array) -> Dictionary: return r[3])

## `{section: {name: id}}` with full keys (`npc.acres_chair`) from the text of `ids.lock`.
static func lock_ids(text: String) -> Dictionary:
	var out := {}
	var section := ""
	for line: String in text.split("\n"):
		line = line.strip_edges()
		if line.begins_with("["):
			section = line.trim_prefix("[").trim_suffix("]")
		elif section != "" and section != "next" and line.contains("="):
			var parts := line.split("=")
			var name := parts[0].strip_edges().trim_prefix("\"").trim_suffix("\"")
			if not out.has(section):
				out[section] = {}
			out[section][section + "." + name] = parts[1].strip_edges().to_int()
	return out

## Scenery has no name of its own: the key says what it is.
static func pretty(key: String) -> String:
	return key.get_slice(".", 1).replace("_", " ").capitalize()

static func _entry(kind: String, key: String, def: Dictionary, category: String, width: int, length: int, wall: bool, blocks: bool) -> Dictionary:
	var name: String = def.get("name", "")
	return {"kind": kind, "key": key, "name": name if not name.is_empty() else pretty(key), "category": category,
		"model": def.get("model", ""), "width": width, "length": length, "wall": wall, "blocks_walk": blocks,
		"size": def.get("size", 1), "examine": def.get("examine", ""), "options": Array(def.get("options", def.get("actions", [])))}

static func _npc_category(def: Dictionary) -> String:
	if int(def.get("level", 0)) > 0:
		return "fighters"
	return "people" if str(def.get("model", "")).begins_with("characters/") else "creatures"

static func _item_category(def: Dictionary) -> String:
	if int(def.get("implant_slot", -1)) >= 0:
		return "implants"
	if int(def.get("wear_slot", -1)) >= 0:
		return "gear"
	if int(def.get("heal", 0)) > 0:
		return "food"
	return "materials" if def.get("actions", []).is_empty() else "tools"
