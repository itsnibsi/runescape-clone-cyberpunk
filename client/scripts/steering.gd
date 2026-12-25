extends Node
## Moving ourselves by keys and mouse (ADR 0037): what is held becomes a speed, `ContentLibrary.slide` takes it along the
## walls, and `GameConnection.steer_to` stands us there at once and tells the server. Directions are headings: radians
## clockwise from north; the camera at `yaw` looks along the heading `-yaw`. Seen from overhead, what is held goes by the
## screen and not by where we face: we turn the way we run, and for a moment to whom we strike.

const Keybinds := preload("res://scripts/ui/keybinds.gd")
const Accessibility := preload("res://scripts/ui/accessibility.gd")

const TURN_SPEED := 2.9  # radians a second, by key
## How soon the speed follows what is held: starting and turning, stopping, and in the air. Larger is sooner.
const GRIP := 13.0
const GRIP_STOP := 17.0
const GRIP_AIR := 3.5
const STILL := 0.05
const WALK_SPEED := 1.8
## A jump is only for show: nothing in the world is jumped over.
const JUMP_SPEED := 7.4
const GRAVITY_HELD := 20.0
const GRAVITY_LET_GO := 34.0
const GRAVITY_FALL := 30.0
## A jump pressed this long before landing still counts.
const JUMP_EARLY := 0.14
const DODGE_SECONDS := 0.36
const DODGE_SPEED := 13.0  # above running, falling to nothing
const DODGE_LEAN := 0.55
## Longer than the server takes, whose clock is not ours.
const REFILL_SLACK := 1.08
## How soon the camera comes round behind us as we go.
const SWING := 4.0

## Overhead: how soon the body turns the way it runs, and how long it keeps to whom we struck at.
const TURN_GRIP := 18.0
const STRIKE_SECONDS := 0.35

var world: Node3D
var heading := 0.0
var velocity := Vector2.ZERO  # tiles a second, east and north
var height := 0.0
var autorun := false
var dodges := 0
var most_dodges := 0

var _rules := {}
var _rise := 0.0
var _jump_wanted := 0.0
var _dodging := 0.0
var _dodge_way := Vector2.ZERO
var _refill := 0.0
## The server has turned us since we last steered: the heading is read from the body again.
var _lost := true
var _under_way := false
var _striking := 0.0
var _strike_way := 0.0

func _init(of: Node3D) -> void:
	world = of
	name = "Steering"

func _ready() -> void:
	_rules = world.conn.steering_rules()
	most_dodges = _rules.dodges
	dodges = most_dodges

## Whether we are going somewhere by our own steering.
func moving() -> bool:
	return velocity != Vector2.ZERO

## 0 standing, 1 walking, 2 running, as the body shows it.
func motion() -> int:
	var speed := velocity.length()
	return 0 if speed < 0.4 else (1 if speed < 3.0 else 2)

func allowed() -> bool:
	return world._can_send() and not world.riding and not world.cinema.active and not world.rig.locked \
			and world.views.has(world.conn.own_id()) and not world.editing_map()

func jump() -> void:
	_jump_wanted = JUMP_EARLY

func dodge() -> void:
	if not allowed() or dodges < 1 or _dodging > 0.0 or height > 0.0:
		return
	dodges -= 1
	_dodging = DODGE_SECONDS
	var held := _held()
	if held == Vector2.ZERO and world.rig.controls != world.rig.BEHIND:
		_dodge_way = _to_cursor()
	else:
		# With nothing held it is a step back.
		_dodge_way = _turned(held.normalized() if held != Vector2.ZERO else Vector2(0, -1), _ahead())
	world.conn.dodge()

## Turn to `at` at once, and keep to it for a moment though we run another way (overhead).
func strike(at: Vector3) -> void:
	var to: Vector3 = at - world.views[world.conn.own_id()].position
	if not allowed() or Vector2(to.x, to.z).length() < 0.01:
		return
	_strike_way = atan2(to.x, -to.z)
	_striking = STRIKE_SECONDS

## Towards the pointer, or the way we face when it is not over the ground.
func _to_cursor() -> Vector2:
	var at: Vector2 = world.pointer()
	var camera: Camera3D = world.rig.camera
	var ground: Variant = world._ground_hit(camera.project_ray_origin(at), camera.project_ray_normal(at))
	if ground != null:
		var to: Vector3 = ground - world.views[world.conn.own_id()].position
		if Vector2(to.x, to.z).length() > 0.5:
			return Vector2(to.x, -to.z).normalized()
	var facing: float = PI - world.views[world.conn.own_id()].facing()
	return Vector2(sin(facing), cos(facing))

func face_camera() -> void:
	heading = -world.rig.yaw
	_lost = false

func stop() -> void:
	velocity = Vector2.ZERO
	autorun = false
	_dodging = 0.0

## The heading that what is held is measured from: ours, or up the screen.
func _ahead() -> float:
	return -world.rig.yaw if world.rig.overhead else heading

## What is held, as (right, forward) of `_ahead`. With the click controls the keys turn the camera, not us.
func _held() -> Vector2:
	if world.rig.clicks:
		return Vector2.ZERO
	if world.rig.keys_blocked:
		return Vector2(0, 1) if autorun else Vector2.ZERO
	var binds: Variant = Keybinds.current
	var ahead := float(binds.held("forward")) - float(binds.held("back"))
	var side := float(binds.held("strafe_right")) - float(binds.held("strafe_left"))
	if world.mouse_look.steering() or world.rig.overhead:
		side += float(binds.held("turn_right")) - float(binds.held("turn_left"))
	if world.mouse_look.both():
		ahead = 1.0
	if ahead != 0.0 and (binds.held("forward") or binds.held("back")):
		autorun = false
	if autorun:
		ahead = 1.0
	return Vector2(clampf(side, -1.0, 1.0), clampf(ahead, -1.0, 1.0))

static func _turned(way: Vector2, by: float) -> Vector2:
	return Vector2(way.x * cos(by) + way.y * sin(by), way.y * cos(by) - way.x * sin(by))

func update(delta: float) -> void:
	if dodges < most_dodges:
		_refill += delta
		if _refill >= _rules.refill * REFILL_SLACK:
			_refill = 0.0
			dodges += 1
	if not allowed():
		stop()
		_lost = true
		height = 0.0
		return
	var own: int = world.conn.own_id()
	var view: Node3D = world.views[own]
	if is_nan(world.conn.entity_heading(own)) or view.looking():
		_lost = true
	var held := _held()
	var turn := _turn_held()
	if _lost and (held != Vector2.ZERO or turn != 0.0 or _dodging > 0.0) and not world.mouse_look.steering():
		heading = PI - view.facing()
		_lost = false
	if world.mouse_look.steering() and (world.mouse_look.dragging() or held != Vector2.ZERO):
		face_camera()
	if world.rig.overhead:
		_turn_body(held, delta)
	if turn != 0.0:
		heading = wrapf(heading + turn * TURN_SPEED * delta, -PI, PI)
		if not world.mouse_look.orbiting():
			world.rig.turn_yaw(-turn * TURN_SPEED * delta)
	_go(own, held, delta)
	_fly(delta)
	view.set_air(height, _dodge_lean())
	if moving() and not world.mouse_look.holding():
		world.rig.swing_to(-heading, 1.0 - exp(-SWING * delta))
	if moving() and not _under_way:
		world.steered_off()
	if world.rig.clicks and _under_way and not moving():
		_lost = true  # the dodge is over: whoever walks us or turns us next is the server
	_under_way = moving()

func _turn_body(held: Vector2, delta: float) -> void:
	_striking -= delta
	if held == Vector2.ZERO:
		return  # standing, the server turns us to what we do
	var way := _turned(held, _ahead())
	heading = _strike_way if _striking > 0.0 else lerp_angle(heading, atan2(way.x, way.y), 1.0 - exp(-TURN_GRIP * delta))

func _turn_held() -> float:
	if world.rig.keys_blocked or world.mouse_look.steering() or world.rig.controls != world.rig.BEHIND:
		return 0.0
	return float(Keybinds.current.held("turn_right")) - float(Keybinds.current.held("turn_left"))

func _go(own: int, held: Vector2, delta: float) -> void:
	var speed: float = _rules.back if held.y < 0.0 and not world.rig.overhead else (_rules.run if world.run_enabled else WALK_SPEED)
	var wanted := _turned(held.normalized(), _ahead()) * minf(speed, _rules.run if world.run_enabled else WALK_SPEED)
	var grip := GRIP_AIR if height > 0.0 else (GRIP if wanted != Vector2.ZERO else GRIP_STOP)
	velocity = velocity.lerp(wanted, 1.0 - exp(-grip * delta))
	var by := velocity
	if _dodging > 0.0:
		by = _dodge_way * (_rules.run + DODGE_SPEED * _dodging / DODGE_SECONDS)
		velocity = by.limit_length(_rules.run)
		_dodging -= delta
	elif wanted == Vector2.ZERO and velocity.length() < STILL:
		velocity = Vector2.ZERO
	var from: Vector2 = world.conn.entity_position(own)
	if by == Vector2.ZERO or velocity == Vector2.ZERO:
		# Turning on the spot, unless the server is walking us or we have not steered at all.
		if not _lost and world.conn.entity_motion(own) == 0:
			world.conn.steer_to(from, heading)
		return
	# A long frame is not made up for: the server would not believe it.
	by *= minf(delta, 0.1)
	world.conn.steer_to(from + by if world._library == null else world._library.slide(from, by, world.plane), heading)

func _fly(delta: float) -> void:
	_jump_wanted -= delta
	if height <= 0.0 and _jump_wanted > 0.0:
		_jump_wanted = 0.0
		_rise = JUMP_SPEED
	elif height <= 0.0 and _rise <= 0.0:
		return
	var pull := GRAVITY_FALL
	if _rise > 0.0:
		pull = GRAVITY_HELD if Keybinds.current.held("jump") else GRAVITY_LET_GO
	_rise -= pull * delta
	height += _rise * delta
	if height <= 0.0:
		height = 0.0
		_rise = 0.0

## How far the body leans into a dodge, and which way (east, north).
func _dodge_lean() -> Vector2:
	if _dodging <= 0.0 or Accessibility.reduced_motion:
		return Vector2.ZERO
	return _dodge_way * DODGE_LEAN * sin(PI * _dodging / DODGE_SECONDS)
