extends Node3D
## An animated person: one of the models in `client/models/`, repainted, playing `Idle`, `Walk` or `Run`.
## The art is Quaternius' modular characters, which all share one skeleton and clip names.

const Shapes := preload("res://scripts/life_shapes.gd")
const Merge := preload("res://scripts/character_merge.gd")
const HEIGHT := 1.86
const CLIPS := ["Idle", "Walk", "Run"]  # in the order of `GameConnection.entity_motion`
const BLEND_SECONDS := 0.15
## Played instead of standing while working at something.
const WORK_CLIP := "Interact"
## Parts of a player's build that are only there when something worn brings them out.
const SPARE_PARTS := ["Backpack"]
const SKIN := Color(0.82, 0.60, 0.44)  # warmer than the pack's, which turns grey in the evening light
const HAIR := ["Hair", "DarkBrown"]  # what each build calls it
## Between these, across from the middle of the body as skinned, is arm that a sleeve covers: elbow-less, to the wrist.
const SLEEVE_FROM := 0.2
const SLEEVE_TO := 0.55
const SHINE_ENERGY := 2.2
const HOLD_HEADROOM := 0.45  # what is held over the head, for the name tag to clear
## Holding something up (a piece with `hold`): where the right arm's bones point, in the body's space.
const HOLD := {"UpperArm.R": Vector3(-0.15, -0.96, 0.12), "LowerArm.R": Vector3(0.12, 0.3, 0.95),
	"Wrist.R": Vector3(0.05, 0.35, 0.93)}

## How fast the ground must pass, in m/s, for each model's feet not to skate: measured from its clips.
const STRIDE := {
	"characters/worker.tscn": {"Walk": 1.06, "Run": 2.34},
	"characters/traveller.tscn": {"Walk": 1.32, "Run": 2.99},
}
## How fast the server moves people: a tile per 600 ms walking, two running.
const GROUND_SPEED := {"Walk": 1.0 / 0.6, "Run": 2.0 / 0.6}

## Standing still means working until this is cleared.
var working := false
## Nothing worn in the working hand is shown: it holds a tool just now (`work_tools.gd`).
var empty_handed := false:
	set(value):
		empty_handed = value
		_show_in_hand()
## The model is a thing rather than a person (a spot on the water): no clips, and it sits low.
var still := false

## What has been worked out once and holds for everyone dressed alike: repainted materials, and bodies and heads
## with their triangles sorted out. Going through a mesh's triangles takes some 20 ms, too much for every person.
static var _paints := {}  # [material, colour, shine] -> material
static var _sleeved := {}  # [mesh, its paint, colour] -> mesh
static var _heads := {}  # [mesh, its paint, brim, shaven, dropped] -> mesh
static var _sorted := {}  # [mesh, surface, which] -> the indices kept; the same whatever the colours

static var _scenes := {}  # model path -> its scene; kept, or each person dressed alike reads it from disk again

static func _scene(model: String) -> PackedScene:
	if not _scenes.has(model):
		_scenes[model] = load("res://models/" + model)
	return _scenes[model]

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
var _own := PackedStringArray()  # what this person wears whatever is put on them
var _drop := PackedStringArray()  # materials of the head left out, such as a hat the build is modelled with
var _shaven := false
var _hold: Hold
var _build := ""
var _pose := ""  # the clip library of the pose held while standing (`life.gd`), "" for none
var _pose_speed := 1.0
var _pose_name := ""
var _pose_seat := 0.0
var _pose_tall := 0.0
var _ease: Tween

## `coat` repaints the jacket (the traveller's two greens on the body, not the backpack); null leaves it alone.
func setup(model: String, coat: Variant = null) -> bool:
	var scene := _scene(model)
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
	# A painted variant says which build it is, and which of the pack's materials to recolour. It may also set `skin`,
	# `shine` (materials that glow), `sleeves`, `drop`, `shave` (no beard), `scale` and `wears` (worn models).
	_build = body.get_meta("build", model)
	_stride = STRIDE.get(_build, {})
	body.scale = Vector3.ONE * float(body.get_meta("scale", 1.0))
	_repaint(body, coat, body.get_meta("paint", {}))
	if body.has_meta("sleeves"):
		_add_sleeves(body, body.get_meta("sleeves"))
	_own = body.get_meta("wears", PackedStringArray())
	_drop = body.get_meta("drop", PackedStringArray())
	_shaven = body.get_meta("shave", false)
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
	wear([])
	return true

## How finely to animate: 0 not at all (nobody sees it), 1 every frame, more is once in that many frames.
var pace := 1:
	set(value):
		if value == pace:
			return
		pace = value
		if _player != null:
			_player.callback_mode_process = AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_IDLE if value == 1 \
					else AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
		elif _creature != null:
			_creature.set_process(value != 0)
var _owed := 0.0

## Call every frame. `turn` spreads those that move only now and then over the frames.
func tend(delta: float, turn: int) -> void:
	if pace == 1 or _player == null:
		return
	_owed += delta
	if pace > 1 and turn % pace == 0:
		_player.advance(_owed)
		_owed = 0.0

## 0 standing, 1 walking, 2 running.
func play(motion: int) -> void:
	if _creature != null:
		_creature.set_motion(motion)
		_clip = CLIPS[motion]
		return
	if motion != 0:
		unpose()
	elif posed():
		return
	var wanted: String = CLIPS[motion]
	if working and motion == 0 and _player != null and _player.has_animation(WORK_CLIP):
		wanted = WORK_CLIP
	if wanted == _clip or _player == null or not _player.has_animation(wanted):
		return
	_clip = wanted
	var speed: float = GROUND_SPEED[wanted] / (_stride[wanted] * _body.scale.y) if _stride.has(wanted) else 1.0
	_player.play(wanted, BLEND_SECONDS, speed)

## The ground passes under the feet at `speed` m/s, below 0 when backing away. 0 is as the clip was made.
func pass_ground(speed: float) -> void:
	if _player == null:
		return
	var usual: float = GROUND_SPEED.get(_clip, 0.0)
	_player.speed_scale = speed / usual if usual > 0.0 and speed != 0.0 else 1.0

func clip() -> String:
	return _clip

## Hold a pose of `life_shapes.gd` while standing, the body moved by `shift` (in this node's space) to sit where the
## seat is, `tall` metres to the crown. `from` (0 to 1) and `speed` keep two people from moving in step.
func pose(named: String, seat: float, shift: Vector3, tall: float, speed: float, from: float) -> bool:
	var skeletons := _body.find_children("*", "Skeleton3D", true, false) if _body != null else []
	if _player == null or _creature != null or skeletons.is_empty():
		return false
	_pose = Shapes.ensure(_player, skeletons[0], _build, named, seat)
	_pose_speed = speed
	_pose_tall = tall
	_pose_name = named
	_pose_seat = seat
	_player.play(_pose + "/loop", BLEND_SECONDS * 3.0, speed)
	_player.seek(from * Shapes.LENGTH, false)
	_clip = CLIPS[0]
	_move_body(shift)
	return true

func unpose() -> void:
	if _pose.is_empty():
		return
	_pose = ""
	_clip = ""
	_move_body(Vector3.ZERO)
	play(0)

func pose_name() -> String:
	return _pose_name if posed() else ""

func posed() -> bool:
	return not _pose.is_empty()

func lying() -> bool:
	return _pose.begins_with("life_sleep")

func has_break(gap: String) -> bool:
	return posed() and Shapes.breaks(_pose_name, gap)

func take_break(gap: String) -> void:
	Shapes.ensure_break(_player, skeleton(), _pose_name, _pose_seat, gap)
	_player.play(_pose + "/" + gap, 0.3, _pose_speed)

func resume() -> void:
	if posed():
		_player.play(_pose + "/loop", 0.4, _pose_speed)

func _move_body(to: Vector3) -> void:
	if _ease != null:
		_ease.kill()
		_ease = null
	if _body.position.is_equal_approx(to):
		return
	_ease = create_tween()
	_ease.tween_property(_body, "position", to, BLEND_SECONDS * 2.0)

func build() -> String:
	return _build

func size_factor() -> float:
	return _body.scale.y if _body != null else 1.0

func skeleton() -> Skeleton3D:
	var found := _body.find_children("*", "Skeleton3D", true, false) if _body != null else []
	return found[0] if not found.is_empty() else null

## How tall it stands, in metres: a person, unless its model says otherwise.
func height() -> float:
	if still:
		return 0.35
	if _body == null:
		return HEIGHT
	if posed():
		return _pose_tall
	return _body.get_meta("height", HEIGHT) * _body.scale.y + (HOLD_HEADROOM if _hold != null else 0.0)

## Dress in these worn models (paths under `client/models/`), and nothing else but the person's own `wears`. A model's metadata says which `bone`
## carries it, or which `body_part` of the build it brings out, and what a hat does to `hair`: `trim` above its `brim`,
## or `hide` it all. A model is placed in its bone's own space, unless it is `fitted` to the body (see `_bind_of`), or
## the hand is to `hold` it upright.
func wear(models: Array) -> void:
	for holder: Node in _pieces:
		holder.free()
	_pieces.clear()
	if _hold != null:
		_hold.free()
		_hold = null
	for part: String in SPARE_PARTS:
		_set_part(part, false)
	var skeletons := _body.find_children("*", "Skeleton3D", true, false)
	var brim := INF
	var waiting: Array = Array(_own) + models
	var again := {}  # model -> the bone its second one hangs on
	for model: String in waiting:
		var scene := _scene(model)
		if scene == null or skeletons.is_empty():
			continue
		var piece: Node3D = scene.instantiate()
		if piece.has_meta("body_part"):
			_set_part(piece.get_meta("body_part"), true)
			piece.free()
			continue
		var skeleton: Skeleton3D = skeletons[0]
		# A pair names a second bone in `also` (`work gloves`): the same model is hung there on its own turn.
		var on: String = again.get(model, piece.get_meta("bone", ""))
		if piece.has_meta("also") and not again.has(model):
			again[model] = piece.get_meta("also")
			waiting.append(model)
		var bone := skeleton.find_bone(on)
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
		elif piece.get_meta("hold", false) and _hold == null:
			_hold = Hold.new()
			_hold.pose(skeleton, _bind_of)
			skeleton.add_child(_hold)
			# Upright in the raised hand, whatever way the hand is turned; its grip in the palm.
			piece.transform = Transform3D(_hold.bases[piece.get_meta("bone")].inverse(), Vector3(0.0, 0.08, 0.0))
		holder.add_child(piece)
		# A visor's shadow falls inside its owner's; only what stands clear of the body has one worth drawing.
		if not (piece.get_meta("hold", false) or piece.get_meta("bone", "") == "Hips"):
			for part: GeometryInstance3D in piece.find_children("*", "GeometryInstance3D", true, false):
				part.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		_pieces.append(holder)
		match piece.get_meta("hair", ""):
			"trim": brim = minf(brim, piece.get_meta("brim"))
			"hide": brim = -INF
	_trim_hair(brim)
	_show_in_hand()
	for skeleton: Skeleton3D in skeletons:
		Merge.dress(skeleton, _build)
	if seen_through != null:
		for part: GeometryInstance3D in _body.find_children("*", "GeometryInstance3D", true, false):
			part.material_overlay = seen_through

func _show_in_hand() -> void:
	for holder: BoneAttachment3D in _pieces:
		if holder.bone_name == "Wrist.R" and not holder.get_child(0).has_meta("glove"):
			holder.visible = not empty_handed

## Drawn over the body and all it wears where something hides it (`seen_through.gdshader`); null for none.
var seen_through: Material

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
			count += (Merge.arrays(mesh, i)[Mesh.ARRAY_INDEX] as PackedInt32Array).size() / 3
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
	return material != null and material.resource_name in HAIR

## Leave out the hair that is wholly above `brim` metres (`INF`: none), the beard of the shaven and what is dropped.
func _trim_hair(brim: float) -> void:
	if _head == null:
		return
	if brim == INF and _drop.is_empty() and not _shaven:
		_head.mesh = _head_mesh
		for i in _head_paint.size():
			_head.set_surface_override_material(i, _head_paint[i])
		return
	var source := _head_mesh as ArrayMesh
	var key := [source, _head_paint, brim, _shaven, _drop]
	if not _heads.has(key):
		_heads[key.duplicate(true)] = _cut_head(source, brim)
	_head.mesh = _heads[key]
	for i in _head.mesh.get_surface_count():
		_head.set_surface_override_material(i, null)

func _cut_head(source: ArrayMesh, brim: float) -> ArrayMesh:
	var trimmed := ArrayMesh.new()
	for i in source.get_surface_count():
		var label := source.surface_get_material(i).resource_name
		if label in _drop:
			continue
		var indices: PackedInt32Array = Merge.arrays(source, i)[Mesh.ARRAY_INDEX]
		if _is_hair(source, i):
			var shaven := _shaven
			indices = _sort(source, i, ["hair", brim, shaven], func(a: Vector3, b: Vector3, c: Vector3) -> bool:
				# The beard is the hair low on the front of the face.
				var beard := maxf(a.y, maxf(b.y, c.y)) < 1.69 and (a.z + b.z + c.z) / 3.0 > 0.07
				return minf(a.y, minf(b.y, c.y)) < brim and not (shaven and beard))
		var painted: Material = _head_paint[i]
		_add_surface(trimmed, source, i, indices, painted if painted != null else source.surface_get_material(i))
	return trimmed

## The indices of a surface's triangles whose three corners `keep` says yes to.
func _triangles(mesh: Mesh, surface: int, keep: Callable) -> PackedInt32Array:
	var arrays := Merge.arrays(mesh, surface)
	var points: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
	var indices: PackedInt32Array = arrays[Mesh.ARRAY_INDEX]
	var kept := PackedInt32Array()
	for t in range(0, indices.size(), 3):
		if keep.call(points[indices[t]], points[indices[t + 1]], points[indices[t + 2]]):
			kept.append_array(indices.slice(t, t + 3))
	return kept

## `_triangles`, worked out once for each surface and each thing asked of it (`which`).
func _sort(mesh: Mesh, surface: int, which: Array, keep: Callable) -> PackedInt32Array:
	var key := [mesh, surface, which]
	if not _sorted.has(key):
		_sorted[key] = _triangles(mesh, surface, keep)
	return _sorted[key]

## Copy some triangles of a skinned surface into `into`, unless there are none.
func _add_surface(into: ArrayMesh, from: ArrayMesh, surface: int, indices: PackedInt32Array, material: Material) -> void:
	if indices.is_empty():
		return
	var arrays := Merge.arrays(from, surface).duplicate()
	arrays[Mesh.ARRAY_INDEX] = indices
	into.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays, [], {},
		from.surface_get_format(surface) & Mesh.ARRAY_FLAG_USE_8_BONE_WEIGHTS)
	into.surface_set_material(into.get_surface_count() - 1, material)
	into.surface_set_name(into.get_surface_count() - 1, from.surface_get_material(surface).resource_name)

## Cloth over the bare arms: the skin from shoulder to wrist becomes a sleeve of this colour.
func _add_sleeves(body: Node3D, color: Color) -> void:
	var sleeve := func(a: Vector3, b: Vector3, c: Vector3) -> bool:
		var across := absf(a.x + b.x + c.x) / 3.0
		return across > SLEEVE_FROM and across < SLEEVE_TO
	for mesh: MeshInstance3D in body.find_children("*_Body", "MeshInstance3D", true, false):
		var source := mesh.mesh as ArrayMesh
		var worn := range(source.get_surface_count()).map(mesh.get_surface_override_material)
		var key := [source, worn, color]
		if _sleeved.has(key):
			mesh.mesh = _sleeved[key]
			for i in mesh.mesh.get_surface_count():
				mesh.set_surface_override_material(i, null)
			continue
		var dressed := ArrayMesh.new()
		for i in source.get_surface_count():
			var material := source.surface_get_material(i)
			var painted := mesh.get_surface_override_material(i)
			painted = painted if painted != null else material
			if material.resource_name != "Skin":
				_add_surface(dressed, source, i, Merge.arrays(source, i)[Mesh.ARRAY_INDEX], painted)
				continue
			_add_surface(dressed, source, i, _sort(source, i, ["arm", false], func(a: Vector3, b: Vector3, c: Vector3) -> bool:
				return not sleeve.call(a, b, c)), painted)
			var cloth: BaseMaterial3D = painted.duplicate()
			cloth.albedo_color = color
			_add_surface(dressed, source, i, _sort(source, i, ["arm", true], sleeve), cloth)
		_sleeved[key] = dressed
		mesh.mesh = dressed
		for i in dressed.get_surface_count():
			mesh.set_surface_override_material(i, null)

func _repaint(body: Node3D, coat: Variant, paint: Dictionary) -> void:
	var shine: Dictionary = body.get_meta("shine", {})
	for mesh: MeshInstance3D in body.find_children("*", "MeshInstance3D", true, false):
		for i in mesh.mesh.get_surface_count():
			var material := mesh.mesh.surface_get_material(i) as BaseMaterial3D
			if material == null:
				continue
			var color: Variant = null
			if paint.has(material.resource_name):
				color = paint[material.resource_name]
			elif material.resource_name == "Skin":
				color = body.get_meta("skin", SKIN)
			elif coat != null and mesh.name.ends_with("Body"):
				if material.resource_name == "LightGreen":
					color = coat
				elif material.resource_name == "Green":
					color = (coat as Color).darkened(0.3)
			if color == null and not shine.has(material.resource_name):
				continue
			var key := [material, color, shine.get(material.resource_name)]
			if not _paints.has(key):
				var painted: BaseMaterial3D = material.duplicate()
				if color != null:
					painted.albedo_color = color
				if shine.has(material.resource_name):
					painted.emission_enabled = true
					painted.emission = shine[material.resource_name]
					painted.emission_energy_multiplier = SHINE_ENERGY
				_paints[key] = painted
			mesh.set_surface_override_material(i, _paints[key])

## Holds the right arm up over whatever the clip does with it, so a thing in the hand stays upright.
class Hold extends SkeletonModifier3D:
	## Bone name to the way it is turned in the skeleton's space.
	var bases := {}

	func pose(skeleton: Skeleton3D, bind_of: Callable) -> void:
		for name: String in HOLD:
			var rest: Transform3D = bind_of.call(skeleton, skeleton.find_bone(name))
			var basis := rest.affine_inverse().basis.orthonormalized()
			bases[name] = Basis(Quaternion(basis.y, (HOLD[name] as Vector3).normalized())) * basis

	func _process_modification_with_delta(_delta: float) -> void:
		var skeleton := get_skeleton()
		for name: String in bases:  # from the shoulder down
			var bone := skeleton.find_bone(name)
			var origin := skeleton.get_bone_global_pose(bone).origin
			skeleton.set_bone_global_pose(bone, Transform3D(bases[name], origin))
