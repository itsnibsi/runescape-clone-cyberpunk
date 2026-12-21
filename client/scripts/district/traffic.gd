extends Node3D
## Vehicles on closed routes that keep their distance, stop at red signals and for anyone in the road, and the signal
## posts that show the lights. A route is `{path, kinds, count, phase, stops}`, a signal group is
## `{cycle, phases: {approach: [offset, green]}}` timed from the wall clock, a post is `[x, height, z, group, approach]`.
## No vehicle is ever created or destroyed once the district stands.

const Paths := preload("res://scripts/district/paths.gd")

const AMBER := 3.0
const BRAKING := 7.0
## Metres off the ground a hovering vehicle rides, and how much it bobs.
const HOVER := 0.45
const BOB := 0.07

var life
var _groups := {}
var _routes: Array[Dictionary] = []
var _posts: Array[Dictionary] = []

func start(data: Dictionary) -> void:
	_groups = data.get("signals", {})
	for spec: Dictionary in data.get("routes", []):
		_add_route(spec)
	for spot: Array in data.get("posts", []):
		_add_post(spot)

func _add_route(spec: Dictionary) -> void:
	var path := Paths.measure(spec.path, 0.03)
	for i in int(spec.count):
		var kind: String = spec.kinds[i % spec.kinds.size()]
		var s: float = path.length * (i + float(spec.phase)) / int(spec.count)
		var spot := Paths.on(path, s)
		var node: Node3D = life.spawn(kind)
		node.position = spot[0]
		_routes.append({"node": node, "path": path, "s": s, "speed": 0.0, "long": life.length_of(kind), "at": spot[0],
				"dir": spot[1], "stops": spec.stops})

## 0 red, 1 amber, 2 green: the light `approach` has at junction `name`.
func state(name: String, approach: String) -> int:
	var group: Dictionary = _groups.get(name, {})
	if group.is_empty() or not group.phases.has(approach):
		return 2
	var phase: Array = group.phases[approach]
	var t := fposmod(Time.get_unix_time_from_system() - float(phase[0]), float(group.cycle))
	if t < float(phase[1]):
		return 2
	return 1 if t < float(phase[1]) + AMBER else 0

## Whether the signal post nearest `at` holds its traffic, so a crossing there may be walked.
func may_walk(at: Vector3) -> bool:
	var best := INF
	var held := true
	for post: Dictionary in _posts:
		var d: float = post.at.distance_to(at)
		if d < best:
			best = d
			held = state(post.group, post.approach) == 0
	return held

func _add_post(spot: Array) -> void:
	var bulbs: Array[StandardMaterial3D] = []
	var pole := CylinderMesh.new()
	pole.top_radius = 0.07
	pole.bottom_radius = 0.09
	pole.height = spot[1]
	var post := MeshInstance3D.new()
	post.mesh = pole
	post.position = Vector3(spot[0], spot[1] / 2.0, spot[2])
	add_child(post)
	var colours := [Color(1.0, 0.16, 0.1), Color(1.0, 0.62, 0.1), Color(0.2, 1.0, 0.55)]
	for i in 3:
		var ball := SphereMesh.new()
		ball.radius = 0.16
		ball.height = 0.32
		var paint := StandardMaterial3D.new()
		paint.albedo_color = Color.BLACK
		paint.emission_enabled = true
		paint.emission = colours[i]
		ball.material = paint
		var bulb := MeshInstance3D.new()
		bulb.mesh = ball
		bulb.position = Vector3(spot[0], spot[1] + 0.35 * (2 - i), spot[2])
		add_child(bulb)
		bulbs.append(paint)
	_posts.append({"group": str(spot[3]), "approach": str(spot[4]), "bulbs": bulbs, "at": Vector3(spot[0], spot[1], spot[2])})

func _process(delta: float) -> void:
	delta = minf(delta, 0.1)
	var there: Array[Vector3] = []
	if life.people.is_valid():
		there.assign(life.people.call())
	for i in _routes.size():
		_drive(i, there, delta)
	for post: Dictionary in _posts:
		var lit := state(post.group, post.approach)
		for i in 3:
			(post.bulbs[i] as StandardMaterial3D).emission_energy_multiplier = 3.0 if i == lit else 0.04

## One vehicle: keeps off the one in front, waits at a red light, and stops for someone in the road.
func _drive(i: int, there: Array[Vector3], delta: float) -> void:
	var car: Dictionary = _routes[i]
	var room := 1000.0
	var front: float = car.s + car.long / 2.0
	for stop: Array in car.stops:
		var ahead := fposmod(float(stop[0]) - front, car.path.length)
		if ahead < 25.0 and state(stop[1], stop[2]) != 2:
			room = minf(room, ahead)
	for j in _routes.size():
		var other: Dictionary = _routes[j]
		if j == i or other.dir.dot(car.dir) < 0.3:
			continue
		var from: Vector3 = other.at - car.at
		var along := from.dot(car.dir)
		if along < 0.0 or (along < 0.05 and j < i) or along > 30.0 or (from - car.dir * along).length() > 1.8:
			continue
		room = minf(room, along - (car.long + other.long) / 2.0 - 1.5)
	for person: Vector3 in there:
		var from: Vector3 = person - car.at
		var along := from.dot(car.dir)
		if along > 0.0 and along < 20.0 and absf(from.y) < 1.0 and (from - car.dir * along).length() < 1.8:
			room = minf(room, along - car.long / 2.0 - 1.5)
	var wanted := minf(8.0, sqrt(maxf(room, 0.0) * 2.0 * BRAKING))
	car.speed = move_toward(car.speed, wanted, (BRAKING * 2.5 if wanted < car.speed else 3.0) * delta)
	car.s = fposmod(car.s + minf(car.speed * delta, maxf(room, 0.0)), car.path.length)
	var spot := Paths.on(car.path, car.s)
	car.at = spot[0]
	car.dir = car.dir.lerp(spot[1], minf(1.0, delta * 8.0)).normalized() if car.dir.dot(spot[1]) > -0.9 else spot[1]
	var node: Node3D = car.node
	node.position = car.at + Vector3.UP * (HOVER + sin(life.clock * 2.3 + i * 1.7) * BOB)
	node.rotation.y = atan2(car.dir.x, car.dir.z)
	node.visible = not life.hidden(car.at + Vector3.UP * 1.5)
