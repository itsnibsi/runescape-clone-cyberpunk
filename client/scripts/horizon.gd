extends Node3D
## Everything past the edge of the map: far hills and a tree line, the far landmarks, a seam-free ground colour, and a
## few living touches: bats, drifting embers, courier drones and the City's air traffic. It all follows the camera's
## target, so nothing is reached; but a landmark is a real place (`docs/world/travel.md`), drawn on its true bearing and
## larger the nearer you are to it. The sky itself is `sky.gdshader`.
## Colours are matched to the sky's horizon and the fog so the land fades into the glow without a line.

const HORIZON := Color(0.30, 0.18, 0.21)
const RING := 430.0
const SEED := 20261209
const CITY_SPAN := 0.62  # radians of the ring, seen from the junction
## Where the landmarks stand, in tiles east and north: the middles of their map squares.
const CITY_AT := Vector2(17 * 64 + 32, 1 * 64 + 32)
const MOUNTAIN_AT := Vector2(8 * 64 + 32, -2 * 64 + 32)
## The fallen thing north of the market town. Its place and shape are placeholders until the town's story is told.
const ARC_AT := Vector2(3 * 64 + 32, 9 * 64 + 32)
const ARC_RING := RING - 10.0
## The Western Range, where the Line comes from, past the end of the map.
const RANGE_AT := Vector2(-15 * 64 + 32, 32)
const RANGE_RING := RING + 20.0  # behind the near hills, in front of the far ones
## Where their sizes are drawn for: the junction's square.
const SEEN_FROM := Vector2(32, 32)
## How far a landmark may shrink and grow from that size.
const SMALLEST := 0.6
const LARGEST := 2.6
const CITY_RING := RING + 10.0
## In front of the City, which is further off, and of the hills.
const MOUNTAIN_RING := RING - 5.0
const GULLS := 7
const BATS := 6
## Courier drones low overhead and the City's air traffic far off: how many, and how long their straight lanes are.
const DRONES := 3
const DRONE_LANE := 130.0
const FLYERS := 7
const FLYER_LANE := 700.0
const SHADER_LIGHTS := preload("res://scripts/far_lights.gdshader")

var _bats: Array = []  # [node, radius, height, speed, phase, wobble]
var _landmarks: Array = []  # [node, where it really is, how far out it is drawn]
var _gulls: Array = []  # [node, radius, height, speed, phase]
var _crossing: Array = []  # [node, start along x, z, height, speed, lane length, beacon or null]
var _clock := 0.0
var _embers: GPUParticles3D

func _ready() -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = SEED
	_hills(rng, RING + 40.0, 18.0, 40.0, HORIZON * Color(0.50, 0.50, 0.62), 0.0, 3.0)
	_hills(rng, RING, 8.0, 24.0, HORIZON * Color(0.28, 0.28, 0.38), 0.0, 4.5)
	_skyline(rng)
	_mountain(rng)
	_western_range()
	_arc()
	_make_bats(rng)
	_make_traffic(rng)
	_make_embers()

## The bearing of a landmark (radians from east, towards north) and how large to draw it, seen from a tile.
static func placement(landmark: Vector2, from: Vector2) -> Dictionary:
	var to := landmark - from
	var size := SEEN_FROM.distance_to(landmark) / maxf(to.length(), 1.0)
	return {"bearing": to.angle(), "scale": clampf(size, SMALLEST, LARGEST)}

## Follow the camera's target: the far things stay far, and only the landmarks turn and grow with where it is.
func follow(target: Vector3, delta: float) -> void:
	position = Vector3(target.x, 0.0, target.z)
	_clock += delta
	for landmark: Array in _landmarks:
		var seen := placement(landmark[1], Vector2(target.x, -target.z))
		var node: Node3D = landmark[0]
		node.position = Vector3(cos(seen.bearing), 0.0, -sin(seen.bearing)) * landmark[2]
		node.rotation.y = seen.bearing
		node.scale = Vector3.ONE * seen.scale
	for gull: Array in _gulls:
		var angle: float = gull[4] + _clock * gull[3]
		var node: Node3D = gull[0]
		node.position = Vector3(cos(angle) * gull[1] * 0.4, gull[2] + sin(_clock * 0.8 + gull[4]) * 3.0, sin(angle) * gull[1])
		node.rotation.y = -angle
		var flap: float = sin(_clock * 3.0 + gull[4] * 5.0) * 0.45
		node.get_child(0).rotation.z = flap
		node.get_child(1).rotation.z = -flap
	for bat: Array in _bats:
		var angle: float = bat[4] + _clock * bat[3]
		var node: Node3D = bat[0]
		var r: float = bat[1] + sin(_clock * 0.37 + bat[4]) * 6.0
		node.position = Vector3(cos(angle) * r, bat[2] + sin(_clock * 1.3 + bat[4]) * 1.6, sin(angle) * r)
		node.rotation.y = -angle + (0.0 if bat[3] < 0.0 else PI) + PI / 2.0
		var flap: float = sin(_clock * 9.0 + bat[4] * 3.0) * 0.8
		node.get_child(0).rotation.z = flap
		node.get_child(1).rotation.z = -flap
	# Straight lanes east and west, wrapping round far from the player.
	for i in _crossing.size():
		var one: Array = _crossing[i]
		var lane: float = one[5]
		var node: Node3D = one[0]
		node.position = Vector3(fposmod(one[1] + _clock * one[4], lane) - lane / 2.0, one[3], one[2])
		if one[6] != null:
			one[6].visible = fmod(_clock + i * 0.37, 1.1) < 0.18

# ---- far land ----

func _material(additive := false) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.vertex_color_use_as_albedo = true
	m.vertex_color_is_srgb = true
	m.disable_fog = true
	m.cull_mode = BaseMaterial3D.CULL_DISABLED
	if additive:
		m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		m.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
		m.depth_draw_mode = BaseMaterial3D.DEPTH_DRAW_DISABLED
	return m

## A node for a landmark's parts, which are built as if it stood due east, `ring` out.
func _landmark(at: Vector2, ring: float) -> Node3D:
	var node := Node3D.new()
	add_child(node)
	_landmarks.append([node, at, ring])
	return node

func _mesh(verts: PackedVector3Array, colors: PackedColorArray, indices: PackedInt32Array, material: Material) -> MeshInstance3D:
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = verts
	arrays[Mesh.ARRAY_COLOR] = colors
	arrays[Mesh.ARRAY_INDEX] = indices
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.material_override = material
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	node.extra_cull_margin = 4000.0
	add_child(node)
	return node

## Move a mesh built out on the ring under its landmark.
func _hang(part: Node3D, on: Node3D, ring: float) -> void:
	part.reparent(on, false)
	part.position = Vector3(-ring, 0.0, 0.0)

## A ring of low hills with a ragged tree line on top, from `low` to `high` tall.
func _hills(rng: RandomNumberGenerator, radius: float, low: float, high: float, color: Color, base: float, jag: float) -> void:
	var steps := 360
	var phases := [rng.randf() * TAU, rng.randf() * TAU, rng.randf() * TAU]
	var verts := PackedVector3Array()
	var colors := PackedColorArray()
	var indices := PackedInt32Array()
	for i in steps + 1:
		var a := TAU * i / steps
		var h := low + (high - low) * (0.5 + 0.28 * sin(a * 3.0 + phases[0]) + 0.16 * sin(a * 7.0 + phases[1]) + 0.06 * sin(a * 17.0 + phases[2]))
		h += rng.randf() * jag
		var x := cos(a) * radius
		var z := sin(a) * radius
		verts.append(Vector3(x, base - 2.0, z))
		verts.append(Vector3(x, h, z))
		colors.append(Color(HORIZON, 1.0))
		colors.append(color)
	for i in steps:
		var k := i * 2
		indices.append_array([k, k + 1, k + 2, k + 1, k + 3, k + 2])
	_mesh(verts, colors, indices, _material())

# ---- the megacity ----

func _skyline(rng: RandomNumberGenerator) -> void:
	var verts := PackedVector3Array()
	var colors := PackedColorArray()
	var indices := PackedInt32Array()
	var lights := PackedVector3Array()
	var light_colors := PackedColorArray()
	var light_indices := PackedInt32Array()
	var city := _landmark(CITY_AT, CITY_RING)
	var radius := CITY_RING
	var a := -CITY_SPAN / 2.0
	var end := CITY_SPAN / 2.0
	while a < end:
		var width := rng.randf_range(5.0, 14.0)
		var da := width / radius
		# Taller in the middle, so the skyline has a heart.
		var middle := 1.0 - absf(a / (CITY_SPAN / 2.0))
		var h := rng.randf_range(18.0, 46.0) + middle * rng.randf_range(10.0, 70.0)
		var shade := rng.randf_range(0.7, 1.0)
		var body := Color(0.055, 0.05, 0.085) * shade
		var left := Vector3(cos(a) * radius, 0.0, sin(a) * radius)
		var right := Vector3(cos(a + da) * radius, 0.0, sin(a + da) * radius)
		var k := verts.size()
		verts.append_array([left + Vector3.DOWN * 30.0, right + Vector3.DOWN * 30.0, right + Vector3.UP * h, left + Vector3.UP * h])
		for c in 4:
			colors.append(Color(body, 1.0) if c >= 2 else Color(HORIZON * 0.55, 1.0))
		indices.append_array([k, k + 1, k + 2, k, k + 2, k + 3])
		# A spire on some, with a red light that blinks.
		if rng.randf() < 0.22:
			var mid := (left + right) / 2.0
			var spire := rng.randf_range(10.0, 26.0)
			var s := verts.size()
			verts.append_array([mid + Vector3(0, h, 0) + (left - right).normalized() * 0.6, mid + Vector3(0, h, 0) - (left - right).normalized() * 0.6, mid + Vector3(0, h + spire, 0)])
			colors.append_array([Color(body, 1.0), Color(body, 1.0), Color(body, 1.0)])
			indices.append_array([s, s + 1, s + 2])
			_window(lights, light_colors, light_indices, mid + Vector3(0, h + spire, 0), (right - left).normalized(), 1.6, Color(1.0, 0.18, 0.12, 0.93))
		# Windows in rows.
		var cols := int(width / 2.0)
		var rows := int(h / 4.0)
		for row in range(1, rows):
			for col in cols:
				if rng.randf() > 0.32:
					continue
				var t := (col + 0.5) / cols
				var at := left.lerp(right, t) + Vector3(0, row * 4.0 + 1.0, 0)
				var warm := rng.randf() < 0.7
				var tint := Color(1.0, 0.72, 0.34) if warm else Color(0.45, 0.85, 0.95)
				_window(lights, light_colors, light_indices, at, (right - left).normalized(), 1.1, Color(tint, rng.randf()))
		a += da + rng.randf_range(0.0, 0.004)
	_hang(_mesh(verts, colors, indices, _material()), city, radius)
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = lights
	arrays[Mesh.ARRAY_COLOR] = light_colors
	arrays[Mesh.ARRAY_INDEX] = light_indices
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	var node := MeshInstance3D.new()
	node.mesh = mesh
	var shader := ShaderMaterial.new()
	shader.shader = SHADER_LIGHTS
	node.material_override = shader
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	node.extra_cull_margin = 4000.0
	add_child(node)
	_hang(node, city, radius)
	_hang(_glow(radius + 15.0), city, radius)

func _window(verts: PackedVector3Array, colors: PackedColorArray, indices: PackedInt32Array, at: Vector3, along: Vector3, size: float, color: Color) -> void:
	var k := verts.size()
	var w := along * size * 0.5
	var h := Vector3(0, size * 0.7, 0)
	verts.append_array([at - w, at + w, at + w + h, at - w + h])
	for i in 4:
		colors.append(color)
	indices.append_array([k, k + 1, k + 2, k, k + 2, k + 3])

## The dome of light over the city: warm at the rooftops, fading up into the sky.
func _glow(radius: float) -> MeshInstance3D:
	var verts := PackedVector3Array()
	var colors := PackedColorArray()
	var indices := PackedInt32Array()
	var steps := 24
	var span := CITY_SPAN * 1.6
	for i in steps + 1:
		var a := -span / 2.0 + span * i / steps
		var edge := 1.0 - absf(a / (span / 2.0))
		var x := cos(a) * radius
		var z := sin(a) * radius
		verts.append(Vector3(x, 0.0, z))
		verts.append(Vector3(x, 30.0 + 130.0 * sqrt(edge), z))
		colors.append(Color(0.95, 0.42, 0.30, 0.50 * smoothstep(0.0, 0.45, edge)))
		colors.append(Color(0.55, 0.25, 0.40, 0.0))
	for i in steps:
		var k := i * 2
		indices.append_array([k, k + 1, k + 2, k + 1, k + 3, k + 2])
	return _mesh(verts, colors, indices, _material(true))

# ---- the Mountain ----

## A long wall of peaks with snow on the highest. It draws from its own stream, so it moves nothing else.
func _western_range() -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = SEED + 7
	var node := _landmark(RANGE_AT, RANGE_RING)
	var verts := PackedVector3Array()
	var colors := PackedColorArray()
	var indices := PackedInt32Array()
	var steps := 72
	var body := HORIZON * Color(0.30, 0.28, 0.42)
	var snow := Color(0.50, 0.38, 0.45)
	for i in steps + 1:
		var t := i * 2.0 / steps - 1.0
		var jag := absf(sin(t * 8.3 + 0.6)) * 22.0 + absf(sin(t * 19.1)) * 11.0 + rng.randf() * 7.0
		var height := (26.0 + jag) * pow(maxf(cos(t * PI / 2.0), 0.0), 0.7)
		var line := minf(height, 46.0)
		verts.append(Vector3(RANGE_RING, -30.0, t * 190.0))
		verts.append(Vector3(RANGE_RING, line, t * 190.0))
		verts.append(Vector3(RANGE_RING, height, t * 190.0))
		colors.append(Color(HORIZON, 1.0))
		colors.append(Color(body, 1.0))
		colors.append(Color(snow if height > 47.0 else body, 1.0))
	for i in steps:
		var k := i * 3
		indices.append_array([k, k + 1, k + 3, k + 1, k + 4, k + 3, k + 1, k + 2, k + 4, k + 2, k + 5, k + 4])
	_hang(_mesh(verts, colors, indices, _material()), node, RANGE_RING)

## A dark hill with gulls turning over it.
func _mountain(rng: RandomNumberGenerator) -> void:
	var mountain := _landmark(MOUNTAIN_AT, MOUNTAIN_RING)
	var verts := PackedVector3Array()
	var colors := PackedColorArray()
	var indices := PackedInt32Array()
	var steps := 48
	var body := HORIZON * Color(0.22, 0.22, 0.32)
	for i in steps + 1:
		var t := i * 2.0 / steps - 1.0  # -1 to 1 across it
		var height := 62.0 * pow(maxf(cos(t * PI / 2.0), 0.0), 1.5) * (1.0 + 0.12 * sin(t * 9.0)) + rng.randf() * 3.0
		verts.append(Vector3(MOUNTAIN_RING, -30.0, t * 75.0))
		verts.append(Vector3(MOUNTAIN_RING, height, t * 75.0))
		colors.append(Color(HORIZON, 1.0))
		colors.append(Color(body, 1.0))
	for i in steps:
		var k := i * 2
		indices.append_array([k, k + 1, k + 2, k + 1, k + 3, k + 2])
	_hang(_mesh(verts, colors, indices, _material()), mountain, MOUNTAIN_RING)
	var pale := _light(Color(0.62, 0.58, 0.62), 0.0)
	for i in GULLS:
		var gull := _winged(pale, 3.2)
		mountain.add_child(gull)
		var way := 1.0 if rng.randf() < 0.5 else -1.0
		_gulls.append([gull, rng.randf_range(16.0, 42.0), rng.randf_range(62.0, 88.0), way * rng.randf_range(0.12, 0.25),
			rng.randf() * TAU])

# ---- the fallen arc ----

## A broken span of hull standing out of the land, too big and too regular, with one light on in it.
func _arc() -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = SEED + 1
	var arc := _landmark(ARC_AT, ARC_RING)
	var verts := PackedVector3Array()
	var colors := PackedColorArray()
	var indices := PackedInt32Array()
	var body := HORIZON * Color(0.34, 0.34, 0.48)
	var radius := 115.0
	var segments := 26
	for i in segments:
		if i in [9, 19, 20]:  # where it has broken
			continue
		var from := 0.10 + i * 0.094
		var to := from + 0.098
		var thick := rng.randf_range(15.0, 23.0)
		var inner := radius - thick / 2.0 + rng.randf_range(-3.0, 3.0)
		var outer := inner + thick
		var k := verts.size()
		for corner: Vector2 in [Vector2(inner, from), Vector2(outer, from), Vector2(outer, to), Vector2(inner, to)]:
			var up := sin(corner.y) * corner.x - 30.0
			verts.append(Vector3(ARC_RING, up, cos(corner.y) * corner.x))
			colors.append(Color(HORIZON.lerp(body, smoothstep(0.0, 55.0, up)), 1.0))
		indices.append_array([k, k + 1, k + 2, k, k + 2, k + 3])
	_hang(_mesh(verts, colors, indices, _material()), arc, ARC_RING)
	var lit := _box(self, Vector3(1.0, 2.2, 3.4), Vector3.ZERO, _light(Color(1.0, 0.66, 0.30), 4.0))
	lit.extra_cull_margin = 4000.0
	lit.reparent(arc, false)
	var at := 0.10 + 13.5 * 0.094
	lit.position = Vector3(-2.0, sin(at) * radius - 30.0, cos(at) * radius)

# ---- life ----

func _make_bats(rng: RandomNumberGenerator) -> void:
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.albedo_color = Color(0.02, 0.02, 0.04)
	material.cull_mode = BaseMaterial3D.CULL_DISABLED
	for i in BATS:
		var bat := _winged(material, 1.0)
		add_child(bat)
		var dir := 1.0 if rng.randf() < 0.5 else -1.0
		_bats.append([bat, rng.randf_range(18.0, 75.0), rng.randf_range(11.0, 26.0), dir * rng.randf_range(0.10, 0.22), rng.randf() * TAU, 0.0])

## Two flapping triangles, `span` times a bat's size.
func _winged(material: Material, span: float) -> Node3D:
	var body := Node3D.new()
	for side in [-1.0, 1.0]:
		var wing := MeshInstance3D.new()
		var mesh := ArrayMesh.new()
		var arrays := []
		arrays.resize(Mesh.ARRAY_MAX)
		arrays[Mesh.ARRAY_VERTEX] = PackedVector3Array([Vector3.ZERO, Vector3(side * 0.9, 0.1, -0.25) * span,
			Vector3(side * 0.5, 0.0, 0.3) * span])
		mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
		wing.mesh = mesh
		wing.material_override = material
		wing.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		body.add_child(wing)
	return body

func _make_traffic(rng: RandomNumberGenerator) -> void:
	var dark := _light(Color(0.05, 0.05, 0.07), 0.0)
	var red := _light(Color(1.0, 0.15, 0.10), 3.0)
	var white := _light(Color(0.85, 0.92, 1.0), 2.0)
	var amber := _light(Color(1.0, 0.70, 0.35), 2.0)
	for i in DRONES:
		var drone := Node3D.new()
		_box(drone, Vector3(0.55, 0.14, 0.35), Vector3.ZERO, dark)
		_box(drone, Vector3(1.1, 0.04, 0.06), Vector3(0, 0.06, 0), dark)
		_box(drone, Vector3(0.24, 0.18, 0.22), Vector3(0, -0.18, 0), dark)
		_box(drone, Vector3(0.07, 0.05, 0.07), Vector3(0.3, -0.02, 0.0), white)
		var beacon := _box(drone, Vector3(0.1, 0.07, 0.1), Vector3(-0.2, 0.1, 0.0), red)
		add_child(drone)
		var speed := rng.randf_range(3.0, 5.0) * (1.0 if i % 2 == 0 else -1.0)
		_crossing.append([drone, rng.randf() * DRONE_LANE, rng.randf_range(-28.0, 10.0), rng.randf_range(6.0, 9.0), speed, DRONE_LANE, beacon])
	for i in FLYERS:
		var flyer := Node3D.new()
		var inbound := i % 2 == 0
		_box(flyer, Vector3(1.6, 0.35, 0.5), Vector3.ZERO, dark)
		_box(flyer, Vector3(0.35, 0.28, 0.3), Vector3(0.8 if inbound else -0.8, 0.0, 0.0), white if inbound else amber)
		var beacon := _box(flyer, Vector3(0.3, 0.3, 0.3), Vector3(0.0, 0.3, 0.0), red)
		add_child(flyer)
		var speed := rng.randf_range(9.0, 16.0) * (1.0 if inbound else -1.0)
		_crossing.append([flyer, rng.randf() * FLYER_LANE, rng.randf_range(-230.0, -90.0), rng.randf_range(22.0, 60.0), speed, FLYER_LANE, beacon])

func _light(color: Color, energy: float) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.albedo_color = color * maxf(energy * 0.6, 1.0)
	material.disable_fog = true
	return material

func _box(parent: Node3D, size: Vector3, at: Vector3, material: Material) -> MeshInstance3D:
	var node := MeshInstance3D.new()
	var mesh := BoxMesh.new()
	mesh.size = size
	node.mesh = mesh
	node.material_override = material
	node.position = at
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	parent.add_child(node)
	return node

func _make_embers() -> void:
	_embers = GPUParticles3D.new()
	var process := ParticleProcessMaterial.new()
	process.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	process.emission_box_extents = Vector3(32.0, 0.5, 32.0)
	process.direction = Vector3.UP
	process.spread = 25.0
	process.initial_velocity_min = 0.3
	process.initial_velocity_max = 1.1
	process.gravity = Vector3(0.25, 0.35, 0.0)
	process.scale_min = 0.5
	process.scale_max = 1.2
	process.color = Color(1.0, 0.55, 0.2)
	_embers.process_material = process
	var quad := QuadMesh.new()
	quad.size = Vector2(0.07, 0.07)
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.billboard_mode = BaseMaterial3D.BILLBOARD_ENABLED
	material.vertex_color_use_as_albedo = true
	material.albedo_color = Color(1.0, 0.6, 0.25)
	material.emission_enabled = true
	material.emission = Color(1.0, 0.45, 0.12)
	material.emission_energy_multiplier = 2.5
	quad.material = material
	_embers.draw_pass_1 = quad
	_embers.amount = 70
	_embers.lifetime = 9.0
	_embers.preprocess = 9.0
	_embers.visibility_aabb = AABB(Vector3(-40, -2, -40), Vector3(80, 30, 80))
	_embers.position.y = 0.4
	add_child(_embers)
