extends Node3D
## Phase 1 look test for the market town (`docs/vision.md`): one street corner at real scale, at 7 pm in the rain.
## Not part of the game: no server, no collision, no saves. Run it with
##   godot --path client res://dev/street_corner.tscn
## Click to walk (Shift runs), drag with the right button to look around, scroll to zoom, R toggles the rain, Esc quits.
## `-- --shot=<absolute.png>` saves a frame and quits; `--walk=x,z` sets off for that spot first.

const Character := preload("res://scripts/character.gd")
const PEOPLE := ["worker", "traveller", "hauler", "clerk", "fisher", "medic", "shopkeeper", "watcher"]

var _camera := Camera3D.new()
var _yaw := 0.62
var _pitch := 0.50
var _distance := 31.0
var _target := Vector3(1, 2.2, -5)
var _rain: GPUParticles3D
var _walkers: Array = []  # {node, path: Curve3D, at, speed}
var _rng := RandomNumberGenerator.new()
## The game's own speeds (a tile per 600 ms, two running), so real streets can be felt at them.
const WALK_SPEED := 1.0 / 0.6
const RUN_SPEED := 2.0 / 0.6
## Half the footprint of each kind of house, in metres, for not walking through them.
const FOOTPRINTS := {"house_shop_ochre": Vector2(4.6, 3.9), "house_shop_teal": Vector2(3.85, 3.65),
	"house_bone": Vector2(4.1, 3.65), "house_clay": Vector2(5.35, 4.15)}
var _player: Node3D
var _goal: Variant = null
var _speed := WALK_SPEED
var _walls: Array = []  # [world-to-house Transform3D, half footprint]

func _ready() -> void:
	_rng.seed = 7
	_sky()
	_ground()
	_town()
	_clutter()
	_landmark()
	_people()
	_weather()
	_player = Character.new()
	add_child(_player)
	_player.setup("characters/traveller.tscn", Color(0.66, 0.32, 0.12))
	_player.wear([])
	_player.position = Vector3(1, 0.06, 0.5)
	add_child(_camera)
	_camera.fov = 42.0
	_camera.far = 1500.0
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("--view="):
			var v := arg.trim_prefix("--view=").split_floats(",")
			_yaw = v[0]
			_pitch = v[1]
			_distance = v[2]
			if v.size() >= 6:
				_target = Vector3(v[3], v[4], v[5])
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("--walk="):
			var to := arg.trim_prefix("--walk=").split_floats(",")
			_goal = Vector3(to[0], 0.06, to[1])
			_speed = RUN_SPEED
		if arg.begins_with("--shot="):
			_shoot(arg.trim_prefix("--shot="))

func _shoot(path: String) -> void:
	await get_tree().create_timer(4.0).timeout
	await RenderingServer.frame_post_draw
	var error := get_viewport().get_texture().get_image().save_png(path)
	print("CORNER_SHOT:%s %s fps %d" % [path, error_string(error), Engine.get_frames_per_second()])
	get_tree().quit(0 if error == OK else 1)

func _sky() -> void:
	var env := Environment.new()
	env.background_mode = Environment.BG_SKY
	var sky := ProceduralSkyMaterial.new()
	sky.sky_top_color = Color(0.07, 0.09, 0.15)
	sky.sky_horizon_color = Color(0.36, 0.25, 0.24)
	sky.ground_horizon_color = Color(0.20, 0.16, 0.17)
	sky.ground_bottom_color = Color(0.05, 0.05, 0.06)
	env.sky = Sky.new()
	env.sky.sky_material = sky
	env.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	env.ambient_light_energy = 1.1
	env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	env.ssao_enabled = true
	env.ssao_intensity = 2.5
	env.ssr_enabled = true
	env.glow_enabled = true
	env.glow_intensity = 0.55
	env.glow_bloom = 0.08
	env.fog_enabled = true
	env.fog_light_color = Color(0.22, 0.20, 0.25)
	env.fog_density = 0.0042
	env.fog_sky_affect = 0.35
	var world := WorldEnvironment.new()
	world.environment = env
	add_child(world)
	var sun := DirectionalLight3D.new()
	sun.rotation = Vector3(-0.24, 2.3, 0)
	sun.light_color = Color(0.95, 0.55, 0.42)
	sun.light_energy = 0.55
	sun.shadow_enabled = true
	add_child(sun)

func _flat(color: Color, roughness: float) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = color
	m.roughness = roughness
	return m

func _slab(at: Vector3, size: Vector3, turn: float, material: Material) -> void:
	var mesh := BoxMesh.new()
	mesh.size = size
	mesh.material = material
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.position = at
	node.rotation.y = turn
	add_child(node)

func _ground() -> void:
	_slab(Vector3(0, -0.5, 0), Vector3(900, 1, 900), 0.0, _flat(Color(0.11, 0.115, 0.09), 0.95))
	var wet := _flat(Color(0.085, 0.085, 0.095), 0.38)
	# Two streets meeting off square, and a widening where the stalls stand.
	_slab(Vector3(0, 0.02, 0), Vector3(96, 0.06, 9.0), 0.10, wet)
	_slab(Vector3(3, 0.025, -20), Vector3(8.0, 0.06, 58), -0.19, wet)
	_slab(Vector3(1.5, 0.03, 1.0), Vector3(24, 0.06, 17), 0.04, wet)
	# Paving: flags of uneven tone and height over the wet base, thinning out away from the square.
	var flag_mesh := BoxMesh.new()
	var stone := _flat(Color.WHITE, 0.42)
	stone.vertex_color_use_as_albedo = true
	flag_mesh.material = stone
	var flags: Array[Transform3D] = []
	var tones: Array[Color] = []
	for i in 88 * 68:
		var cell := Vector2(i % 88, i / 88)
		var at := Vector2(-34, -44) + cell * 0.8 + Vector2(0.4 * (int(cell.y) % 2), 0) \
			+ Vector2(_rng.randf_range(-0.07, 0.07), _rng.randf_range(-0.07, 0.07))
		var on_main := absf(at.y + at.x * -0.10) < 4.4
		var on_side := at.y < 0 and absf(at.x - 3.0 - (at.y + 20.0) * -0.19) < 3.9
		var on_square := absf(at.x - 1.5) < 12.0 and absf(at.y - 1.0) < 8.4
		if not (on_main or on_side or on_square) or _rng.randf() < 0.04:
			continue
		var size := Vector3(_rng.randf_range(0.7, 0.78), 0.05, _rng.randf_range(0.7, 0.78))
		var basis := Basis(Vector3.UP, _rng.randf_range(-0.05, 0.05)).scaled_local(size)
		flags.append(Transform3D(basis, Vector3(at.x, _rng.randf_range(0.055, 0.075), at.y)))
		var t := _rng.randf_range(0.065, 0.098)
		tones.append(Color(t * 1.05, t, t * 0.98))
	var multi := MultiMesh.new()
	multi.transform_format = MultiMesh.TRANSFORM_3D
	multi.use_colors = true
	multi.mesh = flag_mesh
	multi.instance_count = flags.size()
	for i in flags.size():
		multi.set_instance_transform(i, flags[i])
		multi.set_instance_color(i, tones[i])
	var paving := MultiMeshInstance3D.new()
	paving.multimesh = multi
	add_child(paving)
	var puddle := _flat(Color(0.16, 0.14, 0.15), 0.04)
	puddle.metallic = 0.85
	for i in 26:
		var mesh := CylinderMesh.new()
		mesh.top_radius = _rng.randf_range(0.5, 1.7)
		mesh.bottom_radius = mesh.top_radius
		mesh.height = 0.02
		mesh.radial_segments = 11
		mesh.material = puddle
		var node := MeshInstance3D.new()
		node.mesh = mesh
		node.position = Vector3(_rng.randf_range(-24, 26), 0.105, _rng.randf_range(-7, 7))
		node.scale.z = _rng.randf_range(0.4, 0.8)
		node.rotation.y = _rng.randf() * TAU
		add_child(node)

func _place(model: String, at: Vector3, turn: float) -> void:
	var scene: PackedScene = load("res://models/town/%s.glb" % model)
	if scene == null:
		push_error("no model " + model)
		return
	var node: Node3D = scene.instantiate()
	node.position = at
	node.rotation.y = turn
	add_child(node)

func _light(at: Vector3, color: Color, energy: float, reach: float) -> void:
	var light := OmniLight3D.new()
	light.position = at
	light.light_color = color
	light.light_energy = energy
	light.omni_range = reach
	add_child(light)

func _town() -> void:
	# Kit models face +Z in Godot. No two buildings share an angle, and the building line wanders.
	var houses := [
		["house_shop_ochre", Vector3(-9.5, 0, -10.2), 0.13],
		["house_bone", Vector3(-19.6, 0, -9.0), 0.04],
		["house_shop_teal", Vector3(13.4, 0, -11.6), -0.11],
		["house_clay", Vector3(24.6, 0, -9.6), 0.06],
		["house_shop_teal", Vector3(-15.5, 0, 12.4), PI - 0.07],
		["house_clay", Vector3(16.8, 0, 14.0), PI + 0.17],
		["house_bone", Vector3(10.5, 0, -26.0), -PI / 2 - 0.2],
		["house_shop_ochre", Vector3(-6.5, 0, -27.5), PI / 2 - 0.16],
		["house_clay", Vector3(13.8, 0, -39.0), -PI / 2 - 0.23],
		["house_shop_teal", Vector3(-9.0, 0, -40.5), PI / 2 - 0.12],
	]
	for h: Array in houses:
		_place(h[0], h[1], h[2])
		_walls.append([Transform3D(Basis(Vector3.UP, h[2]), h[1]).affine_inverse(), FOOTPRINTS[h[0]]])
		var front: Vector3 = Basis(Vector3.UP, h[2]) * Vector3(0, 2.3, 5.2)
		_light(h[1] + front, Color(1.0, 0.6, 0.28), 2.4, 7.5)
	var stalls := [
		["stall_red", Vector3(-5.6, 0, 3.4), PI + 0.3],
		["stall_gold", Vector3(-0.6, 0, 6.0), PI - 0.08],
		["stall_blue", Vector3(5.6, 0, 4.9), PI - 0.42],
		["stall_gold", Vector3(8.6, 0, -2.6), -0.55],
	]
	for s: Array in stalls:
		_place(s[0], s[1], s[2])
		var lamp: Vector3 = Basis(Vector3.UP, s[2]) * Vector3(0, 1.75, 0.7)
		_light(s[1] + lamp, Color(1.0, 0.62, 0.25), 3.0, 6.0)
	var lamps := [[Vector3(-13, 0, 4.4), PI], [Vector3(2.5, 0, -5.6), 0.1], [Vector3(19, 0, 5.6), PI],
		[Vector3(7.4, 0, -24), -PI / 2], [Vector3(-2.2, 0, -37), PI / 2]]
	for l: Array in lamps:
		_place("lamp_tall", l[0], l[1])
		_light(l[0] + Basis(Vector3.UP, l[1]) * Vector3(0, 7.0, 1.5), Color(1.0, 0.55, 0.18), 7.0, 17.0)

## What makes it somebody's street: bulbs strung across it, barrels and crates against the walls, smoke.
func _clutter() -> void:
	var bulb := _flat(Color(1.0, 0.75, 0.4), 1.0)
	bulb.emission_enabled = true
	bulb.emission = Color(1.0, 0.62, 0.25)
	bulb.emission_energy_multiplier = 2.2
	var strings := [[Vector3(-9, 5.6, -6.0), Vector3(-1, 4.6, 6.4)], [Vector3(12, 5.8, -7.4), Vector3(6, 4.4, 6.0)],
		[Vector3(-3.0, 5.4, -23), Vector3(8.0, 5.6, -25)], [Vector3(-4.6, 5.2, -33), Vector3(9.4, 5.4, -36)],
		[Vector3(-15, 5.0, -5.0), Vector3(-13, 5.2, 8.2)]]
	for line: Array in strings:
		for i in 15:
			var t := (i + 0.5) / 15.0
			var at: Vector3 = (line[0] as Vector3).lerp(line[1], t) - Vector3(0, 0.9 * sin(t * PI), 0)
			var mesh := SphereMesh.new()
			mesh.radius = 0.075
			mesh.height = 0.15
			mesh.radial_segments = 6
			mesh.rings = 3
			mesh.material = bulb
			var node := MeshInstance3D.new()
			node.mesh = mesh
			node.position = at
			add_child(node)
		_light((line[0] as Vector3).lerp(line[1], 0.5) - Vector3(0, 1.2, 0), Color(1.0, 0.65, 0.3), 1.6, 8.0)
	var paints := [Color(0.34, 0.10, 0.06), Color(0.10, 0.20, 0.26), Color(0.28, 0.20, 0.07), Color(0.20, 0.14, 0.08)]
	for group: Vector3 in [Vector3(-4.4, 0, -5.6), Vector3(9.0, 0, -6.4), Vector3(-14.2, 0, -4.6), Vector3(19.6, 0, -4.8),
			Vector3(-10.0, 0, 7.6), Vector3(12.0, 0, 8.6), Vector3(7.4, 0, -20), Vector3(-1.6, 0, -31)]:
		for i in _rng.randi_range(3, 6):
			var at := group + Vector3(_rng.randf_range(-1.4, 1.4), 0, _rng.randf_range(-0.7, 0.7))
			if _rng.randf() < 0.5:
				var mesh := CylinderMesh.new()
				mesh.top_radius = 0.29
				mesh.bottom_radius = 0.29
				mesh.height = 0.88
				mesh.radial_segments = 10
				mesh.material = _flat(paints.pick_random(), 0.6)
				var node := MeshInstance3D.new()
				node.mesh = mesh
				node.position = at + Vector3(0, 0.47, 0)
				add_child(node)
			else:
				var side := _rng.randf_range(0.45, 0.75)
				_slab(at + Vector3(0, side / 2.0 + 0.05, 0), Vector3.ONE * side, _rng.randf() * 1.5,
					_flat(Color(0.22, 0.15, 0.08).lightened(_rng.randf() * 0.12), 0.9))
	for stack: Vector3 in [Vector3(-5.7, 9.3, -11.6), Vector3(16.6, 9.0, -13.2), Vector3(-19.0, 9.2, 13.6)]:
		var smoke := GPUParticles3D.new()
		smoke.amount = 40
		smoke.lifetime = 6.0
		smoke.preprocess = 6.0
		smoke.position = stack
		var process := ParticleProcessMaterial.new()
		process.direction = Vector3(0.45, 1, 0.1)
		process.spread = 9.0
		process.initial_velocity_min = 0.7
		process.initial_velocity_max = 1.3
		process.gravity = Vector3(0.22, 0.12, 0)
		process.scale_min = 0.7
		process.scale_max = 1.8
		var fade := Gradient.new()
		fade.set_color(0, Color(0.45, 0.42, 0.45, 0.22))
		fade.set_color(1, Color(0.45, 0.42, 0.45, 0.0))
		var ramp := GradientTexture1D.new()
		ramp.gradient = fade
		process.color_ramp = ramp
		smoke.process_material = process
		var puff := SphereMesh.new()
		puff.radius = 0.55
		puff.height = 1.1
		puff.radial_segments = 8
		puff.rings = 4
		var material := StandardMaterial3D.new()
		material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		material.vertex_color_use_as_albedo = true
		material.roughness = 1.0
		puff.material = material
		smoke.draw_pass_1 = puff
		add_child(smoke)

## A stand-in for the thing nobody understands: a broken arc of hull, a third of a kilometre tall, out in the haze.
func _landmark() -> void:
	var hull := _flat(Color(0.075, 0.075, 0.095), 0.7)
	var centre := Vector3(-210, -70, -520)
	var radius := 330.0
	for i in 22:
		if i in [8, 16]:
			continue
		var a := 0.12 + i * 0.094
		var mesh := BoxMesh.new()
		mesh.size = Vector3(_rng.randf_range(46, 58), _rng.randf_range(30, 40), _rng.randf_range(60, 95))
		mesh.material = hull
		var node := MeshInstance3D.new()
		node.mesh = mesh
		node.position = centre + Vector3(cos(a) * radius, sin(a) * radius, _rng.randf_range(-12, 12))
		node.rotation = Vector3(_rng.randf_range(-0.08, 0.08), 0.35, a + PI / 2)
		add_child(node)
		if i == 12:
			var lit := _flat(Color(1.0, 0.75, 0.45), 1.0)
			lit.emission_enabled = true
			lit.emission = Color(1.0, 0.62, 0.28)
			lit.emission_energy_multiplier = 4.0
			lit.disable_fog = true
			_slab(node.position + Vector3(8, -6, 52), Vector3(5, 3, 3), 0.0, lit)

func _people() -> void:
	for i in 16:
		var person: Node3D = Character.new()
		add_child(person)
		if not person.setup("characters/%s.tscn" % PEOPLE[i % PEOPLE.size()]):
			person.queue_free()
			continue
		if i < 11:
			var path := Curve3D.new()
			var z := _rng.randf_range(-3.6, 3.6)
			path.add_point(Vector3(-34, 0.06, z - 3.4))
			path.add_point(Vector3(0, 0.06, z))
			path.add_point(Vector3(38, 0.06, z + 3.8))
			var backwards := i % 2 == 1
			person.play(1)
			_walkers.append({"node": person, "path": path, "at": _rng.randf() * path.get_baked_length(),
				"speed": _rng.randf_range(1.2, 1.6) * (-1.0 if backwards else 1.0)})
		else:
			var spot: Vector3 = [Vector3(-5.2, 0.06, 1.7), Vector3(-0.3, 0.06, 4.2), Vector3(4.9, 0.06, 3.1),
				Vector3(7.2, 0.06, -1.6), Vector3(-9.0, 0.06, -5.2)][i - 11]
			person.position = spot
			person.rotation.y = _rng.randf() * TAU
			person.play(0)

func _weather() -> void:
	_rain = GPUParticles3D.new()
	_rain.amount = 5000
	_rain.lifetime = 1.1
	_rain.preprocess = 1.0
	_rain.position = Vector3(0, 24, -6)
	_rain.visibility_aabb = AABB(Vector3(-50, -30, -50), Vector3(100, 40, 100))
	var process := ParticleProcessMaterial.new()
	process.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	process.emission_box_extents = Vector3(42, 1, 42)
	process.direction = Vector3(0.08, -1, 0.03)
	process.spread = 2.0
	process.initial_velocity_min = 21.0
	process.initial_velocity_max = 27.0
	process.gravity = Vector3(0, -6, 0)
	process.particle_flag_align_y = true
	_rain.process_material = process
	var streak := BoxMesh.new()
	streak.size = Vector3(0.012, 0.55, 0.012)
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	material.albedo_color = Color(0.72, 0.76, 0.88, 0.22)
	streak.material = material
	_rain.draw_pass_1 = streak
	add_child(_rain)

func _process(delta: float) -> void:
	for walker: Dictionary in _walkers:
		var path: Curve3D = walker.path
		var length := path.get_baked_length()
		walker.at = fposmod(walker.at + walker.speed * delta, length)
		var here := path.sample_baked(walker.at)
		var ahead := path.sample_baked(clampf(walker.at + signf(walker.speed) * 0.3, 0.0, length))
		walker.node.position = here
		if here.distance_squared_to(ahead) > 0.0001:
			walker.node.rotation.y = atan2(ahead.x - here.x, ahead.z - here.z)
	_walk_player(delta)
	var away := Vector3(sin(_yaw) * cos(_pitch), sin(_pitch), cos(_yaw) * cos(_pitch))
	_camera.look_at_from_position(_target + away * _distance, _target)

func _blocked(at: Vector3) -> bool:
	for wall: Array in _walls:
		var local: Vector3 = (wall[0] as Transform3D) * at
		if absf(local.x) < wall[1].x and absf(local.z) < wall[1].y:
			return true
	return false

func _walk_player(delta: float) -> void:
	if _goal == null:
		_player.play(0)
		return
	var left: Vector3 = _goal - _player.position
	left.y = 0.0
	var step := minf(_speed * delta, left.length())
	var move := left.normalized() * step
	# Slide along a wall rather than stopping dead against it.
	for way: Vector3 in [move, Vector3(move.x, 0, 0), Vector3(0, 0, move.z)]:
		if way.length_squared() > 1e-8 and not _blocked(_player.position + way):
			_player.position += way
			_player.rotation.y = atan2(way.x, way.z)
			_player.play(2 if _speed > WALK_SPEED else 1)
			_target = _target.lerp(_player.position + Vector3(0, 2.0, 0), 1.0 - exp(-4.0 * delta))
			if left.length() < 0.05:
				_goal = null
			return
	_goal = null

func _click(at: Vector2, run: bool) -> void:
	var hit: Variant = Plane(Vector3.UP, 0.06).intersects_ray(_camera.project_ray_origin(at), _camera.project_ray_normal(at))
	if hit != null:
		_goal = hit
		_speed = RUN_SPEED if run else WALK_SPEED

func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion and event.button_mask & (MOUSE_BUTTON_MASK_RIGHT | MOUSE_BUTTON_MASK_MIDDLE):
		_yaw -= event.relative.x * 0.005
		_pitch = clampf(_pitch + event.relative.y * 0.004, 0.06, 1.35)
	elif event is InputEventMouseButton and event.pressed:
		if event.button_index == MOUSE_BUTTON_LEFT:
			_click(event.position, event.shift_pressed)
		elif event.button_index == MOUSE_BUTTON_WHEEL_UP:
			_distance = maxf(_distance * 0.9, 5.0)
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			_distance = minf(_distance * 1.1, 120.0)
	elif event is InputEventKey and event.pressed and not event.echo:
		if event.keycode == KEY_R:
			_rain.emitting = not _rain.emitting
		elif event.keycode == KEY_ESCAPE:
			get_tree().quit()
