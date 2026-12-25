extends Node3D
## The camera round us: the mouse turns and tilts it (`mouse_look.gd`), the wheel zooms from near to far, and as we go it
## comes round behind us (`steering.gd`). The rig sits at our shoulders; the camera hangs behind it at `distance`, tilted
## down by `pitch`, or looking up when that is below 0. It never goes under the ground: a slope or the street brings it
## nearer. Walls and trees in the way are cut or faded by the map (`step_aside`, `cut_walls`), not by the camera.
## `overhead` is the other way to play: it hangs high, never turns by itself, and tilts lower as it comes nearer.

const TileSpace := preload("res://scripts/tile_space.gd")
const Keybinds := preload("res://scripts/ui/keybinds.gd")
const CameraMove := preload("res://scripts/camera_move.gd")
const Accessibility := preload("res://scripts/ui/accessibility.gd")

const MIN_DISTANCE := 1.8
const MAX_DISTANCE := 32.0
const MIN_PITCH := deg_to_rad(-35.0)
const MAX_PITCH := deg_to_rad(80.0)
const KEY_PITCH_SPEED := 1.2
const MOUSE_SENSITIVITY := 0.005
## Shoulder height, which it turns round.
const PIVOT := 1.45
## How soon it follows: along the ground, and up and down, softer so that steps and slopes do not shake it.
const FOLLOW_SPEED := 22.0
const FOLLOW_RISE := 9.0
const ZOOM_SPEED := 12.0
const ZOOM_STEP := 1.14
## How far it keeps above the ground, and how soon it goes back out once there is room. In it goes at once.
const CLEARANCE := 0.35
const OUT_SPEED := 5.0
## What hangs right before the lens (lanterns, awnings, cables) is not drawn: this share of the way to us, and no more than
## so many metres.
const LENS := 0.28
const LENS_MOST := 2.4
## The nearest the ground brings it.
const NEAREST := 0.6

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
## `distance` as it is reached, and what the ground leaves of it.
var _zoom := 14.0
var _room := MAX_DISTANCE
## Says how much of the way from one point to another walls leave clear (`map_view.gd`).
var clear_share := Callable()
## The three sets of controls while the user chooses (`docs/plans/2026-12-25-click-controls.md`): a click walks and the keys
## turn the camera; the keys steer us with the camera behind; or they go by the screen, seen from overhead.
enum { CLICK, BEHIND, OVERHEAD }
var controls := CLICK:
	set(to):
		if to == controls:
			return
		controls = to
		_move = null
		distance = START[to].distance
		pitch = deg_to_rad(START[to].pitch)
		if camera:
			camera.fov = START[to].fov
		_apply()
const START := {CLICK: {"distance": 14.0, "pitch": 42.0, "fov": 60.0}, BEHIND: {"distance": 8.5, "pitch": 20.0, "fov": 65.0},
	OVERHEAD: {"distance": 16.0, "pitch": 50.0, "fov": 48.0}}
var overhead: bool:
	get:
		return controls == OVERHEAD
var clicks: bool:
	get:
		return controls == CLICK
## The nearest the wheel goes in with the click controls, and how fast their keys turn it.
const CLICK_NEAREST := 5.0
const KEY_YAW_SPEED := 1.8
## With the click controls walls only bring it in when it hangs lower than this: from above they are cut or fade.
const LOW := deg_to_rad(25.0)

## Seen from overhead: how near and far the wheel goes, and how steep it looks down at each.
const HIGH_NEAR := 6.0
const HIGH_FAR := 16.0
const HIGH_TILT_NEAR := deg_to_rad(25.0)
const HIGH_TILT_FAR := deg_to_rad(50.0)

## How steep the overhead camera looks down from this far.
static func high_tilt(from: float) -> float:
	return lerpf(HIGH_TILT_NEAR, HIGH_TILT_FAR, clampf(inverse_lerp(HIGH_NEAR, HIGH_FAR, from), 0.0, 1.0))

## The camera stops this far short of a wall.
const WALL_GAP := 0.25

func _ready() -> void:
	camera = Camera3D.new()
	camera.fov = START[controls].fov
	camera.far = 1200.0
	add_child(camera)
	camera.current = true
	_apply()

func set_angles(new_yaw: float, new_pitch: float) -> void:
	yaw = new_yaw
	pitch = clampf(new_pitch, MIN_PITCH, MAX_PITCH)
	_zoom = distance
	_room = _clear_distance()
	_apply()

## Move the camera through `keys` (see `camera_move.gd`), starting from where it is.
func play(keys: Array) -> void:
	_move = CameraMove.new(keys,
			{"yaw": yaw, "pitch": pitch, "distance": distance, "east": _offset.x, "north": -_offset.z})
	_pose(_move.sample(0.0))

func _pose(to: Dictionary) -> void:
	distance = to.distance
	_offset = Vector3(to.east, 0.0, -to.north)
	_stand()
	set_angles(to.yaw, to.pitch)

func _stand() -> void:
	position = _target + _offset + Vector3.UP * PIVOT

func snap_to(target: Vector3) -> void:
	_target = target
	_stand()
	_zoom = distance
	_room = _clear_distance()
	_apply()

func follow(target: Vector3, delta: float) -> void:
	var share := 1.0 - exp(-FOLLOW_SPEED * delta)
	_target.x = lerpf(_target.x, target.x, share)
	_target.z = lerpf(_target.z, target.z, share)
	_target.y = lerpf(_target.y, target.y, 1.0 - exp(-FOLLOW_RISE * delta))
	_stand()
	var room := _clear_distance()
	_room = room if room < _room else lerpf(_room, room, 1.0 - exp(-OUT_SPEED * delta))
	_apply()

## How far back the camera can hang before the ground is in the way.
func _clear_distance() -> float:
	if position.y < TileSpace.surface(position.x, position.z):
		return MAX_DISTANCE  # on a level below the ground's: there is no hillside over a cellar
	var back := Vector3(sin(yaw) * cos(pitch), sin(pitch), cos(yaw) * cos(pitch))
	var room := MAX_DISTANCE
	if clear_share.is_valid() and not overhead and not (clicks and pitch > LOW):
		var share: float = clear_share.call(position, position + back * _zoom)
		if share < 1.0:
			room = maxf(_zoom * share - WALL_GAP, NEAREST)
	var steps := int(ceilf(_zoom / 0.5))
	for i in range(1, steps + 1):
		var along := _zoom * i / steps
		var at := position + back * along
		if at.y < TileSpace.surface(at.x, at.z) + CLEARANCE:
			return minf(room, maxf(_zoom * (i - 1) / steps, NEAREST))
	return room

func _process(delta: float) -> void:
	_shake(delta)
	_zoom = lerpf(_zoom, distance, 1.0 - exp(-ZOOM_SPEED * delta))
	if _move != null:
		_pose(_move.advance(delta))
		if _move.done():
			_move = null
	elif _offset != Vector3.ZERO:
		# The player took the camera in the middle of a move: come back to them.
		_offset = _offset.lerp(Vector3.ZERO, 1.0 - exp(-4.0 * delta))
		if _offset.length() < 0.01:
			_offset = Vector3.ZERO
	if overhead:
		if _move == null and not locked:
			distance = clampf(distance, HIGH_NEAR, HIGH_FAR)
			pitch = lerpf(pitch, high_tilt(distance), 1.0 - exp(-ZOOM_SPEED * delta))
			_apply()
		return
	if keys_blocked or locked:
		return
	var binds: Variant = Keybinds.current
	var tilt := float(binds.held("tilt_up")) - float(binds.held("tilt_down"))
	var turn := 0.0
	if clicks:
		tilt = clampf(tilt + float(binds.held("forward")) - float(binds.held("back")), -1.0, 1.0)
		turn = float(binds.held("turn_right")) - float(binds.held("turn_left"))
	if tilt != 0.0 or turn != 0.0:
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
			distance = clampf(distance / ZOOM_STEP, CLICK_NEAREST if clicks else MIN_DISTANCE, MAX_DISTANCE)
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			_move = null
			distance = clampf(distance * ZOOM_STEP, MIN_DISTANCE, MAX_DISTANCE)
	elif event is InputEventMouseMotion and Input.is_mouse_button_pressed(MOUSE_BUTTON_MIDDLE):
		turn_by(event.relative)

## Turn and tilt by a drag this long: the mouse's, or a finger's.
func turn_by(drag: Vector2) -> void:
	if locked:
		return
	_move = null
	yaw -= drag.x * MOUSE_SENSITIVITY * speed
	if not overhead:
		pitch = clampf(pitch + drag.y * MOUSE_SENSITIVITY * speed, MIN_PITCH, MAX_PITCH)
	_apply()

## Turn with us as we turn.
func turn_yaw(by: float) -> void:
	if locked or controls != BEHIND:
		return
	_move = null
	yaw += by
	_apply()

## Come round towards `to` by this share of the way.
## Whether heavy blows shake it (Settings > Graphics), and how far it is thrown now, in metres.
var kicks := true
const KICK_FADES := 14.0
var _kick := 0.0
var _kick_way := Vector2.ZERO

## Thrown a little, and back: a heavy blow.
func kick(metres: float) -> void:
	if kicks and not Accessibility.reduced_motion:
		_kick = maxf(_kick, metres)
		_kick_way = Vector2.from_angle(randf() * TAU)

func _shake(delta: float) -> void:
	if _kick == 0.0:
		return
	_kick = 0.0 if _kick < 0.002 else _kick * exp(-KICK_FADES * delta)
	_kick_way = -_kick_way.rotated(0.5)
	camera.h_offset = _kick_way.x * _kick
	camera.v_offset = _kick_way.y * _kick

func swing_to(to: float, share: float) -> void:
	if locked or controls != BEHIND or _move != null:
		return
	yaw = lerp_angle(yaw, to, share)
	_apply()

func _apply() -> void:
	rotation = Vector3(-pitch, yaw, 0.0)
	if camera:
		var back := minf(_zoom, _room)
		camera.position = Vector3(0.0, 0.0, back)
		camera.near = clampf(back * LENS, 0.05, LENS_MOST)
