extends Node3D
## What moves in a set on the workbench: traffic that keeps its distance and stops at the lights, trains, flyers, people
## on the footways, rain, steam, signals and holograms. A set offers it with `"life": {...}` (see
## `tools/world/megacity.py`). Looks only: nothing here is game state.

const Character := preload("res://scripts/character.gd")

const PEOPLE := ["clerk", "fisher", "hauler", "medic", "shopkeeper", "stationmaster", "traveller", "watcher", "worker"]
const COATS := ["#5b3b34", "#34464f", "#6a5a34", "#2f3238", "#4a5240", "#5a3550", "#7a7468", "#1f4a48"]
## One full turn of the lights: east-west green, amber, north-south green, amber.
const CYCLE := 28.0
## People further from the camera than this are not drawn or moved.
const PEOPLE_SEEN := 75.0
const BRAKING := 7.0

## `people.call()` is where the people are who are really there (in the set's own metres), so traffic stops for them;
## `hidden_at` says whether the cutaway has lowered a point out of sight.
var people := Callable()
var hidden_at := Callable()
## The crowd that is only for looks keeps this far from the player at `focus`, where real people are.
var focus := Vector3.ZERO
var keep_clear := 0.0

var _camera: Camera3D
var _build := Callable()
var _footway := 0.15  # how high the footways stand
var _crossings: Array = []
var _lanes: Array[Dictionary] = []
var _trains: Array[Dictionary] = []
var _flyers: Array[Dictionary] = []
var _walkers: Array[Dictionary] = []
var _lamps: Array[Dictionary] = []
var _moving: Array[Dictionary] = []
var _rain: GPUParticles3D
var _clock := 0.0
var _rng := RandomNumberGenerator.new()
var _originals := {}

## `build.call(name)` makes one model of the kit; `subject` holds the set's items, for those that move.
func start(data: Dictionary, build: Callable, subject: Node3D, camera: Camera3D) -> void:
	_camera = camera
	_build = build
	_crossings = data.get("crossings", [])
	_footway = data.get("footway", 0.15)
	_rng.seed = 7
	for spec: Dictionary in data.get("lanes", []):
		_add_lane(spec)
	for spec: Dictionary in data.get("trains", []):
		var cars: Array[Node3D] = []
		for i in int(spec.cars):
			cars.append(_spawn("train"))
		var a := _point(spec.a)
		var b := _point(spec.b)
		_trains.append({"a": a, "way": a.direction_to(b), "length": a.distance_to(b), "cars": cars,
				"at": float(spec.offset), "speed": float(spec.speed), "stop": absf(float(spec.stop) - a.z), "wait": 0.0})
	for spec: Dictionary in data.get("air", []):
		var a := _point(spec.a)
		var b := _point(spec.b)
		var length := a.distance_to(b)
		for i in int(spec.count):
			var node := _spawn("av_police" if _rng.randf() < 0.15 else "av")
			_flyers.append({"a": a, "way": a.direction_to(b), "length": length, "node": node,
					"at": (i + _rng.randf() * 0.7) * length / spec.count, "speed": float(spec.speed),
					"bob": _rng.randf() * TAU})
	for spec: Dictionary in data.get("walkers", []):
		for i in int(spec.count):
			_add_walker(spec)
	for spot: Array in data.get("standing", []):
		var person := _person()
		person.position = Vector3(spot[0], _footway, spot[1])
		person.rotation_degrees.y = spot[2]
		_walkers.append({"node": person, "speed": 0.0})
	for spot: Array in data.get("signals", []):
		_add_signal(spot)
	for spot: Array in data.get("steam", []):
		_add_steam(Vector3(spot[0], spot[1], spot[2]))
	for move: Array in data.get("move", []):
		var index := int(move[0])
		if index < subject.get_child_count():
			var node := subject.get_child(index) as Node3D
			_moving.append({"node": node, "kind": str(move[1]), "home": node.position, "turn": node.rotation.y})
	if data.get("rain", false):
		_add_rain()

func _exit_tree() -> void:
	for node: Node3D in _originals.values():
		node.free()
	_originals.clear()

func _point(at: Array) -> Vector3:
	return Vector3(at[0], at[1], at[2])

## Each model is built once; what moves are copies that share its meshes.
func _spawn(model: String) -> Node3D:
	if not _originals.has(model):
		var built: Node3D = _build.call(model)
		_originals[model] = built if built != null else Node3D.new()
	var node: Node3D = _originals[model].duplicate()
	add_child(node)
	_no_shadow(node)
	return node

## A crowd's shadows cost more than they show at night.
func _no_shadow(node: Node) -> void:
	for mesh: GeometryInstance3D in node.find_children("*", "GeometryInstance3D", true, false):
		mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF

func _add_lane(spec: Dictionary) -> void:
	var a := _point(spec.a)
	var b := _point(spec.b)
	var length := a.distance_to(b)
	var lane := {"a": a, "way": a.direction_to(b), "length": length, "speed": float(spec.speed),
			"signal": spec.get("signal", ""), "stop": float(spec.get("stop", 0.0)), "traffic": [], "zebras": _zebras(a, b)}
	var at: float = _rng.randf() * spec.spacing
	while at < length - 6.0:
		var kind: String = spec.kinds[_rng.randi() % spec.kinds.size()]
		var long := 10.5 if kind == "bus" else (8.5 if kind.begins_with("truck") else 4.8)
		var node := _spawn(kind)
		node.rotation.y = atan2(lane.way.x, lane.way.z)
		lane.traffic.append({"node": node, "at": at, "speed": lane.speed, "long": long,
				"keen": _rng.randf_range(0.85, 1.12)})
		at += long + spec.spacing * _rng.randf_range(0.35, 1.5)
	_lanes.append(lane)

## Where this lane runs over the crossings, as `[from, to]` metres along it.
func _zebras(a: Vector3, b: Vector3) -> Array:
	var found := []
	if a.y > 1.0:
		return found
	var way := a.direction_to(b)
	for box: Array in _crossings:
		var one := Vector3(box[0], a.y, box[1])
		var two := Vector3(box[2], a.y, box[3])
		var middle := (one + two) / 2.0
		var off := middle - a
		off -= way * off.dot(way)
		# The lane crosses it: it lies within the box's half width to the side.
		var side: float = absf(way.x) * (box[3] - box[1]) / 2.0 + absf(way.z) * (box[2] - box[0]) / 2.0
		if off.length() < side:
			var from: float = minf((one - a).dot(way), (two - a).dot(way))
			found.append([from, maxf((one - a).dot(way), (two - a).dot(way))])
	return found

func _person() -> Node3D:
	var person := Character.new()
	add_child(person)
	person.setup("characters/%s.tscn" % PEOPLE[_rng.randi() % PEOPLE.size()], Color.html(COATS[_rng.randi() % COATS.size()]))
	_no_shadow(person)
	return person

func _add_walker(spec: Dictionary) -> void:
	var a := Vector2(spec.path[0][0], spec.path[0][1])
	var b := Vector2(spec.path[1][0], spec.path[1][1])
	var side := a.direction_to(b).orthogonal() * _rng.randf_range(-spec.spread, spec.spread)
	var person := _person()
	var walker := {"node": person, "a": a + side, "b": b + side, "at": _rng.randf() * a.distance_to(b),
			"way": 1.0 if _rng.randf() < 0.5 else -1.0, "speed": _rng.randf_range(1.0, 1.75)}
	person.play(1)
	_walkers.append(walker)

func _add_signal(spot: Array) -> void:
	var bulbs: Array[StandardMaterial3D] = []
	var post := MeshInstance3D.new()
	var pole := CylinderMesh.new()
	pole.top_radius = 0.07
	pole.bottom_radius = 0.09
	pole.height = spot[1]
	post.mesh = pole
	post.position = Vector3(spot[0], spot[1] / 2.0, spot[2])
	add_child(post)
	for i in 3:
		var bulb := MeshInstance3D.new()
		var ball := SphereMesh.new()
		ball.radius = 0.16
		ball.height = 0.32
		var paint := StandardMaterial3D.new()
		paint.albedo_color = Color.BLACK
		paint.emission_enabled = true
		paint.emission = [Color(1.0, 0.16, 0.1), Color(1.0, 0.62, 0.1), Color(0.2, 1.0, 0.55)][i]
		ball.material = paint
		bulb.mesh = ball
		bulb.position = Vector3(spot[0], spot[1] + 0.35 * (2 - i), spot[2])
		add_child(bulb)
		bulbs.append(paint)
	_lamps.append({"group": str(spot[3]), "bulbs": bulbs})

## 0 red, 1 amber, 2 green.
func _light(group: String) -> int:
	var t := fposmod(_clock - (CYCLE / 2.0 if group == "ns" else 0.0), CYCLE)
	if t < 10.0:
		return 2
	return 1 if t < 12.5 else 0

func _add_steam(at: Vector3) -> void:
	var puffs := GPUParticles3D.new()
	var how := ParticleProcessMaterial.new()
	how.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_SPHERE
	how.emission_sphere_radius = 0.25
	how.direction = Vector3.UP
	how.spread = 14.0
	how.initial_velocity_min = 0.5
	how.initial_velocity_max = 1.1
	how.gravity = Vector3(0.15, 0.12, 0.0)
	how.scale_min = 0.6
	how.scale_max = 1.3
	var grow := Curve.new()
	grow.add_point(Vector2(0.0, 0.25))
	grow.add_point(Vector2(1.0, 1.0))
	var grow_map := CurveTexture.new()
	grow_map.curve = grow
	how.scale_curve = grow_map
	var fade := Gradient.new()
	fade.offsets = PackedFloat32Array([0.0, 0.2, 1.0])
	fade.colors = PackedColorArray([Color(1, 1, 1, 0.0), Color(1, 1, 1, 0.3), Color(1, 1, 1, 0.0)])
	var fade_map := GradientTexture1D.new()
	fade_map.gradient = fade
	how.color_ramp = fade_map
	var soft := GradientTexture2D.new()
	soft.fill = GradientTexture2D.FILL_RADIAL
	soft.fill_from = Vector2(0.5, 0.5)
	soft.fill_to = Vector2(1.0, 0.5)
	var dot := Gradient.new()
	dot.colors = PackedColorArray([Color(1, 1, 1, 0.8), Color(1, 1, 1, 0.0)])
	soft.gradient = dot
	var skin := StandardMaterial3D.new()
	skin.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	skin.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	skin.billboard_keep_scale = true
	skin.vertex_color_use_as_albedo = true
	skin.albedo_color = Color(0.62, 0.66, 0.72)
	skin.albedo_texture = soft
	var quad := QuadMesh.new()
	quad.size = Vector2(1.8, 1.8)
	quad.material = skin
	puffs.process_material = how
	puffs.draw_pass_1 = quad
	puffs.amount = 24
	puffs.lifetime = 4.0
	puffs.preprocess = 4.0
	puffs.position = at
	add_child(puffs)

func _add_rain() -> void:
	_rain = GPUParticles3D.new()
	var how := ParticleProcessMaterial.new()
	how.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	how.emission_box_extents = Vector3(35.0, 1.0, 35.0)
	how.direction = Vector3(0.08, -1.0, 0.03)
	how.spread = 2.0
	how.initial_velocity_min = 22.0
	how.initial_velocity_max = 27.0
	how.gravity = Vector3.ZERO
	var streak := StandardMaterial3D.new()
	streak.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	streak.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	streak.billboard_mode = BaseMaterial3D.BILLBOARD_FIXED_Y
	streak.albedo_color = Color(0.65, 0.75, 0.9, 0.12)
	var quad := QuadMesh.new()
	quad.size = Vector2(0.013, 0.6)
	quad.material = streak
	_rain.process_material = how
	_rain.draw_pass_1 = quad
	_rain.amount = 5000
	_rain.lifetime = 1.3
	_rain.preprocess = 1.3
	_rain.local_coords = false
	_rain.visibility_aabb = AABB(Vector3(-50, -40, -50), Vector3(100, 60, 100))
	add_child(_rain)

func _process(delta: float) -> void:
	delta = minf(delta, 0.1)
	_clock += delta
	_drive(delta)
	_run_trains(delta)
	for flyer: Dictionary in _flyers:
		flyer.at = fposmod(flyer.at + flyer.speed * delta, flyer.length)
		var node: Node3D = flyer.node
		node.position = flyer.a + flyer.way * flyer.at + Vector3.UP * sin(_clock * 0.9 + flyer.bob) * 0.6
		node.rotation.y = atan2(flyer.way.x, flyer.way.z)
	_walk_people(delta)
	for lamp: Dictionary in _lamps:
		var lit := _light(lamp.group)
		for i in 3:
			(lamp.bulbs[i] as StandardMaterial3D).emission_energy_multiplier = 3.0 if i == lit else 0.04
	for move: Dictionary in _moving:
		var node: Node3D = move.node
		if move.kind == "holo_ring":
			node.rotation.y = move.turn + _clock * 0.35
		else:  # the fish swims a slow figure eight
			var t := _clock * 0.22
			node.position = move.home + Vector3(sin(t) * 12.0, sin(t * 3.0) * 0.8, sin(t * 2.0) * 3.5)
			node.rotation.y = move.turn + (0.0 if cos(t) > 0.0 else PI) - cos(t * 2.0) * 0.35 * signf(cos(t))
	if _rain != null:
		var ahead := -_camera.global_basis.z
		var over := _camera.global_position + Vector3(ahead.x, 0.0, ahead.z) * 18.0
		_rain.global_position = Vector3(over.x, _camera.global_position.y + 14.0, over.z)

## Each car keeps off the one in front, waits at a red light, and stops for someone in the road.
func _drive(delta: float) -> void:
	for lane: Dictionary in _lanes:
		var traffic: Array = lane.traffic
		var count := traffic.size()
		var red: bool = lane.signal != "" and _light(lane.signal) != 2
		# Drivers yield to anyone near their lane, a stride before they step into it.
		var waiting: Array[float] = []
		if people.is_valid():
			for at: Vector3 in people.call():
				var from: Vector3 = at - lane.a
				var along: float = from.dot(lane.way)
				if absf(from.y) < 1.0 and (from - lane.way * along).length() < 3.0:
					waiting.append(along)
		for i in count:
			var car: Dictionary = traffic[i]
			var front: float = car.at + car.long / 2.0
			var room := INF
			if count > 1:
				var next: Dictionary = traffic[(i + 1) % count]
				room = fposmod(next.at - next.long / 2.0 - front, lane.length) - 1.5
			if red and lane.stop - front > -0.5:
				room = minf(room, lane.stop - front)
			var held := INF
			for along: float in waiting:
				if along - front > -0.5 and along - front < 30.0:
					held = minf(held, maxf(along - front - 1.5, 0.0))
			# Nobody stops on a crossing: without room to get across, wait before it.
			for zebra: Array in lane.zebras:
				if front <= zebra[0] + 0.05 and front + minf(room, held) < zebra[1] + car.long + 0.5 \
						and front + minf(room, held) > zebra[0]:
					room = minf(room, maxf(zebra[0] - front - 0.3, 0.0))
			room = minf(room, held)
			var wanted: float = minf(lane.speed * car.keen, sqrt(maxf(room, 0.0) * 2.0 * BRAKING))
			car.speed = move_toward(car.speed, wanted, (BRAKING * 2.5 if wanted < car.speed else 3.0) * delta)
			# Whatever its speed, a car never drives into a person.
			car.at = fposmod(car.at + minf(car.speed * delta, maxf(held, 0.0)), lane.length)
			var node: Node3D = car.node
			node.position = lane.a + lane.way * car.at
			node.visible = not (hidden_at.is_valid() and hidden_at.call(node.position + Vector3.UP * 1.5))

func _run_trains(delta: float) -> void:
	for train: Dictionary in _trains:
		var speed: float = train.speed
		if train.wait > 0.0:
			train.wait -= delta
			speed = 0.0
		else:
			var to_go: float = train.stop - train.at
			if to_go > 0.0 and to_go < 60.0:
				speed = maxf(speed * sqrt(to_go / 60.0), 1.2)
			var before: float = train.at
			train.at = fposmod(train.at + speed * delta, train.length)
			if before < train.stop and train.at >= train.stop:
				train.wait = 7.0
		for i in train.cars.size():
			var car: Node3D = train.cars[i]
			var at: float = fposmod(train.at + (train.cars.size() / 2.0 - i - 0.5) * 11.0, train.length)
			car.position = train.a + train.way * at
			car.rotation.y = atan2(train.way.x, train.way.z)
			car.visible = not (hidden_at.is_valid() and hidden_at.call(car.position + Vector3.UP * 1.5))

func _walk_people(delta: float) -> void:
	var eye := _camera.global_position
	for walker: Dictionary in _walkers:
		var person: Node3D = walker.node
		if walker.speed > 0.0:
			var length: float = walker.a.distance_to(walker.b)
			var next: float = walker.at + walker.way * walker.speed * delta
			if next < 0.0 or next > length:
				walker.way = -walker.way
				next = clampf(next, 0.0, length)
			var here: Vector2 = walker.a.move_toward(walker.b, walker.at)
			var there: Vector2 = walker.a.move_toward(walker.b, next)
			# At the kerb, wait until the traffic there has stopped.
			var road := _road_at(there)
			if road != "" and _road_at(here) == "" and _light(road) != 0:
				person.play(0)
			else:
				walker.at = next
				person.play(1)
				var heading: Vector2 = (walker.b - walker.a) * walker.way
				person.rotation.y = atan2(heading.x, heading.y)
				person.position = Vector3(there.x, 0.0 if _road_at(there) != "" else _footway, there.y)
		var seen := eye.distance_to(to_global(person.position)) < PEOPLE_SEEN \
				and person.position.distance_to(focus) >= keep_clear
		if seen != person.visible:
			person.visible = seen
			for player: AnimationPlayer in person.find_children("*", "AnimationPlayer", true, false):
				player.active = seen

## Which light rules the carriageway under a point of a main road, or "" on the footway.
func _road_at(at: Vector2) -> String:
	if at.y > 48.0 and at.y < 62.0:
		return "ew"
	return "ns" if at.x > 60.0 and at.x < 67.0 else ""
