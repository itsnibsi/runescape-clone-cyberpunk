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
## What the layout put where, for `--check` to validate the plan instead of trusting the eye.
var _plan_stalls: Array[Vector3] = []
var _plan_lamps: Array[Vector3] = []
var _plan_supports: Array[Vector3] = []  # everything a cable is allowed to be anchored to
var _plan_cables: Array = []  # [from, to, name, kind]
var _plan_ground_gear: Array[Vector3] = []  # generators and battery banks
var _plan_mode := false
var _env: Environment

func _ready() -> void:
	_rng.seed = 7
	_sky()
	_ground()
	_town()
	_clutter()
	_salvage_pilot()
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
	var check := false
	var shot := ""
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("--walk="):
			var to := arg.trim_prefix("--walk=").split_floats(",")
			_goal = Vector3(to[0], 0.06, to[1])
			_speed = RUN_SPEED
		if arg == "--plan":
			# A true plan view for comparing against the blueprint: orthographic, top-down, evenly lit.
			_plan_mode = true
			_rain.emitting = false
			_camera.projection = Camera3D.PROJECTION_ORTHOGONAL
			_camera.size = 52.0
			_camera.position = Vector3(1, 72, -3)
			_camera.rotation_degrees = Vector3(-90, 0, 0)
			var over := DirectionalLight3D.new()
			over.rotation_degrees = Vector3(-90, 0, 0)
			over.light_energy = 1.6
			over.light_color = Color(0.92, 0.94, 1.0)
			add_child(over)
			if _env != null:
				_env.ambient_light_energy = 1.6
			# The overlays: zones, grid, services and a legend, so the plan shows the rules, not just shapes.
			var layer := CanvasLayer.new()
			add_child(layer)
			var overlay := PlanOverlay.new()
			overlay.stalls = _plan_stalls
			overlay.lamps = _plan_lamps
			overlay.cables = _plan_cables
			overlay.supports = _plan_supports
			overlay.ground_gear = _plan_ground_gear
			layer.add_child(overlay)
		if arg == "--check":
			check = true
		if arg.begins_with("--shot="):
			shot = arg.trim_prefix("--shot=")
	if check:
		_validate()
	if not shot.is_empty():
		_shoot(shot)
	elif check:
		get_tree().quit(0)

## Checks the built layout against the rules the blueprint draws, so a bad placement fails loudly
## instead of being missed in a screenshot.
func _validate() -> void:
	# A two-slot counter (rules, failures): a lambda captures locals by value, but an array's contents are shared.
	var count := [0, 0]
	var report := func(ok: bool, rule: String, detail: String) -> void:
		count[0] += 1
		if not ok:
			count[1] += 1
		print("%s %-22s %s" % ["PASS" if ok else "FAIL", rule, detail])
	# 1. The market row keeps a frontage walk: 3 m or more from every shop front it stands before.
	var houses := [
		[-9.5, -10.2, 9.0, 7.5, 0.13], [-19.6, -9.0, 8.0, 7.0, 0.04], [13.4, -11.6, 7.2, 7.0, -0.11],
		[24.6, -9.6, 10.1, 8.0, 0.06], [-15.5, 12.4, 7.2, 7.0, PI - 0.07], [16.8, 14.0, 10.1, 8.0, PI + 0.17]]
	for i in _plan_stalls.size():
		var nearest := 1e9
		var behind := 0
		for h: Array in houses:
			var local: Vector3 = Transform3D(Basis(Vector3.UP, h[4]), Vector3(h[0], 0, h[1])).affine_inverse() * _plan_stalls[i]
			if absf(local.x) < h[2] / 2.0:
				nearest = minf(nearest, local.z - h[3] / 2.0)
				behind += 1
		var detail := "stall %d clears the shop front by %.1f m" % [i + 1, nearest] if behind > 0 \
			else "stall %d has no shop in front of it" % [i + 1]
		report.call(nearest >= 3.0, "frontage walk", detail)
	# 2. Customer aisle: the row faces the street (north), so its front is z-1.3, and the cart route is 3.2 m or more.
	for i in _plan_stalls.size():
		var aisle := (_plan_stalls[i].z - 1.3) - 3.2
		report.call(aisle >= 2.4, "customer aisle", "stall %d has %.1f m to the cart route" % [i + 1, aisle])
	# 3. Lamps stand out of the market strip and off the stalls.
	for i in _plan_lamps.size():
		var l := _plan_lamps[i]
		var in_strip := l.x > -7.0 and l.x < 6.0 and l.z > 6.8 and l.z < 10.0
		var nearest := 1e9
		for s in _plan_stalls:
			nearest = minf(nearest, l.distance_to(s))
		report.call(not in_strip and nearest >= 2.5, "lamp placement", "lamp %d: in market strip %s, %.1f m to the nearest stall" % [i + 1, in_strip, nearest])
	# 4a. Overhead cable ends are anchored to a support (pole, wall, compound); never left hanging.
	# 4b. Ground runs are ducts: on the ground the whole way, in continuous short segments.
	for c: Array in _plan_cables:
		if c[3] == "ground":
			var on_ground: bool = (c[0] as Vector3).y < 0.25 and (c[1] as Vector3).y < 0.25
			var span: float = (c[0] as Vector3).distance_to(c[1])
			report.call(on_ground and span < 15.0, "ground duct", "%s on the ground %s, %.1f m" % [c[2], on_ground, span])
			continue
		for end: Vector3 in [c[0], c[1]]:
			# Anchored means: on a house wall (within 0.9 m of a front or side face), on the pole, or in the compound.
			var why := ""
			if end.distance_to(Vector3(14.2, 7.1, 7.6)) < 1.2:
				why = "pole"
			for h: Array in houses:
				var local: Vector3 = Transform3D(Basis(Vector3.UP, h[4]), Vector3(h[0], 0, h[1])).affine_inverse() * end
				if absf(local.x) < h[2] / 2.0 + 0.6 and absf(absf(local.z) - h[3] / 2.0) < 0.45 and end.y < 10.5:
					why = "house wall"
			if end.x > -21.0 and end.x < -14.0 and end.z > -5.5 and end.z < -0.5:
				why = "compound"
			report.call(why != "", "cable support", "%s end at (%.1f, %.1f, %.1f): %s" % [c[2], end.x, end.y, end.z,
				why if why != "" else "IN THE AIR"])
	# 5. The generator serves the row it stands by: close enough to cable (1.8-6 m), clear of the cart route.
	for g: Vector3 in _plan_ground_gear:
		var in_route := g.z > 0.5 and g.z < 3.2
		var to_stall := 1e9
		for s in _plan_stalls:
			to_stall = minf(to_stall, g.distance_to(s))
		report.call(not in_route and to_stall >= 1.8 and to_stall <= 6.0, "generator placement",
			"in cart route %s, %.1f m to the nearest stall" % [in_route, to_stall])
	# 6. Stall gaps: 0.8 to 1.2 m between neighbours.
	for i in range(1, _plan_stalls.size()):
		var gap := absf(_plan_stalls[i].x - _plan_stalls[i - 1].x) - 3.0
		report.call(gap >= 0.8 and gap <= 1.2, "stall gap", "stalls %d-%d: %.1f m" % [i, i + 1, gap])
	print("PLAN_CHECK: %s (%d rules, %d failed)" % ["OK" if count[1] == 0 else "FAIL", count[0], count[1]])

func _shoot(path: String) -> void:
	await get_tree().create_timer(4.0).timeout
	await RenderingServer.frame_post_draw
	var error := get_viewport().get_texture().get_image().save_png(path)
	print("CORNER_SHOT:%s %s fps %d" % [path, error_string(error), Engine.get_frames_per_second()])
	get_tree().quit(0 if error == OK else 1)

func _sky() -> void:
	var env := Environment.new()
	_env = env
	env.background_mode = Environment.BG_SKY
	var sky := ProceduralSkyMaterial.new()
	## Cold base light (art-direction pilot step 1): desaturated blue-grey `#2E3B47`, never global orange.
	sky.sky_top_color = Color.html("#1B2530")
	sky.sky_horizon_color = Color.html("#2E3B47")
	sky.ground_horizon_color = Color.html("#232A30")
	sky.ground_bottom_color = Color.html("#14181C")
	env.sky = Sky.new()
	env.sky.sky_material = sky
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color.html("#2E3B47")
	env.ambient_light_energy = 0.95
	env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	env.ssao_enabled = true
	env.ssao_intensity = 2.5
	env.ssr_enabled = true
	env.glow_enabled = true
	env.glow_intensity = 0.4
	env.glow_bloom = 0.05
	env.glow_hdr_threshold = 1.1
	env.fog_enabled = true
	env.fog_light_color = Color.html("#33404C")
	env.fog_density = 0.0042
	env.fog_sky_affect = 0.35
	var world := WorldEnvironment.new()
	world.environment = env
	add_child(world)
	var sun := DirectionalLight3D.new()
	sun.rotation = Vector3(-0.24, 2.3, 0)
	sun.light_color = Color.html("#7E8FA0")
	sun.light_energy = 0.32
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
	## Cold asphalt `#2B3036` settlement ground (step 1); wilderness beyond stays darker charcoal.
	_slab(Vector3(0, -0.5, 0), Vector3(900, 1, 900), 0.0, _flat(Color.html("#20252B"), 0.95))
	var wet := _flat(Color.html("#272D33"), 0.34)
	# The plan in `docs/world/blueprints/market-square.svg`: a 6 m carriageway, a 5 m side lane,
	# and the market footway north of the road. Orthogonal on purpose; the houses carry the angles.
	_slab(Vector3(0, 0.02, 3.5), Vector3(96, 0.06, 6.0), 0.0, wet)
	_slab(Vector3(3.25, 0.025, -16), Vector3(5.0, 0.06, 66), 0.0, wet)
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
		# Footways and carriageway: the paved corridor from the market footway to the south frontage, plus the lane.
		var on_street := at.y > -5.0 and at.y < 9.5
		var on_lane := at.y < 0.5 and absf(at.x - 3.25) < 2.9
		if not (on_street or on_lane) or _rng.randf() < 0.04:
			continue
		var size := Vector3(_rng.randf_range(0.7, 0.78), 0.05, _rng.randf_range(0.7, 0.78))
		var basis := Basis(Vector3.UP, _rng.randf_range(-0.05, 0.05)).scaled_local(size)
		flags.append(Transform3D(basis, Vector3(at.x, _rng.randf_range(0.055, 0.075), at.y)))
		# Low contrast on purpose: it should read as worn asphalt, not a chequerboard of tiles.
		var t := _rng.randf_range(0.86, 1.12)
		var tone := Color.html("#2B3036") * t
		if _rng.randf() < 0.08:
			tone = Color.html("#343A40") * t  # a concrete patch, still cold
		tones.append(tone)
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
	var puddle := _flat(Color.html("#5A6A76"), 0.04)
	puddle.metallic = 0.15
	for i in 26:
		_blob(Vector3(_rng.randf_range(-24, 26), 0.105, _rng.randf_range(0.6, 7.0)), _rng.randf_range(0.5, 1.4), puddle)
	# Pools where the light is, in front of the lit shop and the lit stall.
	for spot: Array in [[Vector3(10.6, 0.106, -6.6), 1.5], [Vector3(-6.2, 0.106, -0.6), 1.2], [Vector3(-9.6, 0.106, 1.4), 1.6]]:
		_blob(spot[0], spot[1], puddle)
	# Oil stains: near-black, irregular, catching a hard specular streak.
	var oil := _flat(Color.html("#1C2023"), 0.18)
	oil.metallic = 0.2
	for spot: Array in [[Vector3(-6.5, 0.108, 3.5), 0.8], [Vector3(2.5, 0.108, 5.5), 1.0],
			[Vector3(8.0, 0.108, 4.5), 0.7], [Vector3(-14.0, 0.108, 3.0), 0.6], [Vector3(1.0, 0.108, 1.8), 0.9]]:
		_blob(spot[0], spot[1], oil, 0.55)

## An irregular flat blob (a puddle, an oil stain): a fan of triangles with a noisy outline,
## so it reads as water sitting in the paving's low spots instead of a scaled disc.
func _blob(at: Vector3, radius: float, material: Material, squash: float = 1.0) -> void:
	var points := _rng.randi_range(11, 15)
	var verts := PackedVector3Array([Vector3.ZERO])
	var outline: Array[Vector2] = []
	for i in points:
		var a := TAU * i / points
		var r := radius * _rng.randf_range(0.55, 1.0)
		outline.append(Vector2(cos(a) * r, sin(a) * r * squash))
	# A second, smaller lobe makes the outline lobed rather than merely jagged.
	var lobe_at := outline[_rng.randi_range(0, points - 1)] * 0.55
	var lobe := radius * _rng.randf_range(0.25, 0.45)
	for p in outline:
		verts.append(Vector3(p.x, 0, p.y))
	verts.append(Vector3(lobe_at.x + lobe, 0, lobe_at.y))
	verts.append(Vector3(lobe_at.x - lobe * 0.4, 0, lobe_at.y - lobe * 0.8))
	var indices := PackedInt32Array()
	for i in points:
		indices.append_array([0, i + 1, (i + 1) % points + 1])
	var last := verts.size() - 1
	var nearest := 0
	for i in points:
		if Vector2(verts[i + 1].x, verts[i + 1].z).distance_to(lobe_at) < Vector2(verts[nearest + 1].x, verts[nearest + 1].z).distance_to(lobe_at):
			nearest = i
	indices.append_array([nearest + 1, last - 1, last])
	var normals := PackedVector3Array()
	normals.resize(verts.size())
	normals.fill(Vector3.UP)
	if material is StandardMaterial3D:
		(material as StandardMaterial3D).cull_mode = BaseMaterial3D.CULL_DISABLED
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = verts
	arrays[Mesh.ARRAY_NORMAL] = normals
	arrays[Mesh.ARRAY_INDEX] = indices
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	mesh.surface_set_material(0, material)
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.position = at
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(node)

func _place(model: String, at: Vector3, turn: float) -> Node3D:
	var scene: PackedScene = load("res://models/town/%s.glb" % model)
	if scene == null:
		push_error("no model " + model)
		return null
	var node: Node3D = scene.instantiate()
	node.position = at
	node.rotation.y = turn
	add_child(node)
	return node

## A salvage-kit prop (the `.tscn` wrapper where one exists, so its light comes with it).
func _place_salvage(name: String, at: Vector3, turn: float, scl: float = 1.0) -> Node3D:
	var path := "res://models/salvage/%s.tscn" % name
	if not ResourceLoader.exists(path):
		path = "res://models/salvage/%s.glb" % name
	var scene: PackedScene = load(path)
	if scene == null:
		push_error("no salvage model " + name)
		return null
	var node: Node3D = scene.instantiate()
	node.position = at
	node.rotation.y = turn
	node.scale = Vector3.ONE * scl
	add_child(node)
	return node

func _salvage_child(node: Node3D, model: String, at: Vector3, turn: float = 0.0, scl: float = 1.0) -> Node3D:
	var path := "res://models/salvage/%s.tscn" % model
	if not ResourceLoader.exists(path):
		path = "res://models/salvage/%s.glb" % model
	var scene: PackedScene = load(path)
	if scene == null:
		push_error("no salvage model " + model)
		return null
	var child: Node3D = scene.instantiate()
	child.position = at
	child.rotation.y = turn
	child.scale = Vector3.ONE * scl
	node.add_child(child)
	return child

## Retune a wrapper's light (cyan stays a seam with a ~3 m pool, never a room wash).
func _retune_light(node: Node3D, color: Color, energy: float, reach: float) -> void:
	if node == null:
		return
	var light := node.find_child("Light", true, false) as OmniLight3D
	if light != null:
		light.light_color = color
		light.light_energy = energy
		light.omni_range = reach

func _emissive(color: Color, energy: float) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = color.darkened(0.55)
	m.emission_enabled = true
	m.emission = color
	m.emission_energy_multiplier = energy
	m.roughness = 0.6
	return m

## Dim a model's glow mesh to warm interior light (`#FFC98A` at about 60%, none blown white).
func _dim_glow(node: Node3D, energy: float) -> void:
	if node == null:
		return
	var stack: Array[Node] = [node]
	while not stack.is_empty():
		var current: Node = stack.pop_back()
		for kid: Node in current.get_children():
			stack.append(kid)
		if current is MeshInstance3D and "glow" in current.name.to_lower():
			var m := StandardMaterial3D.new()
			m.vertex_color_use_as_albedo = true
			m.emission_enabled = true
			m.emission = Color.html("#FFC98A")
			m.emission_energy_multiplier = energy
			m.emission_operator = BaseMaterial3D.EMISSION_OP_MULTIPLY
			m.roughness = 0.55
			(current as MeshInstance3D).material_override = m

## Dark windows are a rule (step 1): pane over some front windows, mullion cross still in front.
func _darken_windows(house: Node3D, width: float, depth: float, shop: bool, seed_value: int) -> void:
	if house == null:
		return
	var rng := RandomNumberGenerator.new()
	rng.seed = seed_value
	var dark := _flat(Color.html("#151A1F"), 0.32)
	dark.metallic = 0.25
	var count := maxi(2, int(width / 2.6))
	for i in count:
		if rng.randf() >= 0.42:
			continue
		var x := -width / 2.0 + (i + 0.5) * width / count
		_slab_child(house, Vector3(x, 4.85, depth / 2.0 + 0.40), Vector3(1.02, 1.22, 0.03), dark)
	if not shop:
		for x: float in [-width * 0.3, width * 0.3]:
			if rng.randf() >= 0.42:
				continue
			_slab_child(house, Vector3(x, 1.75, depth / 2.0 + 0.205), Vector3(1.02, 1.22, 0.03), dark)

func _slab_child(parent: Node3D, at: Vector3, size: Vector3, material: Material) -> MeshInstance3D:
	var mesh := BoxMesh.new()
	mesh.size = size
	mesh.material = material
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.position = at
	parent.add_child(node)
	return node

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
	var sizes := {"house_shop_ochre": [9.0, 7.5, true], "house_shop_teal": [7.2, 7.0, true],
		"house_bone": [8.0, 7.0, false], "house_clay": [10.1, 8.0, false]}
	var hi := 0
	for h: Array in houses:
		var house := _place(h[0], h[1], h[2])
		var dims: Array = sizes[h[0]]
		_dim_glow(house, 0.55)
		_darken_windows(house, dims[0], dims[1], dims[2], 100 + hi * 17)
		_walls.append([Transform3D(Basis(Vector3.UP, h[2]), h[1]).affine_inverse(), FOOTPRINTS[h[0]]])
		# Pools with dark between (step 1): only shopfronts spill warm light; plain houses stay dark gaps.
		if dims[2]:
			var front: Vector3 = Basis(Vector3.UP, h[2]) * Vector3(0, 2.3, 5.2)
			_light(h[1] + front, Color.html("#FFC98A"), 1.05, 5.5)
		# Smoke only where there is a chimney, on the three houses nearest the frame.
		if hi < 3:
			_smoke_from_chimney(house, dims[0], dims[1])
		match hi:
			0:  # ochre shop, left of frame: roof dish and a junction box by the door
				_salvage_child(house, "salvage_antenna_dish", Vector3(-1.8, 9.5, 0.0), 0.5)
				_salvage_child(house, "salvage_junction_box", Vector3(3.55, 0.0, 3.95), 0.0)
			2:  # teal shop, right of frame: roof AC, meter panel, caged light over the shopfront
				_roof_ac(house, Vector3(1.9, 9.3, -0.6), -0.11)
				_salvage_child(house, "salvage_meter_panel", Vector3(-3.15, 0.0, 3.75), 0.0)
				_caged_light(house, Vector3(-0.9, 2.95, 4.45), 1.5, 5.5)
			5:  # clay house, south-east foreground: roof AC breaking the roofline
				_roof_ac(house, Vector3(-2.4, 9.4, 0.8), 0.3)
		hi += 1
	# One market row on one line in the square, 4+ m of frontage walk to the shops, 1 m between stalls,
	# facing south (turn 0). It stands in the shared surface, not on the frontage.
	# Along the south edge between the two houses, facing the street (turn PI = front to the north).
	var stalls := [["stall_red", Vector3(-4.5, 0, 7.8)], ["stall_blue", Vector3(-0.5, 0, 7.8)],
		["stall_gold", Vector3(3.5, 0, 7.8)]]
	var si := 0
	for s: Array in stalls:
		var stall := _place(s[0], s[1], PI + _rng.randf_range(-0.03, 0.03))
		_dim_glow(stall, 0.6)
		# Every stall has a caged fixture; only the hero stall is lit (the generator feeds just it).
		_caged_light(stall, Vector3(0, 2.12, 0.95), 2.4 if si == 2 else 0.0, 6.0)
		_plan_stalls.append(s[1])
		if si == 2:
			_plan_supports.append(s[1] + Vector3(0, 0, -1.3))  # the hero stall's back post, where the ground cable lands
		si += 1
	# Lamps only at the square's edges and up the lane: never in the market strip or in front of a stall.
	var lamps := [[Vector3(-9.5, 0, 6.9), PI], [Vector3(22, 0, 6.9), PI], [Vector3(7.0, 0, -14), -PI / 2]]
	var li := 0
	for l: Array in lamps:
		var lamp_node := _place("lamp_tall", l[0], l[1])
		_dim_glow(lamp_node, 0.8)
		if li != 2:
			_light(l[0] + Basis(Vector3.UP, l[1]) * Vector3(0, 7.0, 1.5), Color.html("#FF8C38"), 3.1, 11.0)
		_plan_lamps.append(l[0])
		li += 1

## A caged work light: bare fixture, hard amber pool, cage bars in front of the lamp.
func _caged_light(parent: Node3D, at: Vector3, energy: float, reach: float) -> void:
	if parent == null:
		return
	var holder := Node3D.new()
	holder.position = at
	parent.add_child(holder)
	var steel := _flat(Color.html("#394047"), 0.55)
	steel.metallic = 0.6
	_slab_child(holder, Vector3(0, 0.10, -0.04), Vector3(0.34, 0.20, 0.16), steel)
	_slab_child(holder, Vector3(0, 0.02, 0.05), Vector3(0.26, 0.13, 0.03), _emissive(Color.html("#FF8C38"), 2.0))
	for bx: float in [-0.11, 0.0, 0.11]:
		_slab_child(holder, Vector3(bx, 0.02, 0.085), Vector3(0.025, 0.17, 0.02), steel)
	_slab_child(holder, Vector3(0, 0.02, 0.085), Vector3(0.30, 0.025, 0.02), steel)
	var rod := MeshInstance3D.new()
	var rod_mesh := CylinderMesh.new()
	rod_mesh.top_radius = 0.025
	rod_mesh.bottom_radius = 0.025
	rod_mesh.height = 0.55
	rod_mesh.radial_segments = 6
	rod_mesh.material = steel
	rod.mesh = rod_mesh
	rod.position = Vector3(0, 0.42, -0.06)
	holder.add_child(rod)
	if energy > 0.0:
		var light := OmniLight3D.new()
		light.position = Vector3(0, 0, 0.35)
		light.light_color = Color.html("#FF8C38")
		light.light_energy = energy
		light.omni_range = reach
		holder.add_child(light)

## A roof AC box with a fan on top: small tech breaking the cottage roofline (step 4).
func _roof_ac(parent: Node3D, at: Vector3, turn: float) -> void:
	if parent == null:
		return
	var holder := Node3D.new()
	holder.position = at
	holder.rotation.y = turn
	parent.add_child(holder)
	var galv := _flat(Color.html("#6E7276"), 0.6)
	galv.metallic = 0.45
	_slab_child(holder, Vector3(0, 0.35, 0), Vector3(1.25, 0.7, 0.95), galv)
	var fan := MeshInstance3D.new()
	var fan_mesh := CylinderMesh.new()
	fan_mesh.top_radius = 0.34
	fan_mesh.bottom_radius = 0.34
	fan_mesh.height = 0.10
	fan_mesh.radial_segments = 14
	fan_mesh.material = _flat(Color.html("#20252B"), 0.7)
	fan.mesh = fan_mesh
	fan.position = Vector3(0, 0.74, 0)
	holder.add_child(fan)
	_slab_child(holder, Vector3(0, 0.38, 0.49), Vector3(0.95, 0.45, 0.03), _flat(Color.html("#20252B"), 0.8))

func _rod(a: Vector3, b: Vector3, radius: float, material: Material) -> void:
	var dir := b - a
	var length := dir.length()
	if length < 0.01:
		return
	var mesh := CylinderMesh.new()
	mesh.top_radius = radius
	mesh.bottom_radius = radius
	mesh.height = length
	mesh.radial_segments = 6
	mesh.material = material
	var node := MeshInstance3D.new()
	node.mesh = mesh
	add_child(node)
	node.look_at_from_position((a + b) / 2.0, b, Vector3.UP)
	node.rotate_object_local(Vector3.RIGHT, PI / 2.0)

## An overhead cable bundle: at least three strands, thick enough to see at gameplay distance.
func _cable_bundle(a: Vector3, b: Vector3, sag: float) -> void:
	# Registered here, not at each call: every bundle the scene draws is checked for anchors.
	_plan_cables.append([a, b, "overhead", "air"])
	var cable := _flat(Color.html("#2A2E33"), 0.65)
	var perp := (b - a).cross(Vector3.UP)
	perp = perp.normalized() if perp.length() > 0.001 else Vector3.RIGHT
	var steps := maxi(8, int(a.distance_to(b) / 1.4))
	for s in 3:
		var off := perp * (float(s) - 1.0) * 0.09 + Vector3(0, absf(float(s) - 1.0) * 0.035, 0)
		var prev := a + off
		for i in range(1, steps + 1):
			var t := float(i) / float(steps)
			var at: Vector3 = a.lerp(b, t) - Vector3(0, sag * sin(t * PI), 0) + off
			_rod(prev, at, 0.026, cable)
			prev = at

## A ground cable leaving frame (step 2): its end is the viewer's last visible source.
func _cable_path(points: Array[Vector3]) -> void:
	var cable := _flat(Color.html("#14171A"), 0.6)
	for s in 3:
		var off := Vector3(float(s) - 1.0, 0.0, (float(s) - 1.0) * 0.5) * 0.055
		for i in range(1, points.size()):
			_rod(points[i - 1] + off + Vector3(0, 0.07, 0), points[i] + off + Vector3(0, 0.07, 0), 0.034, cable)

## The pilot pass, re-planned on `docs/world/blueprints/market-square.svg`: a utility compound
## (substation, mast) in the north-west corner, one market row, and the generator pair in the
## foreground gap between the south houses, where its cable reaches the corner pole.
func _salvage_pilot() -> void:
	_compound()
	# Generator + battery behind the market row they feed, against the south houses.
	var generator := _place_salvage("salvage_generator", Vector3(2.4, 0.06, 9.6), PI + 0.2)
	var battery := _place_salvage("salvage_battery_bank", Vector3(3.7, 0.06, 9.6), PI + 0.2)
	_plan_ground_gear.append(Vector3(2.4, 0, 9.6))
	_plan_ground_gear.append(Vector3(3.7, 0, 9.6))
	_retune_light(battery, Color.html("#00D9D0"), 0.35, 2.5)
	if generator != null:
		var pilot := OmniLight3D.new()
		pilot.position = Vector3(0.55, 0.9, 0.6)
		pilot.light_color = Color.html("#FF9D43")
		pilot.light_energy = 0.9
		pilot.omni_range = 3.0
		generator.add_child(pilot)
	# Generator to the pole base along the south footway: a short, visible run.

	# The market row's power: generator -> a short ground duct behind the stalls -> the hero stall's post.
	var trench: Array[Vector3] = [Vector3(2.9, 0.0, 9.5), Vector3(3.5, 0.0, 9.2)]
	_cable_path(trench)
	for i in range(1, trench.size()):
		_plan_cables.append([trench[i - 1], trench[i], "market duct %d" % i, "ground"])
	# The corner pole on the south footway: the only place a bundle crosses the street.
	var pole := _place_salvage("salvage_power_pole", Vector3(14.2, 0.0, 7.6), PI)
	_retune_light(pole, Color.html("#FF8C38"), 0.0, 1.0)
	# Substation: cyan confined to busbar seams with a ~3 m pool, never a wall wash.
	var substation := _place_salvage("salvage_substation", Vector3(-17.7, 0.06, -2.7), 0.2)
	_retune_light(substation, Color.html("#00D9D0"), 0.7, 3.0)
	if substation != null:
		var seam := _emissive(Color.html("#00D9D0"), 2.4)
		_slab_child(substation, Vector3(1.5, 4.04, -0.27), Vector3(2.3, 0.035, 0.035), seam)
		_slab_child(substation, Vector3(1.5, 4.04, -1.53), Vector3(2.3, 0.035, 0.035), seam)
		var seam_light := OmniLight3D.new()
		seam_light.position = Vector3(1.5, 3.4, -1.5)
		seam_light.light_color = Color.html("#00D9D0")
		seam_light.light_energy = 0.5
		seam_light.omni_range = 3.0
		substation.add_child(seam_light)
	# Terminal and vending against the right shopfront wall, in the widened footway.
	var shop_basis := Basis(Vector3.UP, -0.11)
	var shop_at := Vector3(13.4, 0, -11.6)
	var terminal := _place_salvage("salvage_terminal", shop_at + shop_basis * Vector3(-2.9, 0, 3.55), -0.11)
	_retune_light(terminal, Color.html("#00D9D0"), 0.4, 2.5)
	if terminal != null:
		_glyph_bars(terminal, Vector3(0, 1.21, 0.30), 0.30, 3)
	var vending := _place_salvage("salvage_vending", shop_at + shop_basis * Vector3(2.45, 0, 3.65), -0.11)
	_retune_light(vending, Color.html("#FFC98A"), 0.55, 2.2)
	# Overhead bundles follow the frontage: compound gantry -> stall row -> pole -> the lane and the south row.
	# Overhead runs are anchored at both ends on a structure - compound, shop walls, pole crossarm - and kept
	# short enough to be believable: two circuits, not one 24 m span hanging over the whole street.
	for run: Array in [[Vector3(-16.0, 4.2, -1.2), Vector3(-13.8, 5.4, -6.3), 0.5],
			[Vector3(10.0, 5.6, -8.1), Vector3(13.5, 7.1, 7.6), 0.9],
			[Vector3(14.9, 7.1, 7.6), Vector3(18.0, 5.8, 10.0), 0.4]]:
		_cable_bundle(run[0], run[1], run[2])
	# Every anchor the runs above use: compound gantry, shop wall, pole crossarm ends, south house wall.
	for support: Vector3 in [Vector3(-16.0, 4.2, -1.2), Vector3(-13.8, 5.4, -6.3), Vector3(10.0, 5.6, -8.1),
			Vector3(13.5, 7.1, 7.6), Vector3(14.9, 7.1, 7.6), Vector3(18.0, 5.8, 10.0)]:
		_plan_supports.append(support)
	# Comms mast inside the compound, beacon above the roofline.
	var mast := _place_salvage("salvage_comms_mast", Vector3(-19.7, 0.0, -4.2), 0.4, 1.0)
	if mast != null:
		var beacon := MeshInstance3D.new()
		var beacon_mesh := SphereMesh.new()
		beacon_mesh.radius = 0.20
		beacon_mesh.height = 0.40
		beacon_mesh.radial_segments = 6
		beacon_mesh.rings = 3
		beacon_mesh.material = _emissive(Color.html("#E04A3A"), 4.0)
		beacon.mesh = beacon_mesh
		# Local space is the mast's own, so these sit on its 10 m tip before the 1.8x scale.
		beacon.position = Vector3(0, 10.08, 0)
		mast.add_child(beacon)
		var beacon_light := OmniLight3D.new()
		beacon_light.position = Vector3(0, 10.08, 0)
		beacon_light.light_color = Color.html("#E04A3A")
		beacon_light.light_energy = 0.6
		beacon_light.omni_range = 3.0
		mast.add_child(beacon_light)
	_place_salvage("salvage_solar_array", Vector3(10.5, 9.0, -26.6), -PI / 2 - 0.2, 0.7)
	# One lit glyph sign at the right shopfront; a dead faded sign opposite, across the market.
	var lit_sign := _place_salvage("salvage_holo_sign", shop_at + shop_basis * Vector3(4.0, 0, 3.7), -0.11)
	_retune_light(lit_sign, Color.html("#00D9D0"), 0.55, 3.0)
	if lit_sign != null:
		_glyph_panel(lit_sign)
	var dead_sign := _place_salvage("salvage_holo_sign", Vector3(-13.8, 0.06, -5.6), 0.2)
	_retune_light(dead_sign, Color.html("#FF8C38"), 0.0, 1.0)
	_dead_glow(dead_sign)

## A fenced utility compound (6.5 x 4.0 m) with one gate: the corner where the settlement's power lives.
func _compound() -> void:
	var post_material := _flat(Color.html("#394047"), 0.55)
	post_material.metallic = 0.5
	var mesh_material := StandardMaterial3D.new()
	mesh_material.albedo_color = Color(0.23, 0.25, 0.26, 0.55)
	mesh_material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	mesh_material.roughness = 0.8
	var corners := [Vector2(-20.5, -5.0), Vector2(-14.5, -5.0), Vector2(-14.5, -1.0), Vector2(-20.5, -1.0)]
	for i in 4:
		var a: Vector2 = corners[i]
		var b: Vector2 = corners[(i + 1) % 4]
		var length := a.distance_to(b)
		var along := (b - a) / length
		var yaw := atan2(-(b - a).y, (b - a).x)
		var posts := int(length / 2.0) + 1
		for p in posts:
			var at := a + along * (length * p / maxf(1.0, posts - 1))
			_slab(Vector3(at.x, 1.3, at.y), Vector3(0.09, 2.6, 0.09), 0.0, post_material)
		# Chain-link panels: the east side leaves the gate gap (z -3.0 .. -1.4) open.
		var runs: Array = [[0.0, length]]
		if i == 1:
			runs = [[0.0, 2.0], [3.6, length]]  # gate gap at z -3.0 .. -1.4
		for run: Array in runs:
			var mid: Vector2 = a + along * ((run[0] + run[1]) / 2.0)
			var span: float = run[1] - run[0]
			_slab(Vector3(mid.x, 2.5, mid.y), Vector3(span, 0.06, 0.06), yaw, post_material)
			_slab(Vector3(mid.x, 0.4, mid.y), Vector3(span, 0.05, 0.05), yaw, post_material)
			_slab(Vector3(mid.x, 1.45, mid.y), Vector3(span, 2.1, 0.02), yaw, mesh_material)
	# Gate: two leaves standing open into the footway.
	for side: float in [-1.0, 1.0]:
		_slab(Vector3(-14.1, 1.2, -2.2 + side * 0.72), Vector3(0.05, 2.3, 1.4), side * 0.55, post_material)

## Dark glyph bars on a bright screen: never a blank panel.
func _glyph_bars(parent: Node3D, at: Vector3, width: float, rows: int) -> void:
	var holder := Node3D.new()
	holder.position = at
	holder.rotation.x = -0.31
	parent.add_child(holder)
	var dark := _flat(Color.html("#20252B"), 0.4)
	for r in rows:
		_slab_child(holder, Vector3(-width * 0.08, 0.06 - r * 0.06, 0.012), Vector3(width * (0.8 - r * 0.16), 0.04, 0.012), dark)

func _glyph_panel(sign_node: Node3D) -> void:
	var glass := _flat(Color.html("#20252B"), 0.3)
	glass.metallic = 0.3
	_slab_child(sign_node, Vector3(0, 3.25, 0.045), Vector3(0.68, 0.40, 0.02), glass)
	var cyan := _emissive(Color.html("#00D9D0"), 1.7)
	for r in 3:
		_slab_child(sign_node, Vector3(-0.06, 3.36 - r * 0.11, 0.062), Vector3(0.42 - r * 0.09, 0.045, 0.012), cyan)
	_slab_child(sign_node, Vector3(0.22, 3.25, 0.062), Vector3(0.05, 0.26, 0.012), cyan)

func _dead_glow(node: Node3D) -> void:
	if node == null:
		return
	var stack: Array[Node] = [node]
	while not stack.is_empty():
		var current: Node = stack.pop_back()
		for kid: Node in current.get_children():
			stack.append(kid)
		if current is MeshInstance3D and "glow" in current.name.to_lower():
			(current as MeshInstance3D).material_override = _flat(Color.html("#394047"), 0.9)

## What makes it somebody's street: barrels and crates against the walls, smoke.
## No string lights (step 2): the cozy grammar goes; caged work lights over the lit stall and shopfront replace them.
func _clutter() -> void:
	var paints := [Color(0.34, 0.10, 0.06), Color(0.10, 0.20, 0.26), Color(0.28, 0.20, 0.07), Color(0.20, 0.14, 0.08)]
	# Clutter lives in service corners only, never in the aisle or the junction (`market-square.svg` note 7).
	for group: Vector3 in [Vector3(-12.5, 0, -4.4), Vector3(-21.3, 0, 1.0), Vector3(-11.5, 0, 8.4), Vector3(-16.1, 0, -1.4)]:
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
## Smoke from a real chimney top, never floating over a roof: the house kit's stovepipe is at
## local (w*0.45, ridge+1.38, -d*0.35) with its cap just above, so the plume starts there.
func _smoke_from_chimney(house: Node3D, width: float, depth: float) -> void:
	if house == null:
		return
	var w := width / 2.0
	var d := depth / 2.0
	var ridge := 6.3 + 0.6269 * (d + 0.55)
	var top := house.to_global(Vector3(w * 0.45, ridge + 1.5, -d * 0.35))
	var smoke := GPUParticles3D.new()
	smoke.amount = 40
	smoke.lifetime = 6.0
	smoke.preprocess = 6.0
	smoke.position = top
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
			# The plan's people: vendor at the hero stall, technician at the compound gate, a civilian crossing,
			# a shopper at the terminal and one more in the aisle.
			var spot: Vector3 = [Vector3(-3.4, 0.06, -1.2), Vector3(-14.8, 0.06, -2.4), Vector3(4.0, 0.06, 3.0),
				Vector3(11.8, 0.06, -6.4), Vector3(-8.5, 0.06, 1.2)][i - 11]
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
	if not _plan_mode:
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

## The plan overlays: street zones, a metre grid, the services and a legend, drawn over the
## orthographic top view (`--plan`) so each layout element can be told apart from the rest.
class PlanOverlay extends Control:
	const CENTRE := Vector2(1.0, -3.0)
	const HALF_HEIGHT := 26.0
	const INK := Color(0.10, 0.12, 0.14)
	const PAPER := Color(0.94, 0.91, 0.83)
	var stalls: Array[Vector3] = []
	var lamps: Array[Vector3] = []
	var cables: Array = []
	var supports: Array[Vector3] = []
	var ground_gear: Array[Vector3] = []
	var font: Font = ThemeDB.fallback_font

	func _ready() -> void:
		set_anchors_preset(Control.PRESET_FULL_RECT)
		mouse_filter = Control.MOUSE_FILTER_IGNORE

	func _at(p: Vector2) -> Vector2:
		var view := get_viewport_rect().size
		var aspect := view.x / view.y
		return Vector2(view.x * 0.5 + (p.x - CENTRE.x) / (HALF_HEIGHT * aspect) * view.x * 0.5,
			view.y * 0.5 + (p.y - CENTRE.y) / HALF_HEIGHT * view.y * 0.5)

	func _metres_per_pixel() -> Vector2:
		var view := get_viewport_rect().size
		return Vector2(HALF_HEIGHT * (view.x / view.y) / (view.x * 0.5), HALF_HEIGHT / (view.y * 0.5))

	func _label(at: Vector2, text: String, size: int, color: Color) -> void:
		for off: Vector2 in [Vector2(-1, 0), Vector2(1, 0), Vector2(0, -1), Vector2(0, 1)]:
			draw_string(font, at + off, text, HORIZONTAL_ALIGNMENT_LEFT, -1, size, Color(PAPER, 0.75))
		draw_string(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, size, color)

	func _zone(x0: float, z0: float, x1: float, z1: float, fill: Color, label: String, label_at: Vector2) -> void:
		var a := _at(Vector2(x0, z0))
		var b := _at(Vector2(x1, z1))
		draw_rect(Rect2(a, b - a), fill)
		draw_rect(Rect2(a, b - a), Color(fill, minf(1.0, fill.a * 4.0)), false, 1.5)
		_label(label_at, label, 13, Color(INK, 0.85))

	func _dashed(a: Vector2, b: Vector2, color: Color, width: float, dash: float = 9.0) -> void:
		var length := a.distance_to(b)
		var n := maxi(1, int(length / dash))
		for i in n:
			var t0 := float(i) / n
			var t1 := minf(t0 + 0.55 / n, 1.0)
			draw_line(a.lerp(b, t0), a.lerp(b, t1), color, width)

	func _draw() -> void:
		var view := get_viewport_rect().size
		# A paper veil over the render: the geometry is the base, the overlay is the drawing.
		draw_rect(Rect2(Vector2.ZERO, view), Color(PAPER, 0.55))
		# Metre grid, labelled every 10 m.
		for x in range(-25, 31, 5):
			var a := _at(Vector2(x, -33))
			var b := _at(Vector2(x, 14))
			draw_line(a, b, Color(INK, 0.09), 1.0)
			if x % 10 == 0:
				_label(Vector2(a.x + 3, view.y - 14), "x %d" % x, 11, Color(INK, 0.5))
		for z in range(-30, 15, 5):
			var a := _at(Vector2(-27, z))
			var b := _at(Vector2(31, z))
			draw_line(a, b, Color(INK, 0.09), 1.0)
			if z % 10 == 0:
				_label(Vector2(16, a.y - 4), "z %d" % z, 11, Color(INK, 0.5))
		# Street zones.
		_zone(-8.0, 6.5, 9.0, 10.0, Color(0.85, 0.5, 0.1, 0.09), "market apron", _at(Vector2(-7.6, 9.7)))
		_zone(-14.5, -5.0, -0.5, 0.5, Color(0.2, 0.55, 0.3, 0.09), "shop frontage", _at(Vector2(-6.0, -4.6)))
		_zone(-16.0, 0.5, 31.0, 3.2, Color(0.2, 0.35, 0.6, 0.09), "cart route 2.7 m", _at(Vector2(16.0, 2.045)))
		_zone(-20.5, -5.0, -14.5, -1.0, Color(0.1, 0.55, 0.55, 0.10), "utility compound", _at(Vector2(-20.2, -5.4)))
		_zone(0.75, -33.0, 5.75, 0.5, Color(0.35, 0.35, 0.4, 0.07), "side lane", _at(Vector2(0.9, -20.0)))
		# Market stalls, numbered, with their open front marked.
		for i in stalls.size():
			var p := stalls[i]
			var a := _at(Vector2(p.x - 1.5, p.z - 1.3))
			var b := _at(Vector2(p.x + 1.5, p.z + 1.3))
			draw_rect(Rect2(a, b - a), Color(0.85, 0.62, 0.25, 0.35))
			draw_rect(Rect2(a, b - a), Color(0.5, 0.3, 0.05), false, 1.5)
			draw_line(Vector2(a.x, b.y), Vector2(b.x, b.y), Color(0.5, 0.3, 0.05), 3.0)
			_label((a + b) / 2 - Vector2(4, -5), str(i + 1), 14, INK)
		# Services.
		for c: Array in cables:
			var a := _at(Vector2(c[0].x, c[0].z))
			var b := _at(Vector2(c[1].x, c[1].z))
			if c[3] == "ground":
				_dashed(a, b, Color(0.75, 0.42, 0.12), 2.0)
			else:
				draw_line(a, b, Color(0.55, 0.18, 0.12), 2.0)
		for s in supports:
			var p := _at(Vector2(s.x, s.z))
			draw_rect(Rect2(p - Vector2(3, 3), Vector2(6, 6)), Color(0.55, 0.18, 0.12))
		# The corner pole, named, since the power crosses the street only there.
		var pole := _at(Vector2(14.2, 7.6))
		_label(pole + Vector2(8, -6), "P pole", 12, INK)
		for l in lamps:
			var p := _at(Vector2(l.x, l.z))
			draw_circle(p, 5.0, Color(0.95, 0.75, 0.3))
			draw_arc(p, 5.0, 0, TAU, 12, INK, 1.2)
			_label(p + Vector2(7, 4), "L", 11, INK)
		for i in ground_gear.size():
			var p := _at(Vector2(ground_gear[i].x, ground_gear[i].z))
			draw_circle(p, 6.0, Color(0.85, 0.55, 0.15))
			_label(p + Vector2(-3, 4), "G" if i % 2 == 0 else "B", 11, INK)
		# North arrow and scale bar.
		var n := Vector2(view.x - 60, 40)
		draw_colored_polygon(PackedVector2Array([n + Vector2(0, -18), n + Vector2(8, 12), n + Vector2(0, 6), n + Vector2(-8, 12)]), INK)
		_label(n + Vector2(-6, 30), "N", 14, INK)
		var mpp := _metres_per_pixel()
		var bar := 10.0 / mpp.x
		var s0 := Vector2(30, view.y - 70)
		draw_line(s0, s0 + Vector2(bar, 0), INK, 3.0)
		for i in 6:
			var t := s0 + Vector2(bar * i / 5.0, 0)
			draw_line(t - Vector2(0, 6), t + Vector2(0, 6), INK, 2.0)
		_label(s0 + Vector2(bar + 10, 5), "10 m", 13, INK)
		# Legend.
		var box := Rect2(view.x - 330, view.y - 250, 300, 220)
		draw_rect(box, Color(PAPER, 0.92))
		draw_rect(box, INK, false, 1.5)
		_label(box.position + Vector2(12, 22), "PLAN OVERLAY", 14, INK)
		var rows := [["market square", Color(0.85, 0.5, 0.1, 0.35)], ["frontage walk", Color(0.2, 0.55, 0.3, 0.35)],
			["cart route", Color(0.2, 0.35, 0.6, 0.35)], ["utility compound", Color(0.1, 0.55, 0.55, 0.35)]]
		for i in rows.size():
			var y := box.position.y + 40 + i * 22
			draw_rect(Rect2(box.position.x + 12, y, 18, 12), rows[i][1])
			draw_rect(Rect2(box.position.x + 12, y, 18, 12), INK, false, 1.0)
			_label(Vector2(box.position.x + 38, y + 11), rows[i][0], 12, INK)
		var y2 := box.position.y + 40 + rows.size() * 22
		draw_line(Vector2(box.position.x + 12, y2 + 6), Vector2(box.position.x + 30, y2 + 6), Color(0.55, 0.18, 0.12), 2.0)
		_label(Vector2(box.position.x + 38, y2 + 11), "overhead bundle on a support", 12, INK)
		_dashed(Vector2(box.position.x + 12, y2 + 28), Vector2(box.position.x + 30, y2 + 28), Color(0.75, 0.42, 0.12), 2.0)
		_label(Vector2(box.position.x + 38, y2 + 33), "ground duct", 12, INK)
		draw_circle(Vector2(box.position.x + 21, y2 + 50), 5.0, Color(0.95, 0.75, 0.3))
		_label(Vector2(box.position.x + 38, y2 + 55), "lamp", 12, INK)
