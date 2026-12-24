## Checks that each catalogue model exists and stays close to the tiles its definition covers, so what you see is
## roughly what blocks you.

const Models := preload("res://scripts/models.gd")
const Catalogue := preload("res://addons/map_export/catalogue.gd")
## How far a model may reach past its footprint, in tiles: a step or a stool, as people stand in the middle of a tile.
const SLACK := 0.56
## Geometry above this height (metres) is not measured: power lines, awnings and tree crowns may reach past the
## footprint, people walk under them.
const HEAD := 2.2
## Materials nobody can bump into: light on the ground, beams and holograms.
const LIGHT: Array[String] = ["nk_glow", "nk_holo"]
## Objects whose art reaches further past the footprint than SLACK allows, with the slack each is allowed (in tiles).
## Boughs give way, and the Dead Tower's wings stand on tiles that other objects block. Nothing else belongs here: fix the
## model, or widen the footprint (which changes collision).
const ALLOWED_SLACK := {
	"object.apple_tree": 0.8, "object.dead_tower": 42.1, "object.dead_tree": 1.5, "object.oak_old": 1.15, "object.pine": 1.55,
	"object.pine_b": 0.95, "object.pine_dead": 0.7, "object.pine_small": 0.75, "object.poplar": 0.6,
	"object.poplar_old": 0.6, "object.server_grove": 0.75, "object.tree_wired": 0.65, "object.willow": 1.45,
}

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
	# The model's origin is the middle of the anchor tile; the footprint runs east (+x) and north (-z) from it.
	var low := Vector2(-0.5 - slack, -(length - 0.5) - slack)
	var high := Vector2(width - 0.5 + slack, 0.5 + slack)
	_collect(root, Transform3D.IDENTITY, bounds, low, high)
	root.free()
	for box in bounds:
		if box.position.x < low.x or box.position.z < low.y or box.end.x > high.x or box.end.z > high.y:
			return "model %s sticks out of its %dx%d tiles" % [model, width, length]
	return ""

## The boxes of what is lower than a head. A mesh whose whole box is inside `within_low`..`within_high` cannot stick out, so its
## vertices are not looked at: nearly all of them, and most of the time this check takes.
static func _collect(node: Node, parent: Transform3D, out: Array[AABB], within_low: Vector2, within_high: Vector2) -> void:
	var here := parent
	if node is Node3D:
		here = parent * (node as Node3D).transform
	if node is MeshInstance3D and (node as MeshInstance3D).mesh != null and not _inside(here * (node as MeshInstance3D).mesh.get_aabb(), within_low, within_high):
		var mesh := (node as MeshInstance3D).mesh
		var low := Vector3(INF, INF, INF)
		var high := Vector3(-INF, -INF, -INF)
		for surface in mesh.get_surface_count():
			var material := (node as MeshInstance3D).get_active_material(surface)
			if material != null and material.resource_name in LIGHT:
				continue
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
		_collect(child, here, out, within_low, within_high)

static func _inside(box: AABB, low: Vector2, high: Vector2) -> bool:
	return box.position.x >= low.x and box.position.z >= low.y and box.end.x <= high.x and box.end.z <= high.y
