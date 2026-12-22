extends Node3D
## Orbit camera: middle-mouse drag, W A S D or the arrow keys (as set in `keybinds.gd`) to orbit, scroll to zoom (clamped). The rig sits on the followed
## target; the camera hangs behind it at `distance`, tilted down by `pitch`.

const TileSpace := preload("res://scripts/tile_space.gd")
const Keybinds := preload("res://scripts/ui/keybinds.gd")
const CameraMove := preload("res://scripts/camera_move.gd")

const MIN_DISTANCE := 5.0
const MAX_DISTANCE := 32.0
const MIN_PITCH := deg_to_rad(20.0)
const MAX_PITCH := deg_to_rad(80.0)
const KEY_YAW_SPEED := 1.8
const KEY_PITCH_SPEED := 1.2
const MOUSE_SENSITIVITY := 0.005
const FOLLOW_SPEED := 10.0
## How far the camera keeps above the ground, and how fast it lifts over a slope and settles back.
const CLEARANCE := 1.6
const LIFT_SPEED := 8.0
## Where the sky is worth seeing (`sky_look`), zooming in drops the camera towards the street and looks up: fully at
## `MIN_DISTANCE`, not at all from `SKY_LOOK_BY` out.
const SKY_LOOK_BY := 18.0
const SKY_PITCH := deg_to_rad(-22.0)
const SKY_HEIGHT := 3.2

## Set wherever there is a sky: everywhere but below ground.
var sky_look := false:
	set(value):
		sky_look = value
		_apply()
var yaw := 0.0
var pitch := deg_to_rad(42.0)
var distance := 14.0
var camera: Camera3D
## Set while a screen is open over the game. Mouse input is blocked by the screen itself; held keys are not.
var keys_blocked := false
## Set while a planned move is not the player's to interrupt: no turning, tilting or zooming.
var locked := false
## How fast the camera turns and tilts, by keys and by dragging, as a share of the normal.
var speed := 1.0
## The planned movement under way, if any. The player touching the camera ends it.
var _move: CameraMove
## What is followed, and how far from it a planned move has the camera looking.
var _target := Vector3.ZERO
var _offset := Vector3.ZERO
## Extra tilt that keeps the camera out of a hillside, on top of the player's own `pitch`.
var _lift := 0.0

func _ready() -> void:
	camera = Camera3D.new()
	camera.fov = 60.0
	camera.far = 1200.0
	add_child(camera)
	camera.current = true
	_apply()

func set_angles(new_yaw: float, new_pitch: float) -> void:
	yaw = new_yaw
	pitch = clampf(new_pitch, 0.0, MAX_PITCH)
	_apply()

## Move the camera through `keys` (see `camera_move.gd`), starting from where it is.
func play(keys: Array) -> void:
	_move = CameraMove.new(keys,
			{"yaw": yaw, "pitch": pitch, "distance": distance, "east": _offset.x, "north": -_offset.z})
	_pose(_move.sample(0.0))

func _pose(to: Dictionary) -> void:
	distance = to.distance
	_offset = Vector3(to.east, 0.0, -to.north)
	position = _target + _offset
	set_angles(to.yaw, to.pitch)

func snap_to(target: Vector3) -> void:
	_target = target
	position = target + _offset

func follow(target: Vector3, delta: float) -> void:
	_target = _target.lerp(target, 1.0 - exp(-FOLLOW_SPEED * delta))
	position = _target + _offset

## The least tilt at which nothing of the ground stands between the camera and what it looks at.
func _clear_pitch() -> float:
	if position.y < TileSpace.surface(position.x, position.z) - 1.0:
		return 0.0  # below ground level: there is no hillside over a cellar
	var needed := 0.0
	var back := Vector3(sin(yaw), 0.0, cos(yaw))
	var steps := int(ceilf(distance / 1.5))
	for i in range(1, steps + 1):
		var along := distance * i / steps
		var tilt := pitch + needed
		var at := position + back * along * cos(tilt)
		var ground := TileSpace.surface(at.x, at.z) + CLEARANCE * along / distance
		while position.y + along * sin(tilt) < ground and tilt < MAX_PITCH:
			tilt += deg_to_rad(3.0)
			at = position + back * along * cos(tilt)
			ground = TileSpace.surface(at.x, at.z) + CLEARANCE * along / distance
		needed = maxf(needed, tilt - pitch)
	return minf(needed, maxf(MAX_PITCH - pitch, 0.0))

func _process(delta: float) -> void:
	var want := _clear_pitch()
	var lift := lerpf(_lift, want, 1.0 - exp(-LIFT_SPEED * delta))
	if absf(lift - _lift) > 0.0001:
		_lift = lift
		_apply()
	if _move != null:
		_pose(_move.advance(delta))
		if _move.done():
			_move = null
	elif _offset != Vector3.ZERO:
		# The player took the camera in the middle of a move: come back to them.
		_offset = _offset.lerp(Vector3.ZERO, 1.0 - exp(-4.0 * delta))
		if _offset.length() < 0.01:
			_offset = Vector3.ZERO
	if keys_blocked or locked:
		return
	var binds: Variant = Keybinds.current
	var turn := float(binds.held("turn_right")) - float(binds.held("turn_left"))
	var tilt := float(binds.held("tilt_up")) - float(binds.held("tilt_down"))
	if turn != 0.0 or tilt != 0.0:
		_move = null
		yaw += turn * KEY_YAW_SPEED * speed * delta
		pitch = clampf(pitch + tilt * KEY_PITCH_SPEED * speed * delta, MIN_PITCH, MAX_PITCH)
		_apply()

func _unhandled_input(event: InputEvent) -> void:
	if locked:
		return
	if event is InputEventMouseButton and event.pressed:
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			_move = null
			distance = clampf(distance * 0.9, MIN_DISTANCE, MAX_DISTANCE)
			_apply()
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			_move = null
			distance = clampf(distance * 1.1, MIN_DISTANCE, MAX_DISTANCE)
			_apply()
	elif event is InputEventMouseMotion and Input.is_mouse_button_pressed(MOUSE_BUTTON_MIDDLE):
		turn_by(event.relative)

## Turn and tilt by a drag this long: the middle mouse button's, or a finger's.
func turn_by(drag: Vector2) -> void:
	if locked:
		return
	_move = null
	yaw -= drag.x * MOUSE_SENSITIVITY * speed
	pitch = clampf(pitch + drag.y * MOUSE_SENSITIVITY * speed, MIN_PITCH, MAX_PITCH)
	_apply()

func _apply() -> void:
	# The rig turns by yaw then tilts down by pitch; the camera sits `distance` behind its pivot looking at it.
	var angle := pitch + _lift
	var share := smoothstep(MIN_DISTANCE, SKY_LOOK_BY, distance) if sky_look else 1.0
	angle = lerpf(SKY_PITCH, angle, share)
	rotation = Vector3(-angle, yaw, 0.0)
	if camera:
		# The raised pivot is straight up in the world, so undo the tilt for it.
		var raise := Basis(Vector3.RIGHT, angle) * Vector3(0.0, SKY_HEIGHT * (1.0 - share), 0.0)
		camera.position = Vector3(0.0, 0.0, distance) + raise
