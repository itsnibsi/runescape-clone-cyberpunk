extends Node3D
## The items lying on the ground that the server has told us of, each shown with its model and offered as a target.

const Models := preload("res://scripts/models.gd")
const TileSpace := preload("res://scripts/tile_space.gd")

## A loaded `ContentLibrary`.
var library: RefCounted

var _items := {}  # ground id -> {tile, item, count, def, node}

func apply(added: Array, removed: PackedInt64Array) -> void:
	for id: int in removed:
		if _items.has(id):
			_items[id].node.queue_free()
			_items.erase(id)
	for entry: Dictionary in added:
		if _items.has(entry.id):
			_items[entry.id].count = entry.count
			continue
		var def: Dictionary = library.item(entry.item) if library != null else {}
		if def.is_empty():
			def = {"name": "Unknown item", "examine": "No telling what this was.", "model": ""}
		var node := Models.instance(def.model)
		# Several on a tile sit a little apart and turned, so each can be seen.
		var turn: float = entry.id * 2.4
		var tile := Vector2i(entry.x, entry.y)
		node.position = TileSpace.to_world(Vector2(tile)) + Vector3(cos(turn), 0.0, sin(turn)) * 0.12
		node.rotation.y = turn
		add_child(node)
		_items[entry.id] = {"tile": tile, "item": entry.item, "count": entry.count, "def": def, "node": node}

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
		return {"kind": "item", "name": lying.def.name, "examine": lying.def.examine, "options": ["Pick up"],
			"level": 0, "id": id, "node": lying.node,
			"bounds": AABB(centre - Vector3(0.35, 0.0, 0.35), Vector3(0.7, 0.3, 0.7))})
