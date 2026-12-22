extends Node3D
## The items lying on the ground that the server has told us of, each shown with its model and offered as a target,
## with their names in a column over each tile.

const Models := preload("res://scripts/models.gd")
const TileSpace := preload("res://scripts/tile_space.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const ItemCounts := preload("res://scripts/item_counts.gd")
const OverheadLabel := preload("res://scripts/overhead_label.gd")
## A taller column than this says how many more instead.
const MAX_LINES := 6
const FONT_SIZE := 23
const LINE_HEIGHT := 27.0

## A loaded `ContentLibrary`.
var library: RefCounted

var _items := {}  # ground id -> {tile, item, count, def, node}
var _columns := {}  # tile -> the node holding its labels

func apply(added: Array, removed: PackedInt64Array) -> void:
	var changed := {}  # tiles whose labels are out of date
	for id: int in removed:
		if _items.has(id):
			changed[_items[id].tile] = true
			_items[id].node.queue_free()
			_items.erase(id)
	for entry: Dictionary in added:
		changed[Vector2i(entry.x, entry.y)] = true
		if _items.has(entry.id):
			_items[entry.id].count = entry.count
			continue
		var def: Dictionary = library.item(entry.item) if library != null else {}
		if def.is_empty():
			def = {"name": "Unknown item", "examine": "No telling what this was.", "model": "", "stackable": false}
		var node := Models.instance(def.model)
		# Several on a tile sit a little apart and turned, so each can be seen.
		var turn: float = entry.id * 2.4
		var tile := Vector2i(entry.x, entry.y)
		node.position = TileSpace.to_world(Vector2(tile)) + Vector3(cos(turn), 0.0, sin(turn)) * 0.12
		node.rotation.y = turn
		add_child(node)
		_items[entry.id] = {"tile": tile, "item": entry.item, "count": entry.count, "def": def, "node": node}
	for tile: Vector2i in changed:
		_relabel(tile)

## Name only the heaps within `reach` metres of `centre`.
func name_within(centre: Vector3, reach: float) -> void:
	for column: Node3D in _columns.values():
		column.visible = column.position.distance_squared_to(centre) <= reach * reach

## How many things lie in view.
func count() -> int:
	return _items.size()

## The ground ids lying on each tile, for the debug overlay.
func ids_by_tile() -> Dictionary:
	var found := {}
	for tile: Vector2i in _columns:
		found[tile] = at(tile)
	return found

## The tiles with something on them.
func tiles() -> Array:
	return _columns.keys()

## The names over a tile, top first: newest on top, since a left click takes it. Alike unstackables share a line.
func lines(tile: Vector2i) -> Array:
	var ids := at(tile)
	ids.sort()
	ids.reverse()
	var rows := []  # {name, stack, pieces}
	var alike := {}  # item id -> its row
	for id: int in ids:
		var lying: Dictionary = _items[id]
		if alike.has(lying.item):
			alike[lying.item].pieces += 1
			continue
		var row := {"name": lying.def.name, "stack": lying.count, "pieces": 1}
		rows.append(row)
		if not lying.def.stackable:
			alike[lying.item] = row
	var texts := rows.map(func(row: Dictionary) -> String:
		if row.pieces > 1:
			return "%s ×%d" % [row.name, row.pieces]
		return row.name if row.stack <= 1 else "%s (%s)" % [row.name, ItemCounts.short(row.stack)])
	if texts.size() > MAX_LINES:
		var more := texts.size() - (MAX_LINES - 1)
		texts.resize(MAX_LINES - 1)
		texts.append("+ %d more" % more)
	return texts

func _relabel(tile: Vector2i) -> void:
	if _columns.has(tile):
		_columns[tile].queue_free()
		_columns.erase(tile)
	var texts := lines(tile)
	if texts.is_empty():
		return
	var column := Node3D.new()
	column.position = TileSpace.to_world(Vector2(tile)) + Vector3(0.0, 0.35, 0.0)
	for i in texts.size():
		# Screen-sized like the name tags over people, and stacked in screen space so zoom does not spread them.
		var label := OverheadLabel.new()
		label.text = texts[i]
		label.font_size = FONT_SIZE
		label.modulate = UiTheme.NAME_ITEM
		label.offset = Vector2(0.0, (texts.size() - 1 - i) * LINE_HEIGHT)
		column.add_child(label)
	add_child(column)
	_columns[tile] = column

func has(id: int) -> bool:
	return _items.has(id)

## The ids lying on a tile.
func at(tile: Vector2i) -> Array:
	return _items.keys().filter(func(id: int) -> bool: return _items[id].tile == tile)

## Newest first, so that a left click on a heap takes the one dropped last.
func targets() -> Array:
	var ids := _items.keys()
	ids.sort()
	ids.reverse()
	return ids.map(func(id: int) -> Dictionary:
		var lying: Dictionary = _items[id]
		var centre := TileSpace.to_world(Vector2(lying.tile))
		return {"kind": "item", "key": lying.def.get("key", ""), "name": lying.def.name, "examine": lying.def.examine, "options": ["Pick up"],
			"level": 0, "id": id, "node": lying.node,
			"bounds": AABB(centre - Vector3(0.35, 0.0, 0.35), Vector3(0.7, 0.3, 0.7))})
