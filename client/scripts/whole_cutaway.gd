extends RefCounted
## The cutaway for a dense place: whatever stands between the camera and the player is lowered to street level, one
## whole object at a time; what spans whole streets in one mesh is opened round the line of sight instead. Used by the City in the game and by walking about on the workbench.

const Shade := preload("res://scripts/whole_cutaway.gdshader")

## What is left standing of something in the way: the street level, with its shops.
const LOWERED := 4.5
## How far to each side of the walker still counts as hiding them.
const BODY := 0.5
## Seconds to go down, and the same to come back up.
const CUT_TIME := 0.55
## A model's box takes in its awnings and signs; this much of each side does not count as hiding anyone.
const OVERHANG := 0.9
## Only what stands within this of the walkable ground can ever be in the way; the skyline keeps its own materials.
## (It also keeps the renderer's per-object values within its limit.)
const NEAR := 40.0
## Wider than this both ways is the ground or the wires, unless it is as tall as a building (`TALL`). A building that
## big has open street within its box, so its walls are asked too, not only the box.
const WIDE := Vector2(100.0, 80.0)
const TALL := 30.0
## A wall this close to the camera fills half the picture, though it stands beside the walker and not before them.
const BESIDE := 1.5

var _materials := {}
## One entry for each object that could hide someone: its box, its surfaces' cutaway materials and how far it is down.
## An object wears its own opaque materials until it is in the way: the cutaway shader throws pixels away, which costs
## the renderer its early depth test, so only what needs it pays.
var _objects: Array[Dictionary] = []

## Give everything its own materials back.
func undress() -> void:
	for object: Dictionary in _objects:
		_wear(object, false)
	_objects.clear()

## Note what one object would wear while cut, one material for each look (models of a kit share their names). The
## ground and the wires run the length of the set and are never in the way.
func dress(part: Node, near: Rect2) -> void:
	var meshes := part.find_children("*", "MeshInstance3D", true, false)
	var box := AABB()
	for i in meshes.size():
		var mesh := meshes[i] as MeshInstance3D
		var own: AABB = mesh.global_transform * mesh.get_aabb()
		box = own if i == 0 else box.merge(own)
	if meshes.is_empty() or not near.intersects(Rect2(box.position.x, box.position.z, box.size.x, box.size.z)):
		return
	var wide := box.size.x > WIDE.x and box.size.z > WIDE.y
	if box.end.y < 1.5 or (wide and box.size.y < TALL):
		return
	var shrink := minf(OVERHANG, minf(box.size.x, box.size.z) * 0.2)
	var body := AABB(box.position + Vector3(shrink, 0.0, shrink), box.size - Vector3(shrink * 2.0, 0.0, shrink * 2.0))
	_objects.append({"box": box, "body": body, "meshes": meshes, "surfaces": _surfaces(meshes, false), "down": 0.0,
			"worn": false, "wide": wide, "holed": false})

## A node that holds a whole row of shops or shacks: lowering it would take every street's worth, and much of it is no
## taller than what is left standing anyway. It is opened only round the line of sight, while it is in it.
func dress_holed(part: Node) -> void:
	var meshes := part.find_children("*", "MeshInstance3D", true, false)
	var box := AABB()
	for i in meshes.size():
		var mesh := meshes[i] as MeshInstance3D
		var own: AABB = mesh.global_transform * mesh.get_aabb()
		box = own if i == 0 else box.merge(own)
	if not meshes.is_empty():
		_objects.append({"box": box, "body": box, "meshes": meshes, "surfaces": _surfaces(meshes, true), "down": 0.0,
				"worn": false, "wide": true, "holed": true})

## The cutaway material for every surface of these meshes, as [mesh, surface, material].
func _surfaces(meshes: Array, holed: bool) -> Array:
	var surfaces := []
	for mesh: MeshInstance3D in meshes:
		if mesh.mesh == null:
			continue
		for surface in mesh.mesh.get_surface_count():
			var source := mesh.get_active_material(surface) as BaseMaterial3D
			if source == null:
				continue
			var key := source.resource_name if not source.resource_name.is_empty() else str(source.get_instance_id())
			if holed:
				key = "holed " + key
			if not _materials.has(key):
				_materials[key] = _cutaway_of(source)
				_materials[key].set_shader_parameter("two_sided", holed and source.cull_mode == BaseMaterial3D.CULL_DISABLED)
			surfaces.append([mesh, surface, _materials[key]])
	return surfaces

func _wear(object: Dictionary, cutaway: bool) -> void:
	if object.worn == cutaway:
		return
	object.worn = cutaway
	for entry: Array in object.surfaces:
		if is_instance_valid(entry[0]):
			(entry[0] as MeshInstance3D).set_surface_override_material(entry[1], entry[2] if cutaway else null)
	if cutaway:
		for mesh: MeshInstance3D in object.meshes:
			mesh.set_instance_shader_parameter("whole_height", (object.box as AABB).end.y)

func _cutaway_of(source: BaseMaterial3D) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = Shade
	material.set_shader_parameter("tint", source.albedo_color)
	material.set_shader_parameter("rough", source.roughness)
	if source.albedo_texture != null:
		material.set_shader_parameter("albedo_map", source.albedo_texture)
	if source.emission_enabled:
		material.set_shader_parameter("glow", source.emission_energy_multiplier)
		var textured := source.emission_texture != null
		# A glTF light map is multiplied by its colour; a map with no colour of its own shines as painted.
		var colour := source.emission
		if textured and colour.get_luminance() < 0.01:
			colour = Color.WHITE
		material.set_shader_parameter("glow_colour", colour)
		if textured:
			material.set_shader_parameter("light_map", source.emission_texture)
	return material

## Whether this point of the world has been cut away with something lowered.
func lowered_at(point: Vector3) -> bool:
	for object: Dictionary in _objects:
		var box: AABB = object.box
		if object.down > 0.0 and _height(object) < point.y and box.grow(0.5).has_point(point):
			return true
	return false

## What is left standing. Squared, so the part near the street, which is the part on screen, moves at a watchable pace
## on the way up as it does on the way down.
func _height(object: Dictionary) -> float:
	var up := 1.0 - smoothstep(0.0, 1.0, object.down)
	return lerpf(LOWERED, (object.box as AABB).end.y + 0.5, up * up)

## Whether a wall of the object itself, not just its box, is between two points.
func _wall_between(object: Dictionary, from: Vector3, to: Vector3) -> bool:
	if not object.has("walls"):
		object.walls = object.meshes.map(func(mesh: MeshInstance3D) -> TriangleMesh:
			return mesh.mesh.generate_triangle_mesh() if mesh.mesh != null else null)
	for i in object.meshes.size():
		var walls: TriangleMesh = object.walls[i]
		var into: Transform3D = (object.meshes[i] as MeshInstance3D).global_transform.affine_inverse()
		if walls != null and not walls.intersect_segment(into * from, into * to).is_empty():
			return true
	return false

## Lower what stands between `eye` and the walker, and raise what no longer does.
func lower(delta: float, eye: Vector3, chest: Vector3, cut: bool) -> void:
	for material: ShaderMaterial in _materials.values():
		material.set_shader_parameter("hero", chest)
		material.set_shader_parameter("cut", cut)
	var across := Vector2(eye.x - chest.x, eye.z - chest.z).orthogonal().normalized() * BODY
	var side := Vector3(across.x, 0.0, across.y)
	var aims := [chest, chest + side, chest - side, chest + Vector3.UP * 0.6, chest + Vector3.DOWN * 0.8]
	# Zoomed in, the camera comes down to the street to look along it: the buildings beside it are the view and stay.
	var beside := BESIDE if eye.y > 7.0 else 0.0
	for object: Dictionary in _objects:
		var body: AABB = object.body
		if object.holed:
			# Only what the line of sight really meets: its box takes in the streets between.
			_wear(object, cut and aims.any(func(aim: Vector3) -> bool:
					return body.intersects_segment(aim, eye) != null and _wall_between(object, aim, eye)))
			continue
		var blocks := false
		if cut:
			for aim: Vector3 in aims:
				if body.intersects_segment(aim, eye) != null:
					blocks = true
					break
			blocks = blocks or body.grow(beside).has_point(eye)
			if blocks and object.wide:
				blocks = aims.any(func(aim: Vector3) -> bool: return _wall_between(object, aim, eye))
		var down: float = move_toward(object.down, 1.0 if blocks else 0.0, delta / CUT_TIME)
		if down == object.down and not (blocks or down > 0.0):
			_wear(object, false)
			continue
		object.down = down
		_wear(object, blocks or down > 0.0)
		var tall: bool = (object.box as AABB).end.y > LOWERED + 0.5
		for mesh: MeshInstance3D in object.meshes:
			mesh.set_instance_shader_parameter("cut_height", _height(object) if tall and down > 0.0 else 1000.0)
