extends RefCounted
## A person is four skinned meshes (head, body, legs, feet) with two to five flat colours each, and every colour is a
## draw call, two or three a frame. This puts them into one mesh with the colours in the vertices, so a person is one
## surface and one more for each thing that glows. The picture is the same. The parts stay in the tree and keep their
## names and `visible`; they are only put out of drawing range.

const NODE := "Merged"
const NEVER := 100000.0  # metres: nothing is drawn from nearer than this
const TEXTURES := ["albedo_texture", "normal_texture", "emission_texture", "roughness_texture", "metallic_texture",
	"ao_texture", "detail_albedo"]

## Shared by everyone: the meshes made so far and the one material for each way of being lit.
static var _meshes := {}
static var _paints := {}
static var _looks := {}  # material -> what else it is than its colour; people share their materials
static var _arrays := {}  # [mesh, surface] -> its arrays

## `surface_get_arrays`, asked once: it reads the mesh back from the graphics card, about a millisecond a surface,
## and building one person used to ask fifty times. What is returned is shared: copy it before changing it.
static func arrays(mesh: Mesh, surface: int) -> Array:
	var key := [mesh, surface]
	if not _arrays.has(key):
		_arrays[key] = mesh.surface_get_arrays(surface)
	return _arrays[key]

## Put the skinned parts under `skeleton` into one mesh, or take that mesh away when there is nothing to gain.
static func dress(skeleton: Skeleton3D, build: String) -> void:
	var merged := skeleton.get_node_or_null(NODE) as MeshInstance3D
	var skin: Skin = null
	var binds := 0
	var parts: Array[MeshInstance3D] = []
	var key: Array = [build]
	for child: Node in skeleton.get_children():
		var part := child as MeshInstance3D
		if part == null or part == merged:
			continue
		part.visibility_range_begin = 0.0
		if part.skin == null or not part.visible or not part.mesh is ArrayMesh or (part.mesh as ArrayMesh).get_blend_shape_count() > 0:
			continue
		if skin == null:
			skin = part.skin
			binds = _bound(skin)
		elif part.skin != skin and _bound(part.skin) != binds:
			continue
		var said := _said(part)
		if said.is_empty():
			continue
		parts.append(part)
		key.append(said)
	if parts.size() < 2:
		if merged != null:
			merged.free()
		return
	if not _meshes.has(key):
		_meshes[key] = _join(parts)
	if merged == null:
		merged = MeshInstance3D.new()
		merged.name = NODE
		skeleton.add_child(merged)
	merged.transform = parts[0].transform
	merged.skeleton = parts[0].skeleton
	merged.skin = skin
	merged.mesh = _meshes[key]
	# Whatever is drawn over the parts (the silhouette, a hover, a departure) is drawn over this.
	merged.material_overlay = parts[0].material_overlay
	merged.transparency = parts[0].transparency
	for part in parts:
		part.visibility_range_begin = NEVER

static func _bound(skin: Skin) -> int:
	var binds := []
	for i in skin.get_bind_count():
		binds.append([skin.get_bind_name(i), skin.get_bind_bone(i), skin.get_bind_pose(i)])
	return hash(binds)

## What makes `part` look as it does, or nothing when one of its surfaces cannot be merged.
static func _said(part: MeshInstance3D) -> Array:
	var said := [part.name]
	var mesh := part.mesh as ArrayMesh
	for i in mesh.get_surface_count():
		var material := part.get_active_material(i) as StandardMaterial3D
		if material == null or mesh.surface_get_primitive_type(i) != Mesh.PRIMITIVE_TRIANGLES:
			return []
		var look := _look(material)
		if look.is_empty():
			return []
		said.append([look, material.albedo_color, mesh.surface_get_array_len(i), mesh.surface_get_array_index_len(i)])
	return said

## All a material is besides its colour, or "" when it cannot be merged.
static func _look(material: StandardMaterial3D) -> String:
	if _looks.has(material):
		return _looks[material]
	var look := ""
	var plain: bool = material.transparency == BaseMaterial3D.TRANSPARENCY_DISABLED and material.next_pass == null \
			and not material.vertex_color_use_as_albedo and TEXTURES.all(func(t: String) -> bool: return material.get(t) == null)
	if plain:
		for property: Dictionary in material.get_property_list():
			if property.usage & PROPERTY_USAGE_STORAGE and not str(property.name).begins_with("resource_") \
					and property.name != "albedo_color":
				look += "%s=%s;" % [property.name, material.get(property.name)]
	_looks[material] = look
	return look

## One surface for each way of being lit, each vertex carrying the colour of the surface it came from.
static func _join(parts: Array[MeshInstance3D]) -> ArrayMesh:
	var groups := {}  # [look, weights per vertex] -> arrays
	for part in parts:
		var mesh := part.mesh as ArrayMesh
		for i in mesh.get_surface_count():
			var material := part.get_active_material(i) as StandardMaterial3D
			var from := arrays(mesh, i)
			var eight := mesh.surface_get_format(i) & Mesh.ARRAY_FLAG_USE_8_BONE_WEIGHTS
			var id := [_look(material), eight]
			if not groups.has(id):
				groups[id] = {"material": material, "at": PackedVector3Array(), "normal": PackedVector3Array(),
					"color": PackedColorArray(), "bones": PackedInt32Array(), "weights": PackedFloat32Array(), "index": PackedInt32Array()}
			var into: Dictionary = groups[id]
			var first: int = into.at.size()
			into.at.append_array(from[Mesh.ARRAY_VERTEX])
			into.normal.append_array(from[Mesh.ARRAY_NORMAL])
			into.bones.append_array(from[Mesh.ARRAY_BONES])
			into.weights.append_array(from[Mesh.ARRAY_WEIGHTS])
			var color := PackedColorArray()
			color.resize((from[Mesh.ARRAY_VERTEX] as PackedVector3Array).size())
			color.fill(material.albedo_color)
			into.color.append_array(color)
			var indices: PackedInt32Array = from[Mesh.ARRAY_INDEX]
			var at: int = into.index.size()
			into.index.resize(at + indices.size())
			for n in indices.size():
				into.index[at + n] = first + indices[n]
	var made := ArrayMesh.new()
	for id: Array in groups:
		var group: Dictionary = groups[id]
		var whole := []
		whole.resize(Mesh.ARRAY_MAX)
		whole[Mesh.ARRAY_VERTEX] = group.at
		whole[Mesh.ARRAY_NORMAL] = group.normal
		whole[Mesh.ARRAY_COLOR] = group.color
		whole[Mesh.ARRAY_BONES] = group.bones
		whole[Mesh.ARRAY_WEIGHTS] = group.weights
		whole[Mesh.ARRAY_INDEX] = group.index
		made.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, whole, [], {}, id[1])
		made.surface_set_material(made.get_surface_count() - 1, _paint(id[0], group.material))
	return made

static func _paint(look: String, like: StandardMaterial3D) -> StandardMaterial3D:
	if not _paints.has(look):
		var paint: StandardMaterial3D = like.duplicate()
		paint.albedo_color = Color.WHITE
		paint.vertex_color_use_as_albedo = true
		paint.vertex_color_is_srgb = true
		_paints[look] = paint
	return _paints[look]
