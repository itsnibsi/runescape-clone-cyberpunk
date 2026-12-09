extends Node3D
## Orbit camera: middle-mouse drag, W A S D or the arrow keys to orbit, scroll to zoom (clamped). The rig sits on the followed
## target; the camera hangs behind it at `distance`, tilted down by `pitch`.

const MIN_DISTANCE := 5.0
const MAX_DISTANCE := 32.0
const MIN_PITCH := deg_to_rad(20.0)
const MAX_PITCH := deg_to_rad(80.0)
const KEY_YAW_SPEED := 1.8
const KEY_PITCH_SPEED := 1.2
const MOUSE_SENSITIVITY := 0.005
const FOLLOW_SPEED := 10.0

var yaw := 0.0
var pitch := deg_to_rad(52.0)
var distance := 14.0
var camera: Camera3D
## Set while a screen is open over the game. Mouse input is blocked by the screen itself; held keys are not.
var keys_blocked := false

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

func snap_to(target: Vector3) -> void:
	position = target

func follow(target: Vector3, delta: float) -> void:
	position = position.lerp(target, 1.0 - exp(-FOLLOW_SPEED * delta))

func _process(delta: float) -> void:
	if keys_blocked:
		return
	var turn := clampf(_key_axis(KEY_LEFT, KEY_RIGHT) + _letter_axis(KEY_A, KEY_D), -1.0, 1.0)
	var tilt := clampf(_key_axis(KEY_DOWN, KEY_UP) + _letter_axis(KEY_S, KEY_W), -1.0, 1.0)
	if turn != 0.0 or tilt != 0.0:
		yaw += turn * KEY_YAW_SPEED * delta
		pitch = clampf(pitch + tilt * KEY_PITCH_SPEED * delta, MIN_PITCH, MAX_PITCH)
		_apply()

func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed:
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			distance = clampf(distance * 0.9, MIN_DISTANCE, MAX_DISTANCE)
			_apply()
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			distance = clampf(distance * 1.1, MIN_DISTANCE, MAX_DISTANCE)
			_apply()
	elif event is InputEventMouseMotion and Input.is_mouse_button_pressed(MOUSE_BUTTON_MIDDLE):
		yaw -= event.relative.x * MOUSE_SENSITIVITY
		pitch = clampf(pitch + event.relative.y * MOUSE_SENSITIVITY, MIN_PITCH, MAX_PITCH)
		_apply()

func _key_axis(negative: Key, positive: Key) -> float:
	return float(Input.is_key_pressed(positive)) - float(Input.is_key_pressed(negative))

## By position on the keyboard, so the cluster stays together on other layouts.
func _letter_axis(negative: Key, positive: Key) -> float:
	return float(Input.is_physical_key_pressed(positive)) - float(Input.is_physical_key_pressed(negative))

func _apply() -> void:
	# The rig turns by yaw then tilts down by pitch; the camera sits `distance` behind its pivot looking at it.
	rotation = Vector3(-pitch, yaw, 0.0)
	if camera:
		camera.position = Vector3(0.0, 0.0, distance)
