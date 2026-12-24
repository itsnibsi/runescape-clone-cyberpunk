extends RefCounted
## The working things people hold that are more than `life.gd`'s few: how each is built and where it sits.

const Shapes := preload("res://scripts/life_shapes.gd")
const NAMES := ["sack", "rod", "sickle", "shears", "mower", "panel"]
## What the upper body does while a load goes along on a walk.
const CARRIES := {"mower": "push", "sack": "carry", "paper": "read"}
const UPPER := ["Abdomen", "Torso", "Chest", "Neck", "Head", "Shoulder.L", "UpperArm.L", "LowerArm.L", "Wrist.L",
	"Shoulder.R", "UpperArm.R", "LowerArm.R", "Wrist.R"]

static var _walks := {}  # build + pose -> AnimationLibrary

## Once `player` is walking, have it walk with the arms held as `CARRIES` says: only the legs walk.
static func walk(player: AnimationPlayer, skeleton: Skeleton3D, build: String, load: String) -> void:
	if player == null or skeleton == null or not CARRIES.has(load) or player.current_animation != "Walk":
		return
	var pose: String = CARRIES[load]
	var name := "haul_" + pose
	if not player.has_animation_library(name):
		var key := build + "|" + pose
		if not _walks.has(key):
			var library := AnimationLibrary.new()
			library.add_animation("walk", _carried(player.get_animation("Walk"), skeleton, pose))
			_walks[key] = library
		player.add_animation_library(name, _walks[key])
	player.play(name + "/walk", 0.15, player.get_playing_speed())

## The walk with everything above the hips held still in `pose`, the arms reaching from where the walk has the hips.
static func _carried(walking: Animation, skeleton: Skeleton3D, pose: String) -> Animation:
	var out := walking.duplicate() as Animation
	var path := ""
	for track in out.get_track_count():
		var bone := skeleton.find_bone(out.track_get_path(track).get_concatenated_subnames())
		if bone < 0:
			continue
		path = String(out.track_get_path(track).get_concatenated_names())
		if out.track_get_type(track) == Animation.TYPE_ROTATION_3D:
			skeleton.set_bone_pose_rotation(bone, out.rotation_track_interpolate(track, 0.0))
		elif out.track_get_type(track) == Animation.TYPE_POSITION_3D:
			skeleton.set_bone_pose_position(bone, out.position_track_interpolate(track, 0.0))
	var shape: Dictionary = Shapes._shape(pose, 0.0, 0.0, "")
	Shapes._turn(skeleton, "Abdomen", Basis(Vector3.RIGHT, shape.pitch + shape.spine))
	for side: String in ["L", "R"]:
		var low := side.to_lower()
		var way := 1.0 if side == "L" else -1.0
		Shapes._reach(skeleton, ["UpperArm." + side, "LowerArm." + side, "Wrist." + side], shape["hand_" + low],
				shape.get("elbow_" + low, Vector3(way * 0.8, -1.0, -0.6)))
	for name: String in UPPER:
		var bone := skeleton.find_bone(name)
		if bone < 0:
			continue
		var at := NodePath(path + ":" + name)
		var track := out.find_track(at, Animation.TYPE_ROTATION_3D)
		if track >= 0:
			out.remove_track(track)
		track = out.add_track(Animation.TYPE_ROTATION_3D)
		out.track_set_path(track, at)
		out.rotation_track_insert_key(track, 0.0, skeleton.get_bone_pose_rotation(bone))
	out.loop_mode = Animation.LOOP_LINEAR
	return out

static func make(thing: Node3D, name: String, part: Callable) -> void:
	var wood := Color(0.36, 0.25, 0.15)
	var steel := Color(0.55, 0.57, 0.6)
	var cloth := Color(0.66, 0.55, 0.36)
	match name:
		"sack":  # full, tied at the neck
			part.call(thing, _box(0.44, 0.3, 0.28), Vector3.ZERO, cloth)
			part.call(thing, _box(0.36, 0.38, 0.22), Vector3.ZERO, cloth.darkened(0.08))
			part.call(thing, _box(0.1, 0.1, 0.1), Vector3(0.26, 0.02, 0.0), cloth.darkened(0.25))
		"rod":  # a taped pole along +y from the grip, a reel, and the line hanging from its tip (`hold`)
			part.call(thing, _stick(0.024, 0.8), Vector3(0.0, 0.2, 0.0), wood)
			part.call(thing, _stick(0.016, 1.1), Vector3(0.0, 1.15, 0.0), Color(0.62, 0.58, 0.42))
			part.call(thing, _stick(0.06, 0.05), Vector3(0.0, 0.1, 0.055), steel)
			for y: float in [0.55, 1.2]:
				part.call(thing, _stick(0.028, 0.06), Vector3(0.0, y, 0.0), Color(0.62, 0.16, 0.1))
			var line := Node3D.new()
			line.position = Vector3(0.0, 1.7, 0.0)
			thing.add_child(line)
			part.call(line, _box(0.008, 1.9, 0.008), Vector3(0.0, -0.95, 0.0), Color(0.75, 0.8, 0.82))
			part.call(line, _box(0.06, 0.08, 0.06), Vector3(0.0, -1.9, 0.0), Color(0.8, 0.22, 0.12))
		"sickle":
			part.call(thing, _stick(0.02, 0.2), Vector3(0.0, 0.02, 0.0), wood)
			part.call(thing, _box(0.045, 0.22, 0.012), Vector3(0.04, 0.22, 0.0), steel)
			part.call(thing, _box(0.2, 0.045, 0.012), Vector3(0.13, 0.33, 0.0), steel)
		"shears":
			for side: float in [-1.0, 1.0]:
				part.call(thing, _box(0.03, 0.3, 0.012), Vector3(side * 0.035, 0.2, 0.0), steel)
				part.call(thing, _stick(0.018, 0.16), Vector3(side * 0.07, 0.0, 0.0), Color(0.6, 0.16, 0.1))
		"panel":  # a solar panel flat on the ground, its frame pale
			part.call(thing, _box(1.0, 0.04, 0.62), Vector3(0.0, 0.05, 0.72), Color(0.6, 0.62, 0.64))
			for x: float in [-0.32, 0.0, 0.32]:
				part.call(thing, _box(0.28, 0.05, 0.54), Vector3(x, 0.055, 0.72), Color(0.07, 0.11, 0.24))
		"mower":  # stands on the ground ahead, its handle up to the hands
			part.call(thing, _box(0.52, 0.2, 0.46), Vector3(0.0, 0.17, 0.78), Color(0.62, 0.18, 0.1))
			part.call(thing, _box(0.24, 0.14, 0.24), Vector3(0.0, 0.34, 0.8), Color(0.16, 0.17, 0.18))
			for x: float in [-0.29, 0.29]:
				for z: float in [0.6, 0.96]:
					part.call(thing, _box(0.07, 0.16, 0.16), Vector3(x, 0.08, z), Color(0.08, 0.08, 0.08))
				part.call(thing, _box(0.025, 0.95, 0.025), Vector3(x * 0.8, 0.6, 0.47), steel)
			for bar: Node3D in [thing.get_child(thing.get_child_count() - 1), thing.get_child(thing.get_child_count() - 4)]:
				bar.rotation.x = -0.62
			part.call(thing, _box(0.5, 0.035, 0.035), Vector3(0.0, 0.98, 0.2), Color(0.1, 0.1, 0.1))

## Put `thing` where it belongs this frame. `hand` and `other` are the right and left hands, in the skeleton's space.
static func hold(thing: Node3D, name: String, hand: Vector3, other: Vector3) -> void:
	var along := Vector3.UP
	match name:
		"mower":
			thing.position = Vector3.ZERO
		"sack":
			thing.position = (hand + other) * 0.5 + Vector3(0.0, -0.02, 0.1)
		"panel":  # pulled out and laid on the ground ahead
			thing.position = Vector3.ZERO
		"rod":
			along = Vector3(-0.3, 0.72, 0.62)
			thing.position = hand
		"sickle":
			along = Vector3(0.25, 0.35, 0.9)
			thing.position = hand
		"shears":
			along = Vector3(0.0, 0.25, 1.0)
			thing.position = (hand + other) * 0.5
	thing.quaternion = Quaternion(Vector3.UP, along.normalized())
	if name == "rod":  # whatever way the rod leans, its line hangs straight
		(thing.get_child(thing.get_child_count() - 1) as Node3D).quaternion = thing.quaternion.inverse()
	thing.visible = true

static func _box(x: float, y: float, z: float) -> BoxMesh:
	var mesh := BoxMesh.new()
	mesh.size = Vector3(x, y, z)
	return mesh

static func _stick(radius: float, length: float) -> CylinderMesh:
	var mesh := CylinderMesh.new()
	mesh.bottom_radius = radius
	mesh.top_radius = radius
	mesh.height = length
	mesh.radial_segments = 6
	mesh.rings = 1
	return mesh
