extends RefCounted
## Poses the character pack does not have, built on its skeleton and baked into ordinary animations, so a sitting
## person costs what a standing one does. A pose says where the hips, hands and feet are, in the body's space (metres of
## the unscaled build: +z ahead, +x to the left, floor at 0); two-bone solving places the knees and elbows over the
## `Idle` clip, which keeps the breathing. `life.gd` decides who takes which.

const BASE := "Idle"
const LENGTH := 5.0  # three turns of Idle, so a loop closes on itself
const RATE := 10.0  # keys a second
const BREAK_SECONDS := 3.2
const BODY_Y := 0.834  # where Idle carries the `Body` bone
const ANKLE := Vector3(0.0, 0.08, 0.004)  # above a `Foot` bone, which lies on the floor under it
## Poses whose hands and head are free for a short break: a look round, a scratch.
const BREAKS := ["look_l", "look_r", "scratch"]
const NO_SCRATCH := ["eat", "read", "watch", "peer", "carry", "hammer", "sweep", "stir", "sleep", "sit_eat", "sit_cards", "lean_rail", "work", "warm", "smoke", "crouch", "fish", "reap", "push", "sit_doze", "cut"]

static var _libraries := {}  # build + pose + seat -> AnimationLibrary

## The clips for `pose` on this body, the loop baked if it was not yet: `life_<pose>_<cm>/loop`. `seat` is the seat's
## height in the build's metres (0 none). A break is baked when first taken (`ensure_break`), so arriving costs less.
static func ensure(player: AnimationPlayer, skeleton: Skeleton3D, build: String, pose: String, seat: float) -> String:
	var name := "life_%s_%d" % [pose, roundi(seat * 100.0)]
	if player.has_animation_library(name):
		return name
	var key := build + "|" + name
	if not _libraries.has(key):
		var library := AnimationLibrary.new()
		var idle := player.get_animation(BASE)
		library.add_animation("loop", _bake(skeleton, idle, pose, seat, ""))
		_libraries[key] = library
	player.add_animation_library(name, _libraries[key])
	return name

## Whether `pose` breaks off that way.
static func breaks(pose: String, gap: String) -> bool:
	return pose != "sleep" and (gap != "scratch" or not pose in NO_SCRATCH)

## Bake the break `gap` of an ensured pose, if it was not yet.
static func ensure_break(player: AnimationPlayer, skeleton: Skeleton3D, pose: String, seat: float, gap: String) -> void:
	var library := player.get_animation_library("life_%s_%d" % [pose, roundi(seat * 100.0)])
	if not library.has_animation(gap):
		library.add_animation(gap, _bake(skeleton, player.get_animation(BASE), pose, seat, gap))

## Whether `ensure` would have to bake: that is a few ms, so only one body a frame does it.
static func baked(build: String, pose: String, seat: float) -> bool:
	return _libraries.has(build + "|life_%s_%d" % [pose, roundi(seat * 100.0)])

static func _bake(skeleton: Skeleton3D, idle: Animation, pose: String, seat: float, gap: String) -> Animation:
	var seconds := LENGTH if gap.is_empty() else BREAK_SECONDS
	var out := Animation.new()
	out.length = seconds
	out.loop_mode = Animation.LOOP_LINEAR if gap.is_empty() else Animation.LOOP_NONE
	var bones := {}  # bone -> [position track, rotation track] of Idle, -1 where it has none
	var path := ""
	for track in idle.get_track_count():
		var where := idle.track_get_path(track)
		var kind := idle.track_get_type(track)
		if kind != Animation.TYPE_POSITION_3D and kind != Animation.TYPE_ROTATION_3D:
			continue
		path = String(where.get_concatenated_names())
		var bone := skeleton.find_bone(where.get_concatenated_subnames())
		if bone < 0:
			continue
		if not bones.has(bone):
			bones[bone] = [-1, -1]
		bones[bone][0 if kind == Animation.TYPE_POSITION_3D else 1] = track
	for name: String in ["Body", "Abdomen", "Torso", "Chest", "Neck", "Head", "UpperArm.L", "LowerArm.L", "UpperArm.R",
			"LowerArm.R", "Wrist.L", "Wrist.R", "UpperLeg.L", "LowerLeg.L", "UpperLeg.R", "LowerLeg.R", "Foot.L", "Foot.R"]:
		var bone := skeleton.find_bone(name)
		if bone >= 0 and not bones.has(bone):
			bones[bone] = [-1, -1]
	var tracks := {}  # bone -> [position, rotation] in `out`
	for bone: int in bones:
		var at := NodePath(path + ":" + skeleton.get_bone_name(bone))
		var position := out.add_track(Animation.TYPE_POSITION_3D)
		out.track_set_path(position, at)
		var rotation := out.add_track(Animation.TYPE_ROTATION_3D)
		out.track_set_path(rotation, at)
		tracks[bone] = [position, rotation]
	var keys := int(seconds * RATE)
	for k in keys + (0 if gap.is_empty() else 1):
		var t := k / RATE
		for bone: int in bones:
			var rest := skeleton.get_bone_rest(bone)
			var from: Array = bones[bone]
			skeleton.set_bone_pose_position(bone, idle.position_track_interpolate(from[0], fmod(t, idle.length)) if from[0] >= 0 else rest.origin)
			skeleton.set_bone_pose_rotation(bone, idle.rotation_track_interpolate(from[1], fmod(t, idle.length)) if from[1] >= 0 else rest.basis.get_rotation_quaternion())
		_apply(skeleton, _shape(pose, seat, t, gap))
		for bone: int in bones:
			out.position_track_insert_key(tracks[bone][0], t, skeleton.get_bone_pose_position(bone))
			out.rotation_track_insert_key(tracks[bone][1], t, skeleton.get_bone_pose_rotation(bone))
	return out

## Where everything is at `t` seconds of a pose. Absent hands and feet stay as Idle has them.
static func _shape(pose: String, seat: float, t: float, gap: String) -> Dictionary:
	var turn := TAU / LENGTH
	var slow := sin(t * turn)
	var quick := sin(t * turn * 3.0)
	var s := {"body": Vector3(0.0, BODY_Y, 0.027), "pitch": 0.0, "spine": 0.0, "twist": 0.0, "head": Vector2.ZERO}
	match pose:
		"stand":
			s.body.x = 0.018 * slow
			s.head = Vector2(0.03, 0.12 * slow)
		"arms":  # arms crossed, weight on one leg
			s.body.x = 0.025 + 0.008 * slow
			_hands(s, Vector3(-0.07, 1.19, 0.27), Vector3(0.08, 1.15, 0.29))
			s.head = Vector2(0.02 * quick, 0.1 * slow)
		"talk":
			var lift := maxf(0.0, sin(t * turn * 2.0))
			s.twist = 0.08 * slow
			s.body.x = 0.015 * slow
			s["hand_r"] = Vector3(-0.2 - 0.05 * quick, 1.05 + 0.2 * lift, 0.24 + 0.1 * lift)
			s["hand_l"] = Vector3(0.24, 1.02 + 0.07 * maxf(0.0, -slow), 0.14 + 0.08 * maxf(0.0, -slow))
			s.head = Vector2(0.07 * sin(t * turn * 4.0), 0.14 * slow)
		"look_up":
			s.spine = -0.07
			s.head = Vector2(-0.5 - 0.06 * slow, 0.1 * slow)
			_hands(s, Vector3(0.14, 0.98, -0.09), Vector3(-0.14, 0.98, -0.09))  # hands clasped behind
		"wait":  # weight from foot to foot, looking along for it
			s.body.x = 0.03 * slow
			s.head = Vector2(0.0, 0.85 * clampf(sin(t * turn) * 2.0, -1.0, 1.0))
			s["hand_r"] = Vector3(-0.19, 1.04, 0.12)
		"lean":  # back against something, one boot crossed over
			s.pitch = -0.13
			s.body = Vector3(0.0, BODY_Y - 0.025, -0.07)
			_feet(s, Vector3(0.11, 0.1, 0.12), Vector3(0.05, 0.1, 0.24))
			_hands(s, Vector3(-0.07, 1.18, 0.21), Vector3(0.08, 1.14, 0.23))
			s.head = Vector2(0.14, 0.3 * slow)
		"lean_rail":  # forearms on a rail or counter ahead
			s.pitch = 0.3
			s.body = Vector3(0.012 * slow, BODY_Y - 0.03, -0.12)
			_feet(s, Vector3(0.14, 0.1, -0.02), Vector3(-0.14, 0.1, -0.22))
			_hands(s, Vector3(0.02, 1.06, 0.45), Vector3(-0.06, 1.06, 0.43))
			s.head = Vector2(-0.22, 0.3 * slow)
		"warm":
			var rub := 0.025 * sin(t * turn * 9.0) * maxf(0.0, -slow)
			s.pitch = 0.16
			s.body = Vector3(0.0, BODY_Y - 0.03, -0.03)
			_feet(s, Vector3(0.15, 0.1, 0.03), Vector3(-0.15, 0.1, -0.03))
			_hands(s, Vector3(0.09 + 0.035 * maxf(0.0, -slow) * -1.0, 1.12 + rub, 0.45), Vector3(-0.09, 1.12 - rub, 0.45))
			s.head = Vector2(0.12, 0.12 * slow)
		"carry":  # a crate held to the belly, waiting for somebody to say where
			s.pitch = -0.05
			s.body.x = 0.02 * slow
			_hands(s, Vector3(0.17, 1.02 + 0.006 * quick, 0.3), Vector3(-0.17, 1.02 + 0.006 * quick, 0.3))
			s.head = Vector2(0.02, 0.2 * slow)
		"eat":  # standing over a bowl
			var bite := smoothstep(0.0, 0.7, sin(t * turn * 2.0))
			s.spine = 0.08 + 0.04 * bite
			s["hand_l"] = Vector3(0.09, 1.11, 0.27)
			s["hand_r"] = Vector3(-0.08, 1.13, 0.28).lerp(Vector3(-0.04, 1.38, 0.21), bite)
			s.head = Vector2(0.26 - 0.12 * bite, 0.06 * slow)
		"read":  # a paper held up in both hands, gone through again
			s.body.x = 0.015 * slow
			_hands(s, Vector3(0.09, 1.17 + 0.01 * quick, 0.31), Vector3(-0.09, 1.17 + 0.01 * quick, 0.31))
			s.head = Vector2(0.36, 0.07 * slow)
		"watch":  # the wrist brought up to see the time
			s.body.x = 0.02 * slow
			s["hand_l"] = Vector3(-0.02, 1.22 + 0.008 * quick, 0.27)
			s.head = Vector2(0.42, 0.16)
		"peer":  # leaning out to the left to see how far off the front is
			s.body.x = 0.11 + 0.02 * slow
			s.roll = -0.3 - 0.04 * slow
			s.head = Vector2(-0.06, -0.12 + 0.08 * slow)
			_feet(s, Vector3(0.14, 0.08, 0.0), Vector3(-0.1, 0.08, 0.0))
		"work":  # hands busy on something at waist height
			s.pitch = 0.17
			s.twist = 0.06 * slow
			s.body = Vector3(0.012 * slow, BODY_Y - 0.02, -0.04)
			_feet(s, Vector3(0.16, 0.1, 0.04), Vector3(-0.16, 0.1, -0.05))
			_hands(s, Vector3(0.13 + 0.04 * slow, 1.02 + 0.03 * quick, 0.38), Vector3(-0.1 + 0.05 * quick, 1.04, 0.4 + 0.04 * slow))
			s.head = Vector2(0.34, 0.1 * slow)
		"hammer":
			var beat := fposmod(t * 1.0, 1.0)  # up slow, down hard
			var up := smoothstep(0.0, 0.65, beat) if beat < 0.65 else 1.0 - smoothstep(0.65, 0.78, beat)
			s.pitch = 0.2 - 0.07 * up
			s.body = Vector3(0.0, BODY_Y - 0.03, -0.05)
			_feet(s, Vector3(0.17, 0.1, 0.1), Vector3(-0.17, 0.1, -0.1))
			_hands(s, Vector3(0.13, 1.0, 0.4), Vector3(-0.12, 1.0 + 0.42 * up, 0.38 - 0.18 * up))
			s["elbow_r"] = Vector3(-1.0, -0.3, -0.3)
			s.head = Vector2(0.36, -0.05)
		"sweep":
			var swing := sin(t * turn * 3.0)
			s.pitch = 0.22
			s.twist = 0.28 * swing
			s.body = Vector3(0.04 * swing, BODY_Y - 0.035, -0.06)
			_feet(s, Vector3(0.17, 0.1, 0.11), Vector3(-0.16, 0.1, -0.08))
			_hands(s, Vector3(0.02 + 0.14 * swing, 1.22, 0.26), Vector3(-0.08 + 0.2 * swing, 0.98, 0.34))
			s.head = Vector2(0.32, 0.12 * swing)
		"stir":
			var round_and := t * turn * 4.0
			s.pitch = 0.12
			s.body = Vector3(0.015 * slow, BODY_Y - 0.01, -0.02)
			_hands(s, Vector3(0.23, 1.02, 0.25), Vector3(-0.08 + 0.07 * cos(round_and), 1.14, 0.4 + 0.07 * sin(round_and)))
			s.head = Vector2(0.3, 0.3 * clampf(slow * 3.0 - 2.0, 0.0, 1.0))
		"smoke":
			var draw := smoothstep(0.1, 0.4, slow) if t < LENGTH * 0.5 else 0.0
			s.body.x = 0.022
			_hands(s, Vector3(0.0, 1.1, 0.24), Vector3(-0.22, 1.09, 0.19).lerp(Vector3(-0.045, 1.5, 0.21), draw))
			s["elbow_r"] = Vector3(-0.5, -1.0, 0.2)
			s.head = Vector2(-0.14 * clampf(-slow * 2.0, 0.0, 1.0), 0.18 * slow)
		"fish":  # both hands on a rod, waiting
			s.body = Vector3(0.012 * slow, BODY_Y - 0.01, -0.02)
			_feet(s, Vector3(0.15, 0.1, 0.1), Vector3(-0.15, 0.1, -0.08))
			_hands(s, Vector3(0.03, 1.02 + 0.015 * slow, 0.3), Vector3(-0.14, 1.1 + 0.02 * slow, 0.36))
			s.head = Vector2(0.14, 0.1 * slow)
		"cut":  # leaning on a tool that is eating into something ahead
			var shake := sin(t * turn * 11.0)
			s.pitch = 0.34
			s.body = Vector3(0.0, BODY_Y - 0.08, -0.08)
			_feet(s, Vector3(0.17, 0.1, 0.14), Vector3(-0.17, 0.1, -0.18))
			_hands(s, Vector3(0.07, 0.93 + 0.012 * shake, 0.4), Vector3(-0.13, 1.0 + 0.012 * shake, 0.27))
			s.head = Vector2(0.22, 0.05 * slow)
		"reap":  # bent to the crop: the left hand gathers, the right cuts across
			var cut := sin(t * turn * 3.0)
			s.pitch = 0.62
			s.twist = 0.22 * cut
			s.body = Vector3(0.04 * cut, BODY_Y - 0.14, -0.14)
			_feet(s, Vector3(0.2, 0.1, 0.14), Vector3(-0.19, 0.1, -0.1))
			_hands(s, Vector3(0.14, 0.66, 0.52), Vector3(-0.14 + 0.24 * cut, 0.6, 0.46 + 0.05 * cut))
			s.head = Vector2(0.14, 0.1 * cut)
		"push":  # leaning into the handle of something on wheels
			s.pitch = 0.26
			s.body = Vector3(0.012 * slow, BODY_Y - 0.04, -0.14)
			_feet(s, Vector3(0.15, 0.1, -0.02), Vector3(-0.15, 0.1, -0.3))
			_hands(s, Vector3(0.21, 0.98, 0.22), Vector3(-0.21, 0.98, 0.22))
			s.head = Vector2(-0.02, 0.15 * slow)
		"crouch":  # down on the haunches over a job on the ground
			s.pitch = 0.42
			s.body = Vector3(0.0, 0.43, -0.13)
			_feet(s, Vector3(0.18, 0.1, 0.08), Vector3(-0.18, 0.1, -0.1))
			s["knee_l"] = Vector3(0.4, 0.3, 1.0)
			s["knee_r"] = Vector3(-0.4, 0.3, 1.0)
			_hands(s, Vector3(0.14 + 0.04 * slow, 0.56, 0.36), Vector3(-0.07 + 0.06 * quick, 0.6 + 0.04 * maxf(0.0, quick), 0.38))
			s.head = Vector2(0.28, 0.1 * slow)
		"sit_ground":
			s.pitch = -0.06 + 0.02 * slow
			s.spine = 0.08
			s.body = Vector3(0.0, 0.1, -0.05)
			_feet(s, Vector3(-0.1, 0.09, 0.34), Vector3(0.12, 0.09, 0.45))
			s["knee_l"] = Vector3(1.0, 0.7, 0.4)
			s["knee_r"] = Vector3(-1.0, 0.9, 0.4)
			_hands(s, Vector3(0.22, 0.42, 0.28), Vector3(-0.2, 0.4, 0.3))
			s.head = Vector2(0.08, 0.25 * slow)
		"sleep":
			var rise := 0.008 * slow
			s.pitch = -PI / 2.0
			s.body = Vector3(0.0, seat + 0.12, 0.0)
			_feet(s, Vector3(0.14, seat + 0.1, 0.8), Vector3(-0.1, seat + 0.1, 0.79))
			s["knee_l"] = Vector3(0.3, 1.0, 0.0)
			s["knee_r"] = Vector3(-0.1, 1.0, 0.0)
			s["toe_up"] = true
			_hands(s, Vector3(0.0, seat + 0.29 + rise, -0.24), Vector3(-0.26, seat + 0.13, -0.14))
			s["elbow_l"] = Vector3(1.0, 0.1, 0.0)
			s["elbow_r"] = Vector3(-1.0, 0.1, 0.0)
			s.head = Vector2(0.12, 0.45)
		"sit", "sit_talk", "sit_eat", "sit_cards", "sit_work", "sit_doze":
			s.body = Vector3(0.0, seat, 0.0)
			s.spine = 0.05
			_feet(s, Vector3(0.15, 0.1, 0.4), Vector3(-0.14, 0.1, 0.35))
			s["knee_l"] = Vector3(0.25, 0.4, 1.0)
			s["knee_r"] = Vector3(-0.25, 0.4, 1.0)
			_hands(s, Vector3(0.15, seat + 0.22, 0.27), Vector3(-0.15, seat + 0.22, 0.27))
			s.head = Vector2(0.05, 0.25 * slow)
			match pose:
				"sit_talk":
					var lift := maxf(0.0, sin(t * turn * 2.0))
					s["hand_r"] = Vector3(-0.18 - 0.04 * quick, seat + 0.3 + 0.24 * lift, 0.3 + 0.05 * lift)
					s.twist = 0.07 * slow
					s.head = Vector2(0.06 * sin(t * turn * 4.0), 0.22 * slow)
				"sit_eat":
					var bite := smoothstep(0.0, 0.7, sin(t * turn * 2.0))
					s.spine = 0.14 + 0.05 * bite
					s["hand_l"] = Vector3(0.09, seat + 0.42, 0.33)
					s["hand_r"] = Vector3(-0.08, seat + 0.44, 0.34).lerp(Vector3(-0.04, seat + 0.66, 0.24), bite)
					s.head = Vector2(0.26 - 0.1 * bite, 0.0)
				"sit_cards":
					var play := clampf(sin(t * turn) * 3.0 - 2.0, 0.0, 1.0)
					s.spine = 0.14 + 0.08 * play
					s["hand_l"] = Vector3(0.08, seat + 0.45, 0.33)
					s["hand_r"] = Vector3(-0.1, seat + 0.4, 0.34).lerp(Vector3(-0.02, seat + 0.34, 0.5), play)
					s.head = Vector2(0.22, 0.3 * sin(t * turn * 2.0))
				"sit_doze":  # against whatever is behind, chin on chest
					s.pitch = -0.14
					s.spine = 0.1
					_hands(s, Vector3(0.07, seat + 0.14 + 0.01 * slow, 0.24), Vector3(-0.07, seat + 0.13 + 0.01 * slow, 0.25))
					s.head = Vector2(0.6 + 0.04 * slow, 0.3)
				"sit_work":
					s.spine = 0.2
					_hands(s, Vector3(0.1 + 0.03 * slow, seat + 0.34, 0.36), Vector3(-0.08 + 0.05 * quick, seat + 0.36 + 0.03 * quick, 0.36))
					s.head = Vector2(0.34, 0.05 * slow)
	if not gap.is_empty():
		var in_it := smoothstep(0.0, 0.7, t) * (1.0 - smoothstep(BREAK_SECONDS - 0.7, BREAK_SECONDS, t))
		match gap:
			"look_l", "look_r":
				var way := 1.0 if gap == "look_l" else -1.0
				s.head = s.head.lerp(Vector2(-0.05, 0.9 * way), in_it)
				s.twist = lerpf(s.twist, 0.18 * way, in_it)
			"scratch":  # the neck, under the ear
				var head_y: float = s.body.y + 0.72
				var rest: Vector3 = s.get("hand_r", s.body + Vector3(-0.23, 0.17, 0.02))
				s["hand_r"] = rest.lerp(Vector3(-0.13, head_y + 0.02 * sin(t * 22.0), 0.02), in_it)
				s["elbow_r"] = Vector3(-1.0, -0.4, 0.3)
				s.head = s.head.lerp(Vector2(0.1, -0.25), in_it)
	return s

static func _hands(s: Dictionary, left: Vector3, right: Vector3) -> void:
	s["hand_l"] = left
	s["hand_r"] = right

static func _feet(s: Dictionary, left: Vector3, right: Vector3) -> void:
	s["foot_l"] = left
	s["foot_r"] = right

static func _apply(skeleton: Skeleton3D, s: Dictionary) -> void:
	var body := skeleton.find_bone("Body")
	var lean := Basis(Vector3.RIGHT, s.pitch)
	var parent := skeleton.get_bone_global_pose(skeleton.get_bone_parent(body))
	skeleton.set_bone_pose_position(body, parent.affine_inverse() * (s.body as Vector3))
	_turn(skeleton, "Body", lean)
	for name: String in ["Abdomen", "Torso", "Chest"]:
		var roll := Basis(Vector3.BACK, s.get("roll", 0.0) / 3.0)
		_turn(skeleton, name, roll * Basis(Vector3.UP, s.twist / 3.0) * Basis(Vector3.RIGHT, s.spine / 3.0))
	var head: Vector2 = s.head
	for name: String in ["Neck", "Head"]:
		_turn(skeleton, name, Basis(Vector3.UP, head.y / 2.0) * Basis(Vector3.RIGHT, head.x / 2.0))
	for side: String in ["L", "R"]:
		var out := 1.0 if side == "L" else -1.0
		var low := side.to_lower()
		if s.has("hand_" + low):
			_reach(skeleton, ["UpperArm." + side, "LowerArm." + side, "Wrist." + side], s["hand_" + low],
					s.get("elbow_" + low, Vector3(out * 0.8, -1.0, -0.6)))
		# A `Foot` hangs from the root, not the leg: it is put where the ankle is to be, and the leg reaches for it. Every
		# pose solves the legs, or the knees would come apart from the feet once the hips have moved.
		var foot := skeleton.find_bone("Foot." + side)
		var toe := Basis(Vector3.RIGHT, s.pitch) if s.get("toe_up", false) else Basis()
		var ankle := skeleton.get_bone_global_pose(foot).origin + ANKLE
		if s.has("foot_" + low):
			ankle = s["foot_" + low]
			_set_basis(skeleton, foot, Basis(Vector3.UP, out * 0.12) * toe * Basis(Vector3.RIGHT, PI / 2.0))
		var above := skeleton.get_bone_parent(foot)
		var into := skeleton.get_bone_global_pose(above) if above >= 0 else Transform3D.IDENTITY
		skeleton.set_bone_pose_position(foot, into.affine_inverse() * (ankle - toe * ANKLE))
		_reach(skeleton, ["UpperLeg." + side, "LowerLeg." + side, ""], ankle,
				s.get("knee_" + low, Vector3(out * 0.15, 0.0, 1.0)), 0.43)

## Turn a bone (and what hangs from it) by `by`, about its own joint, in the skeleton's space.
static func _turn(skeleton: Skeleton3D, name: String, by: Basis) -> void:
	var bone := skeleton.find_bone(name)
	_set_basis(skeleton, bone, by * skeleton.get_bone_global_pose(bone).basis)

static func _set_basis(skeleton: Skeleton3D, bone: int, basis: Basis) -> void:
	var above := skeleton.get_bone_parent(bone)
	var into := skeleton.get_bone_global_pose(above).basis if above >= 0 else Basis()
	skeleton.set_bone_pose_rotation(bone, (into.orthonormalized().inverse() * basis.orthonormalized()).get_rotation_quaternion())

## Two bones reach for `target` with the joint between them towards `pole`. `end` names the bone past the second one;
## without it, `length` is the second bone's.
static func _reach(skeleton: Skeleton3D, names: Array, target: Vector3, pole: Vector3, length := 0.0) -> void:
	var upper := skeleton.find_bone(names[0])
	var lower := skeleton.find_bone(names[1])
	var root := skeleton.get_bone_global_pose(upper).origin
	var a := skeleton.get_bone_pose_position(lower).length()
	var b := length
	if names[2] != "":
		b = skeleton.get_bone_pose_position(skeleton.find_bone(names[2])).length()
	var to := target - root
	var d := clampf(to.length(), absf(a - b) + 0.001, a + b - 0.001)
	var along := to.normalized()
	var across := (pole - along * pole.dot(along)).normalized()
	var at := (a * a + d * d - b * b) / (2.0 * a * d)
	var joint := root + (along * at + across * sqrt(maxf(0.0, 1.0 - at * at))) * a
	_aim(skeleton, upper, lower, joint - root)
	_aim(skeleton, lower, skeleton.find_bone(names[2]) if names[2] != "" else -1, root + along * d - joint)

## Turn a bone the shortest way so that its length runs along `way`.
static func _aim(skeleton: Skeleton3D, bone: int, child: int, way: Vector3) -> void:
	var pose := skeleton.get_bone_global_pose(bone)
	var run := pose.basis.y
	if child >= 0:
		run = skeleton.get_bone_global_pose(child).origin - pose.origin
	_set_basis(skeleton, bone, Basis(Quaternion(run.normalized(), way.normalized())) * pose.basis.orthonormalized())
