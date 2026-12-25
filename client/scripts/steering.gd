extends Node
## The dodge, the one move we make by ourselves (ADR 0040): it throws us towards the pointer at once. `ContentLibrary.slide`
## takes us along the walls, and `GameConnection.steer_to` stands us there and tells the server. All other walking is
## ordered with a click and done by the server. Directions are (east, north); headings are radians clockwise from north.

const Accessibility := preload("res://scripts/ui/accessibility.gd")

## How soon we come to rest once thrown. Larger is sooner.
const GRIP_STOP := 17.0
const STILL := 0.05
const DODGE_SECONDS := 0.36
const DODGE_SPEED := 13.0  # above running, falling to nothing
const DODGE_LEAN := 0.55
## Longer than the server takes, whose clock is not ours.
const REFILL_SLACK := 1.08

var world: Node3D
var heading := 0.0
var velocity := Vector2.ZERO  # tiles a second, east and north
var dodges := 0
var most_dodges := 0
## Films walk us about without a click (`film_crew.gd`): tiles a second, east and north, and the `heading` with it.
var led := Vector2.ZERO

var _rules := {}
var _dodging := 0.0
var _dodge_way := Vector2.ZERO
var _refill := 0.0

func _init(of: Node3D) -> void:
	world = of
	name = "Steering"

func _ready() -> void:
	_rules = world.conn.steering_rules()
	most_dodges = _rules.dodges
	dodges = most_dodges

## Whether a dodge is carrying us.
func moving() -> bool:
	return velocity != Vector2.ZERO

## 0 standing, 1 walking, 2 running, as the body shows it.
func motion() -> int:
	var speed := velocity.length()
	return 0 if speed < 0.4 else (1 if speed < 3.0 else 2)

func allowed() -> bool:
	return world._can_send() and not world.riding and not world.cinema.active and not world.rig.locked \
			and world.views.has(world.conn.own_id()) and not world.editing_map()

## Aside, towards the pointer or `way` (east, north).
func dodge(way := Vector2.ZERO) -> void:
	if not allowed() or dodges < 1 or _dodging > 0.0:
		return
	dodges -= 1
	_dodging = DODGE_SECONDS
	_dodge_way = way if way != Vector2.ZERO else _to_pointer()
	heading = PI - world.views[world.conn.own_id()].facing()
	world.conn.dodge()
	world.steered_off()

## Towards the pointer, or the way we face when it is not over the ground.
func _to_pointer() -> Vector2:
	var at: Vector2 = world.pointer()
	var camera: Camera3D = world.rig.camera
	var ground: Variant = world._ground_hit(camera.project_ray_origin(at), camera.project_ray_normal(at))
	if ground != null:
		var to: Vector3 = ground - world.views[world.conn.own_id()].position
		if Vector2(to.x, to.z).length() > 0.5:
			return Vector2(to.x, -to.z).normalized()
	var facing: float = PI - world.views[world.conn.own_id()].facing()
	return Vector2(sin(facing), cos(facing))

func stop() -> void:
	velocity = Vector2.ZERO
	_dodging = 0.0

func update(delta: float) -> void:
	if dodges < most_dodges:
		_refill += delta
		if _refill >= _rules.refill * REFILL_SLACK:
			_refill = 0.0
			dodges += 1
	if not allowed():
		stop()
		return
	var own: int = world.conn.own_id()
	_go(own, delta)
	world.views[own].lean(_lean())

func _go(own: int, delta: float) -> void:
	var by := Vector2.ZERO
	if _dodging > 0.0:
		by = _dodge_way * (_rules.run + DODGE_SPEED * _dodging / DODGE_SECONDS)
		velocity = by.limit_length(_rules.run)
		_dodging -= delta
	elif led != Vector2.ZERO:
		velocity = led
		by = led
	elif velocity != Vector2.ZERO:
		velocity = velocity.lerp(Vector2.ZERO, 1.0 - exp(-GRIP_STOP * delta))
		if velocity.length() < STILL:
			velocity = Vector2.ZERO
		by = velocity
	if by == Vector2.ZERO:
		return
	# A long frame is not made up for: the server would not believe it.
	by *= minf(delta, 0.1)
	var from: Vector2 = world.conn.entity_position(own)
	world.conn.steer_to(from + by if world._library == null else world._library.slide(from, by, world.plane), heading)

## How far the body leans into a dodge, and which way (east, north).
func _lean() -> Vector2:
	if _dodging <= 0.0 or Accessibility.reduced_motion:
		return Vector2.ZERO
	return _dodge_way * DODGE_LEAN * sin(PI * _dodging / DODGE_SECONDS)
