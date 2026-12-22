extends Node3D
## A creature or robot built from parts: each part is its own .glb with its origin at the joint, and this moves them.
## The scenes beside it (written by `tools/blender/neon/machines.py`) list the parts; `set_motion` takes 0 standing,
## 1 walking, 2 running, and the change is blended. Standing still it breathes, looks about, twitches and wags.

const NeonMaterials := preload("res://scripts/neon_materials.gd")

## One dictionary a part: `id`, `mesh` (a .glb), `parent` (an earlier id, or ""), `at` (the joint, from the parent's),
## `role` (body, head, leg, knee, tail, arm, wing, spin, wheel, ram or ""), and what the role needs: `phase` (0 to 1 of a
## stride), `amp` (radians), `lift` (m), `axis` (for spin), `rot` (degrees at rest), and `idle_at` / `idle_rot` for a
## pose held only while standing (a cat sitting, a gull's folded wings).
@export var parts: Array[Dictionary] = []
## Strides a second, in radians: walking and running.
@export var walk_pace := 8.0
@export var run_pace := 13.0
## How far the body rises with each step and rolls from side to side.
@export var bob := 0.025
@export var sway := 0.03
## Forward tilt when running, in radians.
@export var lean := 0.08
## Head goes down to graze in spells while standing.
@export var graze := false
## Where steam puffs from (in the model's own space), and how big.
@export var steam: Array[Vector3] = []
@export var steam_size := 0.3

var _motion := 0
var _move := 0.0
var _run := 0.0
var _time := 0.0
var _phase := 0.0
var _nodes: Array[Node3D] = []
var _rng := RandomNumberGenerator.new()
var _look := Vector2.ZERO
var _look_wanted := Vector2.ZERO
var _look_in := 1.0
var _twitch := 0.0
var _twitch_in := 3.0

func _ready() -> void:
	_rng.randomize()
	_time = _rng.randf() * 30.0
	var by_id := {}
	for part: Dictionary in parts:
		var joint := Node3D.new()
		joint.name = str(part.get("id", "part"))
		joint.position = part.get("at", Vector3.ZERO)
		by_id.get(part.get("parent", ""), self).add_child(joint)
		var mesh := _load(str(part.get("mesh", "")))
		if mesh != null:
			joint.add_child(mesh)
		by_id[part.get("id", "")] = joint
		_nodes.append(joint)
	for at: Vector3 in steam:
		add_child(_puffs(at))
	_pose(0.0)

func set_motion(motion: int) -> void:
	_motion = motion

func _process(delta: float) -> void:
	_time += delta
	var ease := 1.0 - exp(-7.0 * delta)
	_move = lerpf(_move, 1.0 if _motion > 0 else 0.0, ease)
	_run = lerpf(_run, 1.0 if _motion == 2 else 0.0, ease)
	_phase += delta * lerpf(walk_pace, run_pace, _run) * _move
	_look_in -= delta
	if _look_in <= 0.0:
		_look_in = _rng.randf_range(1.4, 4.0)
		_look_wanted = Vector2(_rng.randf_range(-0.6, 0.6), _rng.randf_range(-0.15, 0.2))
		if _rng.randf() < 0.3:
			_look_wanted = Vector2.ZERO
	_look = _look.lerp(_look_wanted * (1.0 - _move), 1.0 - exp(-5.0 * delta))
	_twitch_in -= delta
	if _twitch_in <= 0.0:
		_twitch_in = _rng.randf_range(2.5, 7.0)
		_twitch = 1.0
	_twitch = maxf(_twitch - delta * 3.0, 0.0)
	_pose(delta)

## Every part's place and turn for this moment.
func _pose(delta: float) -> void:
	var jerk := sin(_twitch * 22.0) * _twitch
	var still := 1.0 - _move
	for i in _nodes.size():
		var part := parts[i]
		var node := _nodes[i]
		var at: Vector3 = part.get("at", Vector3.ZERO)
		var turn: Vector3 = part.get("rot", Vector3.ZERO)
		at = (part.get("idle_at", at) as Vector3).lerp(at, _move)
		turn = (part.get("idle_rot", turn) as Vector3).lerp(turn, _move)
		turn = turn * (PI / 180.0)
		var amp: float = part.get("amp", 0.0)
		var step: float = _phase + float(part.get("phase", 0.0)) * TAU
		match str(part.get("role", "")):
			"body":
				var breath := sin(_time * 2.1)
				at.y += absf(sin(_phase)) * bob * (1.0 + _run) * _move + breath * 0.006 * still
				turn.z += sin(_phase) * sway * _move
				turn.x += lean * _run + jerk * 0.015 * still
				node.scale = Vector3.ONE * (1.0 + breath * 0.012 * still)
			"head":
				turn.y += _look.x + jerk * 0.12 * still
				turn.x += _look.y + sin(_phase * 2.0) * amp * _move + sin(_time * 1.3) * 0.02 * still
				if graze:
					var down := still if sin(_time * 0.31) > -0.1 else 0.0
					var wanted := down * (0.9 + sin(_time * 7.0) * 0.06)
					var held: float = node.get_meta("graze", 0.0)
					held = lerpf(held, wanted, 1.0 - exp(-3.0 * delta))
					node.set_meta("graze", held)
					turn.x += held
					turn.y *= 1.0 - held
			"leg":
				turn.x += sin(step) * amp * (1.0 + 0.45 * _run) * _move
				at.y += maxf(-cos(step), 0.0) * float(part.get("lift", 0.0)) * _move
			"knee":
				turn.x += maxf(-cos(step), 0.0) * amp * _move
			"tail":
				var wag := float(part.get("wag", 2.0))
				turn.y += sin(_time * wag - float(part.get("phase", 0.0)) * TAU) * amp * (0.5 + 0.5 * still)
				turn.x += jerk * amp * 0.6 * still + sin(_phase * 2.0) * 0.08 * _move
			"arm":
				var reach := pow(maxf(sin(_time * 0.9 + float(part.get("phase", 0.0)) * TAU), 0.0), 6.0)
				turn.x += sin(step) * amp * _move - reach * amp * 1.4 * still + sin(_time * 1.7) * 0.03
				turn.y += sin(_time * 2.6) * reach * amp * still
			"wing":
				var burst := still if sin(_time * 0.47) > 0.9 else 0.0
				var held: float = node.get_meta("open", 0.0)
				held = lerpf(held, maxf(burst, _move), 1.0 - exp(-8.0 * delta))
				node.set_meta("open", held)
				var rest: Vector3 = part.get("idle_rot", turn)
				var open: Vector3 = part.get("rot", Vector3.ZERO)
				turn = rest.lerp(open, held) * (PI / 180.0)
				turn.z += sin(_time * 13.0) * amp * held * float(part.get("side", 1.0))
			"spin":
				var axis: Vector3 = part.get("axis", Vector3.UP)
				var angle: float = node.get_meta("angle", 0.0)
				angle = fmod(angle + delta * lerpf(float(part.get("idle_speed", 2.0)), float(part.get("speed", 8.0)), _move), TAU)
				node.set_meta("angle", angle)
				node.basis = Basis(axis, angle)
				node.position = at
				continue
			"wheel":
				turn.x += _phase * amp
			"ram":
				var lunge := pow(maxf(sin(_time * 1.1), 0.0), 8.0) * still + maxf(sin(_phase), 0.0) * _run
				at.z += lunge * amp + jerk * 0.03
				turn.y += _look.x * 0.4
				turn.x += sin(_phase * 2.0) * 0.04 * _move - lunge * 0.12
		node.position = at
		node.rotation = turn

## The part's mesh: the imported scene if there is one, else read straight from the file (the workbench).
func _load(path: String) -> Node3D:
	if path.is_empty():
		return null
	if ResourceLoader.exists(path):
		var packed := load(path) as PackedScene
		if packed != null:
			return packed.instantiate() as Node3D
	var document := GLTFDocument.new()
	var state := GLTFState.new()
	if document.append_from_file(ProjectSettings.globalize_path(path), state) != OK:
		push_warning("walker: no part %s" % path)
		return null
	var node := document.generate_scene(state) as Node3D
	if node != null:
		NeonMaterials.apply(node)
	return node

## A slow leak of steam: soft pale puffs that rise, grow and thin out.
func _puffs(at: Vector3) -> CPUParticles3D:
	var soft := GradientTexture2D.new()
	soft.gradient = Gradient.new()
	soft.gradient.set_color(0, Color(1, 1, 1, 1))
	soft.gradient.set_color(1, Color(1, 1, 1, 0))
	soft.fill = GradientTexture2D.FILL_RADIAL
	soft.fill_from = Vector2(0.5, 0.5)
	soft.fill_to = Vector2(0.5, 0.0)
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	material.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	material.vertex_color_use_as_albedo = true
	material.albedo_texture = soft
	var quad := QuadMesh.new()
	quad.size = Vector2.ONE * steam_size
	quad.material = material
	var puffs := CPUParticles3D.new()
	puffs.position = at
	puffs.mesh = quad
	puffs.amount = 14
	puffs.lifetime = 2.0
	puffs.preprocess = 2.0
	puffs.local_coords = false
	puffs.direction = Vector3.UP
	puffs.spread = 14.0
	puffs.gravity = Vector3(0.1, 0.25, 0.0)
	puffs.initial_velocity_min = 0.3
	puffs.initial_velocity_max = 0.55
	var grow := Curve.new()
	grow.add_point(Vector2(0.0, 0.35))
	grow.add_point(Vector2(1.0, 1.6))
	puffs.scale_amount_curve = grow
	var fade := Gradient.new()
	fade.set_color(0, Color(0.6, 0.64, 0.68, 0.18))
	fade.set_color(1, Color(0.6, 0.64, 0.7, 0.0))
	puffs.color_ramp = fade
	return puffs
