## What the palette places, kept free of editor classes so it can be tested headless. Points are positions on the
## ground plane in the area.

const TileSpace := preload("res://scripts/tile_space.gd")
const MapObject := preload("res://addons/map_export/nodes/map_object.gd")
const MapGround := preload("res://addons/map_export/nodes/map_ground.gd")
const MapItemSpawn := preload("res://addons/map_export/nodes/map_item_spawn.gd")

## The edge of its tile nearest to `point`, as a wall rotation: north, west, south, east.
static func edge_at(point: Vector3) -> int:
	var east := point.x - floorf(point.x)
	var north := -point.z - floorf(-point.z)
	var distances := [1.0 - north, east, north, 1.0 - east]
	return distances.find(distances.min())

## A straight run of wall along the edge under `from`, as far as `to` reaches in that direction.
static func wall_run(from: Vector3, to: Vector3) -> Array:
	var rot := edge_at(from)
	var start := TileSpace.to_tile(from)
	var end := TileSpace.to_tile(to)
	var horizontal := rot == 0 or rot == 2
	end = Vector2i(end.x, start.y) if horizontal else Vector2i(start.x, end.y)
	var step := (end - start).sign()
	var run: Array = [{"tile": start, "rot": rot}]
	var tile := start
	while tile != end:
		tile += step
		run.append({"tile": tile, "rot": rot})
	return run

## The tiles covered by a drag from `a` to `b`.
static func rect(a: Vector3, b: Vector3) -> Rect2i:
	var first := TileSpace.to_tile(a)
	var second := TileSpace.to_tile(b)
	var low := first.min(second)
	return Rect2i(low, first.max(second) - low + Vector2i.ONE)

## Every placed object in the area as `{key, tile, rot}`.
static func objects_in(area: Node) -> Array:
	var found := {}
	_collect(area, Transform3D.IDENTITY, area, found)
	return found.keys().map(func(spot: Array) -> Dictionary: return {"key": spot[0], "tile": spot[1], "rot": spot[2]})

## New object nodes for `placements` (`{tile, rot}`), leaving out any already in the area.
static func new_objects(area: Node, key: String, placements: Array) -> Array:
	return new_placed(area, placements.map(func(p: Dictionary) -> Dictionary: return {"key": key, "tile": p.tile, "rot": p.rot}))

## The same for placements that each name their own `key`.
static func new_placed(area: Node, placements: Array) -> Array:
	var taken := {}
	_collect(area, Transform3D.IDENTITY, area, taken)
	var nodes: Array = []
	for placement: Dictionary in placements:
		var key: String = placement.key
		var spot := [key, placement.tile, placement.rot]
		if taken.has(spot):
			continue
		taken[spot] = true
		var node: Node3D = MapObject.new()
		node.name = key.get_slice(".", 1).to_pascal_case()
		node.key = key
		node.position = TileSpace.to_world(Vector2(placement.tile))
		node.rotation.y = placement.rot * PI / 2.0
		nodes.append(node)
	return nodes

## The nodes Erase may remove whose footprint touches `tiles`. `shape` maps a content key to
## `{size: Vector2i, wall: bool}`. Ground, spawns and waypoints are never taken, nor is anything inside an
## instanced scene (it is not this area's to change).
static func erasable_in(area: Node, tiles: Rect2i, shape: Callable) -> Array:
	var found: Array = []
	for piece: Dictionary in _pieces(area, shape):
		for tile: Vector2i in piece.tiles:
			if tiles.has_point(tile):
				found.append(piece.node)
				break
	return found

## The piece nearest along a ray (in the area's own space), or null. `bounds` maps a node to its box in the node's
## own space; the same boxes the editor highlights.
static func erasable_along(area: Node, origin: Vector3, direction: Vector3, shape: Callable, bounds: Callable) -> Node:
	var nearest: Node = null
	var best := INF
	for piece: Dictionary in _pieces(area, shape):
		var inverse: Transform3D = piece.xf.affine_inverse()
		var local_from: Vector3 = inverse * origin
		var local_dir: Vector3 = inverse.basis * direction
		var box: AABB = bounds.call(piece.node)
		var point: Variant = box.intersects_ray(local_from, local_dir)
		if point == null:
			continue
		var distance: float = ((point as Vector3) - local_from).length() / local_dir.length()
		if distance < best:
			best = distance
			nearest = piece.node
	return nearest

## The box round everything a piece shows, in its own space, a little fat so thin walls are easy to point at. A
## piece with no model gets a tile-sized box.
static func local_bounds(node: Node3D) -> AABB:
	var found: Array = []
	_visuals(node, Transform3D.IDENTITY, found)
	if found.is_empty():
		return AABB(Vector3(-0.5, 0.0, -0.5), Vector3.ONE).grow(0.1)
	var box: AABB = found[0]
	for other: AABB in found:
		box = box.merge(other)
	return box.grow(0.1)

static func _visuals(node: Node, parent: Transform3D, out: Array) -> void:
	for child in node.get_children(true):
		var here := parent
		if child is Node3D:
			here = parent * (child as Node3D).transform
		if child is GeometryInstance3D:  # not lights: their box is their whole range
			out.append(here * (child as GeometryInstance3D).get_aabb())
		_visuals(child, here, out)

## `{node, tiles, rot, wall, xf}` (xf is the node's transform in the area) for every erasable node, in tree order.
static func _pieces(area: Node, shape: Callable) -> Array:
	var out: Array = []
	_gather(area, Transform3D.IDENTITY, area, shape, out)
	return out

static func _gather(node: Node, parent: Transform3D, area: Node, shape: Callable, out: Array) -> void:
	var here := parent
	if node != area and node is Node3D:
		here = parent * (node as Node3D).transform
	var script: Script = node.get_script()
	if node != area and (script == MapObject or script == MapItemSpawn) and (node.owner == null or node.owner == area):
		var rot := posmod(roundi(atan2(-here.basis.x.z, here.basis.x.x) / (PI / 2.0)), 4)
		var info := {"size": Vector2i.ONE, "wall": false}
		if script == MapObject:
			info = shape.call(node.key)
		out.append({"node": node, "tiles": _footprint(TileSpace.to_tile(here.origin), info.size, rot),
			"rot": rot, "wall": info.wall, "xf": here})
	for child in node.get_children():
		_gather(child, here, area, shape, out)

## Tiles a piece covers: east and north of its anchor, turned about it.
static func _footprint(anchor: Vector2i, size: Vector2i, rot: int) -> Array:
	var tiles: Array = []
	for dx in size.x:
		for dy in size.y:
			var offset := Vector2i(dx, dy)
			for _turn in rot:
				offset = Vector2i(-offset.y, offset.x)
			tiles.append(anchor + offset)
	return tiles

## Take `nodes` out of `area` as one undo step called `label`. `undo` is the editor's `EditorUndoRedoManager`.
static func remove_undoable(undo: Object, area: Node, nodes: Array, label: String) -> void:
	undo.create_action(label, UndoRedo.MERGE_DISABLE, area)
	for node: Node in nodes:
		var parent := node.get_parent()
		undo.add_do_method(parent, &"remove_child", node)
		undo.add_undo_method(parent, &"add_child", node, true)
		undo.add_undo_method(parent, &"move_child", node, node.get_index())
		undo.add_undo_method(node, &"set_owner", area)
		undo.add_undo_reference(node)
	undo.commit_action()

static func new_ground(surface: String, tiles: Rect2i) -> Node3D:
	var node: Node3D = MapGround.new()
	node.name = surface.capitalize()
	node.surface = surface
	node.size = tiles.size
	node.position = Vector3(tiles.position.x, 0.0, -tiles.position.y)
	return node

static func _collect(node: Node, parent: Transform3D, area: Node, out: Dictionary) -> void:
	var here := parent
	if node != area and node is Node3D:
		here = parent * (node as Node3D).transform
	if node.get_script() == MapObject:
		var rot := posmod(roundi(atan2(-here.basis.x.z, here.basis.x.x) / (PI / 2.0)), 4)
		out[[node.key, TileSpace.to_tile(here.origin), rot]] = true
	for child in node.get_children():
		_collect(child, here, area, out)
