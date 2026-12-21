## Checks that each catalogue model exists and stays close to the tiles its definition covers, so what you see is
## roughly what blocks you.

const Models := preload("res://scripts/models.gd")
const Catalogue := preload("res://addons/map_export/catalogue.gd")
## How far a model may reach past its footprint, in tiles.
const SLACK := 0.25
## Geometry above this height (metres) is not measured: power lines and roofs may reach past the footprint, nobody
## walks into them.
const HEAD := 4.0
## Objects whose art reaches further past the footprint than SLACK allows, with the slack each is allowed (in tiles).
## Empty since the signal box, tyre stack and works barrow were trimmed (2026-12-20). New objects get no entry: fix the
## model instead, or widen the footprint (which changes collision and the exported maps).
const ALLOWED_SLACK := {}

static func check_all() -> PackedStringArray:
	var errors := PackedStringArray()
	var library := Catalogue.library()
	if not library.last_error().is_empty():
		errors.append(library.last_error())
	for key: String in library.object_keys():
		var def: Dictionary = library.object(key)
		if not def.blocks_walk:
			continue  # walked over or through (paving, puddles, strung bulbs): it may spread past its tile
		var found := problem(def.model, def.width, def.length, float(ALLOWED_SLACK.get(key, SLACK)))
		if not found.is_empty():
			errors.append("%s: %s" % [key, found])
	return errors

## What is wrong with `model` for a `width` x `length` object, or "".
static func problem(model: String, width: int, length: int, slack: float = SLACK) -> String:
	if not ResourceLoader.exists(Models.DIR + model):
		return "model %s is missing" % model
	var root := Models.instance(model)
	var bounds: Array[AABB] = []
	_collect(root, Transform3D.IDENTITY, bounds)
	root.free()
	# The model's origin is the middle of the anchor tile; the footprint runs east (+x) and north (-z) from it.
	var low := Vector2(-0.5 - slack, -(length - 0.5) - slack)
	var high := Vector2(width - 0.5 + slack, 0.5 + slack)
	for box in bounds:
		if box.position.x < low.x or box.position.z < low.y or box.end.x > high.x or box.end.z > high.y:
			return "model %s sticks out of its %dx%d tiles" % [model, width, length]
	return ""

static func _collect(node: Node, parent: Transform3D, out: Array[AABB]) -> void:
	var here := parent
	if node is Node3D:
		here = parent * (node as Node3D).transform
	if node is MeshInstance3D and (node as MeshInstance3D).mesh != null:
		var mesh := (node as MeshInstance3D).mesh
		var low := Vector3(INF, INF, INF)
		var high := Vector3(-INF, -INF, -INF)
		for surface in mesh.get_surface_count():
			var vertices: PackedVector3Array = mesh.surface_get_arrays(surface)[Mesh.ARRAY_VERTEX]
			for vertex in vertices:
				var point := here * vertex
				if point.y > HEAD:
					continue  # a roof or cabin high above the street: it may oversail the tiles
				low = low.min(point)
				high = high.max(point)
		if low.x <= high.x:
			out.append(AABB(low, high - low))
	for child in node.get_children():
		_collect(child, here, out)
