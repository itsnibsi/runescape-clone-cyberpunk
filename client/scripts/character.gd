extends Node3D
## An animated person: one of the models in `client/models/`, repainted, playing `Idle`, `Walk` or `Run`.
## The art is Quaternius' modular characters, which all share one skeleton and clip names.

const HEIGHT := 1.86
const CLIPS := ["Idle", "Walk", "Run"]  # in the order of `GameConnection.entity_motion`
const BLEND_SECONDS := 0.15
## Played instead of standing while working at something.
const WORK_CLIP := "Interact"
## Parts of a player's build that are only there when something worn brings them out.
const SPARE_PARTS := ["Backpack"]
const SKIN := Color(0.82, 0.60, 0.44)  # warmer than the pack's, which turns grey in the evening light

## How fast the ground must pass, in m/s, for each model's feet not to skate: measured from its clips.
const STRIDE := {
	"characters/worker.tscn": {"Walk": 1.06, "Run": 2.34},
	"characters/traveller.tscn": {"Walk": 1.32, "Run": 2.99},
}
## How fast the server moves people: a tile per 600 ms walking, two running.
const GROUND_SPEED := {"Walk": 1.0 / 0.6, "Run": 2.0 / 0.6}

## Standing still means working until this is cleared.
var working := false
## The model is a thing rather than a person (a spot on the water): no clips, and it sits low.
var still := false

var _player: AnimationPlayer
## A body that animates itself (`set_motion`), like the dog.
var _creature: Node3D
var _stride := {}
var _clip := ""
var _body: Node3D
var _head: MeshInstance3D
var _head_mesh: Mesh  # with all its hair
var _head_paint := []  # the head's repainted surfaces, which a trimmed mesh does not take over
var _pieces: Array[Node] = []  # one holder per worn thing hung on a bone

## `coat` repaints the jacket (the traveller's two greens on the body, not the backpack); null leaves it alone.
func setup(model: String, coat: Variant = null) -> bool:
	var scene: PackedScene = load("res://models/" + model)
	if scene == null:
		return false
	var body: Node3D = scene.instantiate()
	add_child(body)
	_body = body
	still = body.get_meta("still", false)
	if still:
		return true
	if body.has_method("set_motion"):
		_creature = body
		return true
	# A painted variant says which build it is, and which of the pack's materials to recolour.
	_stride = STRIDE.get(body.get_meta("build", model), {})
	_repaint(body, coat, body.get_meta("paint", {}))
	for mesh: MeshInstance3D in body.find_children("*_Head", "MeshInstance3D", true, false):
		_head = mesh
		_head_mesh = mesh.mesh
		for i in mesh.mesh.get_surface_count():
			_head_paint.append(mesh.get_surface_override_material(i))
	var players := body.find_children("*", "AnimationPlayer", true, false)
	if players.is_empty():
		return false
	_player = players[0]
	for clip: String in CLIPS + [WORK_CLIP]:
		if _player.has_animation(clip):
			_player.get_animation(clip).loop_mode = Animation.LOOP_LINEAR
	play(0)
	return true

## 0 standing, 1 walking, 2 running.
func play(motion: int) -> void:
	if _creature != null:
		_creature.set_motion(motion)
		_clip = CLIPS[motion]
		return
	var wanted: String = CLIPS[motion]
	if working and motion == 0 and _player != null and _player.has_animation(WORK_CLIP):
		wanted = WORK_CLIP
	if wanted == _clip or _player == null or not _player.has_animation(wanted):
		return
	_clip = wanted
	var speed: float = GROUND_SPEED[wanted] / _stride[wanted] if _stride.has(wanted) else 1.0
	_player.play(wanted, BLEND_SECONDS, speed)

func clip() -> String:
	return _clip

## How tall it stands, in metres: a person, unless its model says otherwise.
func height() -> float:
	if still:
		return 0.35
	return _body.get_meta("height", HEIGHT) if _body != null else HEIGHT

## Dress in these worn models (paths under `client/models/`), and nothing else. A model's metadata says which `bone`
## carries it, or which `body_part` of the build it brings out, and what a hat does to `hair`: `trim` above its `brim`,
## or `hide` it all. A model is placed in its bone's own space, unless it is `fitted` to the body (see `_bind_of`).
func wear(models: Array) -> void:
	for holder: Node in _pieces:
		holder.free()
	_pieces.clear()
	for part: String in SPARE_PARTS:
		_set_part(part, false)
	var skeletons := _body.find_children("*", "Skeleton3D", true, false)
	var brim := INF
	for model: String in models:
		var scene: PackedScene = load("res://models/" + model)
		if scene == null or skeletons.is_empty():
			continue
		var piece: Node3D = scene.instantiate()
		if piece.has_meta("body_part"):
			_set_part(piece.get_meta("body_part"), true)
			piece.free()
			continue
		var skeleton: Skeleton3D = skeletons[0]
		var bone := skeleton.find_bone(piece.get_meta("bone", ""))
		if bone < 0:
			push_warning("%s names no bone of this skeleton" % model)
			piece.free()
			continue
		var holder := BoneAttachment3D.new()
		holder.bone_name = skeleton.get_bone_name(bone)
		skeleton.add_child(holder)
		# A `fitted` model is shaped around the body as it was skinned, so move it with the bone just as the body is.
		if piece.get_meta("fitted", false):
			piece.transform = _bind_of(skeleton, bone) * piece.transform
		holder.add_child(piece)
		_pieces.append(holder)
		match piece.get_meta("hair", ""):
			"trim": brim = minf(brim, piece.get_meta("brim"))
			"hide": brim = -INF
	_trim_hair(brim)

## The worn things hung on the body, by their models' names.
func worn_pieces() -> Array:
	var names: Array = _pieces.map(func(h: Node) -> String: return h.get_child(0).name)
	names.sort()
	return names

func shows_part(part: String) -> bool:
	var found := _body.find_children(part, "MeshInstance3D", true, false)
	return not found.is_empty() and (found[0] as MeshInstance3D).visible

func hair_triangles() -> int:
	if _head == null:
		return 0
	var mesh: Mesh = _head.mesh
	var count := 0
	for i in mesh.get_surface_count():
		if _is_hair(mesh, i):
			@warning_ignore("integer_division")
			count += (mesh.surface_get_arrays(i)[Mesh.ARRAY_INDEX] as PackedInt32Array).size() / 3
	return count

## What the body's skin does to a point before `bone` moves it. This is not quite the skeleton's rest pose.
func _bind_of(skeleton: Skeleton3D, bone: int) -> Transform3D:
	var skin := _head.skin if _head != null else null
	if skin != null:
		for i in skin.get_bind_count():
			if skin.get_bind_name(i) == skeleton.get_bone_name(bone) or skin.get_bind_bone(i) == bone:
				return skin.get_bind_pose(i)
	return skeleton.get_bone_global_rest(bone).affine_inverse()

func _set_part(part: String, shown: bool) -> void:
	for mesh: MeshInstance3D in _body.find_children(part, "MeshInstance3D", true, false):
		mesh.visible = shown

func _is_hair(mesh: Mesh, surface: int) -> bool:
	var material := mesh.surface_get_material(surface)
	return material != null and material.resource_name == "Hair"

## Leave out the hair that is wholly above `brim` metres; `INF` puts it all back.
func _trim_hair(brim: float) -> void:
	if _head == null:
		return
	if brim == INF:
		_head.mesh = _head_mesh
		for i in _head_paint.size():
			_head.set_surface_override_material(i, _head_paint[i])
		return
	var source := _head_mesh as ArrayMesh
	var trimmed := ArrayMesh.new()
	for i in source.get_surface_count():
		var arrays := source.surface_get_arrays(i)
		if _is_hair(source, i):
			var points: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
			var indices: PackedInt32Array = arrays[Mesh.ARRAY_INDEX]
			var kept := PackedInt32Array()
			for t in range(0, indices.size(), 3):
				if minf(points[indices[t]].y, minf(points[indices[t + 1]].y, points[indices[t + 2]].y)) < brim:
					kept.append_array(indices.slice(t, t + 3))
			if kept.is_empty():
				continue
			arrays[Mesh.ARRAY_INDEX] = kept
		trimmed.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays, [], {},
			source.surface_get_format(i) & Mesh.ARRAY_FLAG_USE_8_BONE_WEIGHTS)
		var painted: Material = _head_paint[i]
		trimmed.surface_set_material(trimmed.get_surface_count() - 1,
			painted if painted != null else source.surface_get_material(i))
		trimmed.surface_set_name(trimmed.get_surface_count() - 1, source.surface_get_material(i).resource_name)
	_head.mesh = trimmed
	for i in trimmed.get_surface_count():
		_head.set_surface_override_material(i, null)

func _repaint(body: Node3D, coat: Variant, paint: Dictionary) -> void:
	for mesh: MeshInstance3D in body.find_children("*", "MeshInstance3D", true, false):
		for i in mesh.mesh.get_surface_count():
			var material := mesh.mesh.surface_get_material(i) as BaseMaterial3D
			if material == null:
				continue
			var color: Variant = null
			if paint.has(material.resource_name):
				color = paint[material.resource_name]
			elif material.resource_name == "Skin":
				color = SKIN
			elif coat != null and mesh.name.ends_with("Body"):
				if material.resource_name == "LightGreen":
					color = coat
				elif material.resource_name == "Green":
					color = (coat as Color).darkened(0.3)
			if color != null:
				var painted: BaseMaterial3D = material.duplicate()
				painted.albedo_color = color
				mesh.set_surface_override_material(i, painted)
