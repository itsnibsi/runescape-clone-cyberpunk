extends Node3D
## Everything past the edge of the map: far hills and a tree line, the far landmarks, a seam-free ground colour, and a
## few living touches: bats, drifting embers, courier drones and the City's air traffic. It all follows the camera's
## target, so nothing is reached; but a landmark is a real place (git history), drawn on its true bearing and
## larger the nearer you are to it. The sky itself is `sky.gdshader`.
## Colours are matched to the sky's horizon and the fog so the land fades into the glow without a line.

const Atmosphere := preload("res://scripts/atmosphere.gd")
const Models := preload("res://scripts/models.gd")
const HORIZON := Atmosphere.HORIZON
const RING := 430.0
const SEED := 20261209
## Where the landmarks stand, in tiles east and north: the middles of their map squares.
const CITY_AT := Vector2(17 * 64 + 32, 1 * 64 + 32)
const MOUNTAIN_AT := Vector2(8 * 64 + 32, -2 * 64 + 32)
## The middle of the Dead Tower's front, and the furthest it is drawn.
const DEAD_TOWER_AT := Vector2(22, 116)
const TOWER_RING := 330.0
## The lit windows are this much larger than the far tower they hang on, and turn about its middle, so that from afar the
## dark glass behind them never shows through.
const LIT_SIZE := 1.008
const LIT_MIDDLE := Vector3(0.0, 0.0, -27.6)
## The other towers: model, where it stands (tiles east and north), the furthest it is drawn, its size and its turn.
const FAR: Array[Array] = [
	["far_needle", Vector2(1120, 110), 340.0, 1.0, 0.4], ["far_slab", Vector2(1080, 330), 330.0, 1.0, -1.1],
	["far_twins", Vector2(1150, -120), 345.0, 1.0, -1.6], ["far_billboard", Vector2(980, 230), 300.0, 0.9, -1.4],
	["far_stack", Vector2(1010, -10), 310.0, 1.0, -1.5], ["far_slab", Vector2(1200, -300), 350.0, 0.8, -0.6],
	["far_crane", Vector2(900, 480), 320.0, 1.0, -0.9], ["far_ziggurat", Vector2(760, 700), 340.0, 1.1, -0.7],
	["far_arch", Vector2(224, 608), 330.0, 1.0, 0.1], ["far_wreck", Vector2(-420, 560), 320.0, 1.0, 0.7],
	["far_dome", Vector2(-330, 190), 300.0, 0.9, 1.3], ["far_stack", Vector2(-190, 420), 310.0, 0.8, 0.5],
	["far_wreck", Vector2(420, -520), 330.0, 0.8, 2.8], ["far_dome", Vector2(-120, -420), 320.0, 0.8, 3.4],
]
## The Western Range, where the Line comes from, past the end of the map.
const RANGE_AT := Vector2(-15 * 64 + 32, 32)
const RANGE_RING := RING + 20.0  # behind the near hills, in front of the far ones
## Where their sizes are drawn for: the junction's square.
const SEEN_FROM := Vector2(32, 32)
## How far a landmark may shrink and grow from that size.
const SMALLEST := 0.6
const LARGEST := 2.6
## In front of the hills.
const MOUNTAIN_RING := RING - 5.0
const GULLS := 7
## Embers in the air of the open country; a place's air may hold up to twice as many (`embers` in `region_air.gd`).
const EMBERS := 36
const BATS := 6
## Courier drones low overhead and the City's air traffic far off: how many, and how long their straight lanes are.
const DRONES := 3
const DRONE_LANE := 130.0
const FLYERS := 7
const FLYER_LANE := 700.0

var _bats: Array = []  # [node, radius, height, speed, phase, wobble]
var _far_towers: Array = []  # [node, where it stands, the furthest it is drawn, size]
var _dead_tower: Node3D
var _lit: Array = []  # [node, the placed object it stands for]
var _landmarks: Array = []  # [node, where it really is, how far out it is drawn]
var _gulls: Array = []  # [node, radius, height, speed, phase]
var _crossing: Array = []  # [node, start along x, z, height, speed, lane length, beacon or null]
var _clock := 0.0
var _embers: GPUParticles3D
var _land := _material()  # what every far hill is drawn with

func _ready() -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = SEED
	_hills(rng, RING + 40.0, 18.0, 40.0, HORIZON * Color(0.50, 0.50, 0.62), 0.0, 3.0)
	_hills(rng, RING, 8.0, 24.0, HORIZON * Color(0.28, 0.28, 0.38), 0.0, 4.5)
	_mountain(rng)
	_western_range()
	_towers()
	_make_bats(rng)
	_make_traffic(rng)
	_make_embers()

## The bearing of a landmark (radians from east, towards north) and how large to draw it, seen from a tile.
static func placement(landmark: Vector2, from: Vector2) -> Dictionary:
	var to := landmark - from
	var size := SEEN_FROM.distance_to(landmark) / maxf(to.length(), 1.0)
	return {"bearing": to.angle(), "scale": clampf(size, SMALLEST, LARGEST)}

## Colour the far land for the air it is seen through (`region_air.gd`): the hills keep their shade against the horizon.
func breathe(look: Dictionary) -> void:
	var now: Color = (look.fog as Color).srgb_to_linear()
	var made := HORIZON.srgb_to_linear()
	_land.albedo_color = Color(now.r / made.r, now.g / made.g, now.b / made.b).linear_to_srgb()
	_embers.amount_ratio = clampf(look.embers / 2.0, 0.0, 1.0)
	_embers.visible = look.embers > 0.02

## Follow the camera's target: the far things stay far, and only the landmarks turn and grow with where it is.
func follow(target: Vector3, delta: float) -> void:
	position = Vector3(target.x, 0.0, target.z)
	_clock += delta
	_place_towers(Vector2(target.x, -target.z))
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
	_mesh(verts, colors, indices, _land)

# ---- the far towers ----

## The City in the east, ruins all round, and the Dead Tower itself once its own square is too far away to be drawn.
func _towers() -> void:
	for far: Array in FAR:
		var tower := _model(far[0])
		tower.rotation.y = far[4]
		_far_towers.append([tower, far[1], far[2], far[3]])
	_dead_tower = _model("tower_far")

func _model(kind: String) -> Node3D:
	var node := (load("res://models/neon/tower/%s.glb" % kind) as PackedScene).instantiate() as Node3D
	for mesh: MeshInstance3D in node.find_children("*", "MeshInstance3D", true, false):
		mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(node)
	return node

## The far Dead Tower wears what the map puts on the near one's own tile, such as its lit windows, so both always agree.
func dress_tower(library: RefCounted) -> void:
	for lit: Array in _lit:
		(lit[0] as Node3D).queue_free()
	_lit.clear()
	var at := Vector2i(DEAD_TOWER_AT)
	for placed: Dictionary in library.square(Vector2i((DEAD_TOWER_AT / 64.0).floor()), 0).get("objects", []):
		if Vector2i(placed.x, placed.y) != at or not placed.has("var"):
			continue
		var node := Models.from_scene(load("res://models/" + String(library.object(placed.key).model)), placed.key)
		for mesh: GeometryInstance3D in node.find_children("*", "GeometryInstance3D", true, false):
			mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		node.scale = Vector3.ONE * LIT_SIZE
		node.position = LIT_MIDDLE * (1.0 - LIT_SIZE)
		_dead_tower.add_child(node)
		_lit.append([node, placed])
	light_tower(library)

## Show what is there at the player's stage (the library has been told of their vars).
func light_tower(library: RefCounted) -> void:
	for lit: Array in _lit:
		(lit[0] as Node3D).visible = library.is_there(lit[1])

## A tower stands where it stands until that is too far to draw; from there it is drawn on `edge`, as much smaller as
## it would look, though never so small that it stops being a landmark.
func _place_towers(from: Vector2) -> void:
	for far: Array in _far_towers:
		var to: Vector2 = (far[1] as Vector2) - from
		var away := maxf(to.length(), 1.0)
		var size := clampf(far[2] / away, SMALLEST, 1.6) * float(far[3])
		var at := to / away * minf(away, far[2])
		(far[0] as Node3D).position = Vector3(at.x, -3.0, -at.y)
		(far[0] as Node3D).scale = Vector3.ONE * size
	var square := Vector2i((from / 64.0).floor())
	_dead_tower.visible = maxi(absi(square.x), absi(square.y - 1)) > 1
	if _dead_tower.visible:
		var to := DEAD_TOWER_AT - from
		var away := to.length()
		var at := to / away * minf(away, TOWER_RING)
		_dead_tower.position = Vector3(at.x, -1.0, -at.y)
		_dead_tower.scale = Vector3.ONE * clampf(TOWER_RING / away, 0.45, 1.0)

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
	var snow := HORIZON * Color(1.75, 1.6, 1.7)  # lit by the same air as the rest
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
	_hang(_mesh(verts, colors, indices, _land), node, RANGE_RING)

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
	_hang(_mesh(verts, colors, indices, _land), mountain, MOUNTAIN_RING)
	var pale := _light(Color(0.62, 0.58, 0.62), 0.0)
	for i in GULLS:
		var gull := _winged(pale, 3.2)
		mountain.add_child(gull)
		var way := 1.0 if rng.randf() < 0.5 else -1.0
		_gulls.append([gull, rng.randf_range(16.0, 42.0), rng.randf_range(62.0, 88.0), way * rng.randf_range(0.12, 0.25),
			rng.randf() * TAU])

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
	quad.size = Vector2(0.028, 0.028)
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
	_embers.amount = EMBERS * 2
	_embers.amount_ratio = 0.5
	_embers.lifetime = 9.0
	_embers.preprocess = 9.0
	_embers.visibility_aabb = AABB(Vector3(-40, -2, -40), Vector3(80, 30, 80))
	_embers.position.y = 0.4
	add_child(_embers)
