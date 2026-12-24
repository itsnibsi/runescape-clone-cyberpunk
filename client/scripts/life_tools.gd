extends RefCounted
## The working things people hold that are more than `life.gd`'s few: how each is built and where it sits.

const Shapes := preload("res://scripts/life_shapes.gd")
const NAMES := ["sack", "rod", "sickle", "shears", "mower", "panel", "board", "torch", "spreader", "lance", "hand_line",
	"longline_rig", "eel_trap", "cage_pot", "fish_net", "drift_trawl"]
## The player's gear for the water: the item's own model in the hands, its line out to the water (`work_tools.gd`).
const WATER := ["hand_line", "longline_rig", "eel_trap", "cage_pot", "fish_net", "drift_trawl"]
## Of those, the ones whose line runs from a short stout stick.
const STICK := ["hand_line", "longline_rig"]
## How large each item model is in the hand, and how far its length is turned from +x.
const SIZE := {"hand_line": 2.1, "longline_rig": 1.25, "eel_trap": 1.35, "cage_pot": 1.15, "fish_net": 1.2,
	"drift_trawl": 1.15, "torch": 1.25, "spreader": 1.8, "lance": 1.6}
const TURNED := {"eel_trap": 30.0, "cage_pot": 20.0, "spreader": 28.0, "lance": 40.0}
const ITEMS := "res://models/neon/items/%s.glb"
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
	if name in WATER:
		var gear := _item(name, name)
		gear.name = "gear"
		thing.add_child(gear)
		if name in STICK:
			var stick := Node3D.new()
			stick.quaternion = Quaternion(Vector3.UP, Vector3(-0.68, 0.55, 0.48).normalized())
			thing.add_child(stick)
			part.call(stick, _stick(0.05, 0.9), Vector3(0.0, 0.32, 0.0), Color(0.8, 0.68, 0.42))
			part.call(stick, _stick(0.055, 0.14), Vector3(0.0, -0.03, 0.0), Color(0.32, 0.2, 0.12))
			var tip := Node3D.new()
			tip.name = "tip"
			tip.position = Vector3(0.0, 0.77, 0.0)
			stick.add_child(tip)
		return
	if name == "spreader" or name == "lance":  # along +y from the grip, as `hold` turns things
		var pivot := Node3D.new()
		# The spreader is rolled so its jaws open up and down, not forward into what it is opening.
		var roll := Basis(Vector3.UP, PI / 2.0) if name == "spreader" else Basis.IDENTITY
		pivot.basis = roll * Basis(Vector3.BACK, PI / 2.0)
		thing.add_child(pivot)
		var model := _item("hydraulic_spreader" if name == "spreader" else "thermal_lance", name)
		model.position.x += -0.15 if name == "spreader" else -0.15
		pivot.add_child(model)
		if name == "lance":  # its tip, burning
			_fire(thing, part, 0.6, Color(1.0, 0.7, 0.3), 1.8)
		return
	var wood := Color(0.36, 0.25, 0.15)
	var steel := Color(0.55, 0.57, 0.6)
	var cloth := Color(0.66, 0.55, 0.36)
	match name:
		"board":  # a number held to the chest, big enough to read across a pen
			part.call(thing, _box(0.5, 0.34, 0.03), Vector3.ZERO, Color(0.86, 0.84, 0.76))
			for x: float in [-0.12, 0.02, 0.14]:
				part.call(thing, _box(0.06, 0.2, 0.036), Vector3(x, 0.0, 0.0), Color(0.07, 0.07, 0.08))
		"sack":  # full, tied at the neck
			part.call(thing, _box(0.44, 0.3, 0.28), Vector3.ZERO, cloth)
			part.call(thing, _box(0.36, 0.38, 0.22), Vector3.ZERO, cloth.darkened(0.08))
			part.call(thing, _box(0.1, 0.1, 0.1), Vector3(0.26, 0.02, 0.0), cloth.darkened(0.25))
		"rod":  # a taped pole along +y from the grip, a reel, and the line hanging from its tip (`hold`)
			part.call(thing, _stick(0.045, 0.8), Vector3(0.0, 0.2, 0.0), wood)
			part.call(thing, _stick(0.032, 1.1), Vector3(0.0, 1.15, 0.0), Color(0.8, 0.72, 0.5))
			part.call(thing, _stick(0.06, 0.05), Vector3(0.0, 0.1, 0.055), steel)
			for y: float in [0.55, 1.2]:
				part.call(thing, _stick(0.052, 0.06), Vector3(0.0, y, 0.0), Color(0.62, 0.16, 0.1))
			var line := Node3D.new()
			line.position = Vector3(0.0, 1.7, 0.0)
			thing.add_child(line)
			part.call(line, _box(0.012, 1.9, 0.012), Vector3(0.0, -0.95, 0.0), Color(0.75, 0.8, 0.82))
			part.call(line, _box(0.06, 0.08, 0.06), Vector3(0.0, -1.9, 0.0), Color(0.8, 0.22, 0.12))
		"sickle":
			part.call(thing, _stick(0.02, 0.2), Vector3(0.0, 0.02, 0.0), wood)
			part.call(thing, _box(0.045, 0.22, 0.012), Vector3(0.04, 0.22, 0.0), steel)
			part.call(thing, _box(0.2, 0.045, 0.012), Vector3(0.13, 0.33, 0.0), steel)
		"shears":
			for side: float in [-1.0, 1.0]:
				part.call(thing, _box(0.03, 0.3, 0.012), Vector3(side * 0.035, 0.2, 0.0), steel)
				part.call(thing, _stick(0.018, 0.16), Vector3(side * 0.07, 0.0, 0.0), Color(0.6, 0.16, 0.1))
		"torch":  # the bag's two bottles stood at the feet, a hose up to the brass torch in the hand
			var bottles := _item("cutting_torch", name)
			bottles.name = "bottles"
			thing.add_child(bottles)
			var hand := Node3D.new()
			hand.name = "hand"
			thing.add_child(hand)
			part.call(hand, _stick(0.05, 0.2), Vector3(0.0, 0.0, 0.0), Color(0.16, 0.16, 0.17))
			part.call(hand, _stick(0.036, 0.36), Vector3(0.0, 0.27, 0.0), Color(0.82, 0.62, 0.26))
			part.call(hand, _box(0.12, 0.07, 0.12), Vector3(0.0, 0.13, 0.0), Color(0.82, 0.62, 0.26))
			_fire(hand, part, 0.52, Color(0.45, 0.7, 1.0), 1.4)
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
		"board":
			thing.position = (hand + other) * 0.5 + Vector3(0.0, 0.1, 0.07)
		"rod":
			along = Vector3(-0.3, 0.72, 0.62)
			thing.position = hand
		"torch":
			var torch: Node3D = thing.find_child("hand", false, false)
			torch.position = hand
			torch.quaternion = Quaternion(Vector3.UP, Vector3(0.25, -0.35, 0.9).normalized())
			var bottles: Node3D = thing.find_child("bottles", false, false)
			bottles.position = Vector3(-0.55, 0.12, 0.05)
			thing.visible = true
			_flicker(torch)
			return
		"spreader":
			along = Vector3(-0.72, -0.68, 0.12)
			thing.position = (hand + other) * 0.5
		"lance":
			along = Vector3(-0.8, -0.35, 0.48)
			thing.position = hand
		"hand_line", "longline_rig", "eel_trap", "cage_pot", "fish_net", "drift_trawl":
			var gear: Node3D = thing.find_child("gear", false, false)
			if name in STICK:  # the stick in the right hand, the gear in the left
				thing.position = hand
				gear.position = other - hand + Vector3(0.06, 0.02, 0.04)
				gear.rotation.x = -0.7
			else:
				thing.position = (hand + other) * 0.5 + Vector3(0.0, 0.0, 0.08)
			thing.visible = true
			return
		"sickle":
			along = Vector3(0.25, 0.35, 0.9)
			thing.position = hand
		"shears":
			along = Vector3(0.0, 0.25, 1.0)
			thing.position = (hand + other) * 0.5
	thing.quaternion = Quaternion(Vector3.UP, along.normalized())
	_flicker(thing)
	if name == "rod":  # whatever way the rod leans, its line hangs straight
		(thing.get_child(thing.get_child_count() - 1) as Node3D).quaternion = thing.quaternion.inverse()
	thing.visible = true

static func _flicker(held: Node3D) -> void:
	var flame: Node3D = held.find_child("flame", false, false)
	if flame != null:
		var t := Time.get_ticks_msec()
		flame.scale = Vector3.ONE * (0.8 + 0.4 * absf(sin(t * 0.031) * sin(t * 0.017)))

## The item model `file`, its middle at the origin, sized and turned for holding as `name`.
static func _item(file: String, name: String) -> Node3D:
	var holder := Node3D.new()
	var model: Node3D = load(ITEMS % file).instantiate()
	var turned := Basis(Vector3.UP, -deg_to_rad(TURNED.get(name, 0.0))) * Basis.from_scale(Vector3.ONE * SIZE[name])
	var box := AABB()
	var first := true
	for mesh: MeshInstance3D in model.find_children("*", "MeshInstance3D", true, false):
		var within := mesh.get_aabb()
		var node: Node3D = mesh
		while node != model:
			within = node.transform * within
			node = node.get_parent()
		box = within if first else box.merge(within)
		first = false
	model.transform = Transform3D(turned, -(turned * box.get_center()))
	holder.add_child(model)
	return holder

## A small flame `up` the tool, with the light it throws, flickered by `flicker`.
static func _fire(thing: Node3D, part: Callable, up: float, color: Color, strength: float) -> void:
	var flame := Node3D.new()
	flame.name = "flame"
	flame.position = Vector3(0.0, up, 0.0)
	thing.add_child(flame)
	part.call(flame, _box(0.09, 0.24, 0.09), Vector3(0.0, 0.09, 0.0), color, true)
	part.call(flame, _box(0.16, 0.09, 0.16), Vector3.ZERO, Color(1.0, 0.95, 0.8), true)
	var light := OmniLight3D.new()
	light.light_color = color.lerp(Color(1.0, 0.6, 0.3), 0.4)
	light.light_energy = strength
	light.omni_range = 2.8
	light.distance_fade_enabled = true
	light.distance_fade_begin = 40.0
	flame.add_child(light)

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
