extends RefCounted
## Turns `studio world-doctor --json` into rows the World tab shows, and finds the node an editor should go to. No
## editor or UI code in here, so `model_test.gd` can run it headless.

const TileSpace := preload("res://scripts/tile_space.gd")

## -> {ok, error, summary, rows}. A row is {code, key, message, action, file, tile (Vector3i or null)}.
static func parse(text: String) -> Dictionary:
	var result := {"ok": false, "error": "", "summary": "", "rows": []}
	var json := JSON.new()
	var document: Variant = json.data if json.parse(text.strip_edges()) == OK else null
	if not (document is Dictionary) or not (document.get("diagnostics") is Array):
		result.error = "studio did not print a world-doctor document: " + text.strip_edges().left(300)
		return result
	result.ok = document.get("ok") == true
	var output: Variant = document.get("output")
	if output is Array and not output.is_empty():
		result.summary = str(output[0])
	for item in document.diagnostics:
		if item is Dictionary:
			result.rows.append({
				"code": str(item.get("code", "")),
				"key": str(item.get("key", "")) if item.get("key") != null else "",
				"message": str(item.get("message", "")),
				"action": str(item.get("action", "")),
				"file": str(item.get("file", "")) if item.get("file") != null else "",
				"tile": _tile(item.get("tile")),
			})
	return result

static func _tile(value: Variant) -> Variant:
	if value is Array and value.size() == 3:
		return Vector3i(int(value[0]), int(value[1]), int(value[2]))
	return null

## One line of the list.
static func label(row: Dictionary) -> String:
	var where := ""
	if row.tile != null:
		where = "  (%d, %d, level %d)" % [row.tile.x, row.tile.y, row.tile.z]
	return "%s  %s%s" % [row.code, row.key if row.key != "" else row.message, where]

## The tile a node's transform stands on: the area root stays at the origin, north is -z, tiles are centred on .5.
static func tile_of(origin: Vector3) -> Vector2i:
	return Vector2i(floori(origin.x), floori(-origin.z))

## Where in an area scene (as `[node path, ...]` from its root) a thing with `key` stands on `tile`, given
## `placed`: [{"path": String, "key": String, "origin": Vector3}] for every keyed node of the scene.
static func match_nodes(placed: Array, key: String, tile: Vector2i) -> Array:
	var found := []
	for entry: Dictionary in placed:
		if tile_of(entry.origin) == tile and (key == "" or entry.key == key):
			found.append(entry.path)
	return found

## One marker per distinct tile in `rows`: {centre: Vector3 (the middle of the tile, at its level's height, in an area
## scene's space), codes: [String]}. Rows without a tile have nothing to show.
static func markers(rows: Array) -> Array:
	var by_tile := {}
	for row: Dictionary in rows:
		if row.tile == null:
			continue
		if not by_tile.has(row.tile):
			by_tile[row.tile] = []
		if not row.code in by_tile[row.tile]:
			by_tile[row.tile].append(row.code)
	var out := []
	for tile: Vector3i in by_tile:
		out.append({"centre": Vector3(tile.x + 0.5, tile.z * TileSpace.STOREY, -(tile.y + 0.5)), "codes": by_tile[tile]})
	return out
