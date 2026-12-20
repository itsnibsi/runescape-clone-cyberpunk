extends RefCounted
## The cutaway for a dense place: whatever stands between the camera and the player is lowered to street level, one
## whole object at a time. Used by the City in the game and by walking about on the workbench.

const Shade := preload("res://scripts/whole_cutaway.gdshader")

## What is left standing of something in the way: the street level, with its shops.
const LOWERED := 4.5
## How far round the line of sight things are in the way, and how fast they go down and come back.
const CLEAR_ROUND := 5.0
const CUT_SPEED := 7.0
## Only what stands within this of the walkable ground can ever be in the way; the skyline keeps its own materials.
## (It also keeps the renderer's per-object values within its limit.)
const NEAR := 40.0

var _materials := {}
var _dressed: Array[MeshInstance3D] = []
## One entry for each object that reaches above the street level: its box, its meshes, its cut height.
var _tall: Array[Dictionary] = []

## Give everything its own materials back.
func undress() -> void:
	for mesh in _dressed:
		if is_instance_valid(mesh):
			for surface in mesh.mesh.get_surface_count():
				mesh.set_surface_override_material(surface, null)
	_dressed.clear()
	_tall.clear()

## Swap the surfaces of one object for the cutaway shader, one material for each look (models of a kit share their
## names), and note which objects are tall enough to hide someone. The ground and the wires run the length of the set and
## are never in the way.
func dress(part: Node, near: Rect2) -> void:
	var meshes := part.find_children("*", "MeshInstance3D", true, false)
	var box := AABB()
	for i in meshes.size():
		var mesh := meshes[i] as MeshInstance3D
		var own: AABB = mesh.global_transform * mesh.get_aabb()
		box = own if i == 0 else box.merge(own)
	if meshes.is_empty() or not near.intersects(Rect2(box.position.x, box.position.z, box.size.x, box.size.z)):
		return
	for mesh: MeshInstance3D in meshes:
		if mesh.mesh == null:
			continue
		for surface in mesh.mesh.get_surface_count():
			var source := mesh.get_active_material(surface) as BaseMaterial3D
			if source == null:
				continue
			var key := source.resource_name if not source.resource_name.is_empty() else str(source.get_instance_id())
			if not _materials.has(key):
				_materials[key] = _cutaway_of(source)
			mesh.set_surface_override_material(surface, _materials[key])
		_dressed.append(mesh)
	if box.end.y <= LOWERED + 0.5 or (box.size.x > 100.0 and box.size.z > 80.0):
		return
	for mesh: MeshInstance3D in meshes:
		mesh.set_instance_shader_parameter("whole_height", box.end.y)
	_tall.append({"box": box, "meshes": meshes, "height": box.end.y + 1.0})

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
	for object: Dictionary in _tall:
		var box: AABB = object.box
		if object.height < point.y and box.grow(0.5).has_point(point):
			return true
	return false

## Lower what stands between `eye` and `chest`, and raise what no longer does.
func lower(delta: float, eye: Vector3, chest: Vector3, cut: bool) -> void:
	for material: ShaderMaterial in _materials.values():
		material.set_shader_parameter("hero", chest)
		material.set_shader_parameter("cut", cut)
	var across := Vector2(eye.x - chest.x, eye.z - chest.z).orthogonal().normalized() * CLEAR_ROUND
	# Looking along the street (camera near the ground) the buildings are the view and stay.
	var wanted := cut and eye.y > 7.0
	var share := 1.0 - exp(-CUT_SPEED * delta)
	for object: Dictionary in _tall:
		var box: AABB = object.box
		var blocks := false
		if wanted:
			for aside: float in [-1.0, -0.5, 0.0, 0.5, 1.0]:
				var shift := Vector3(across.x, 0.0, across.y) * aside
				if box.intersects_segment(chest + shift, eye + shift) != null:
					blocks = true
					break
			blocks = blocks or box.has_point(eye)
		var goal: float = LOWERED if blocks else box.end.y + 1.0
		var height: float = lerpf(object.height, goal, share)
		if absf(height - object.height) < 0.001:
			continue
		object.height = height
		for mesh: MeshInstance3D in object.meshes:
			mesh.set_instance_shader_parameter("cut_height", height if height < box.end.y + 0.5 else 1000.0)
