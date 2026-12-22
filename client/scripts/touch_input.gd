extends Node
## Fingers as the mouse the game is written for. A tap is a left click and holding still is a right click, anywhere. A
## drag turns the camera over the world and is a mouse drag over the interface. Two fingers zoom.

## How far a finger may wander and still be a tap, in interface units.
const SLOP := 14.0
const HOLD_S := 0.45
const ZOOM_STEP := 1.1

var _world: Node3D
var _rig: Node3D
var _fingers := {}  # index -> position
var _start := Vector2.ZERO
var _held := 0.0
## What the first finger is doing: "" (nothing, or already done), "down", "turn" or "drag".
var _doing := ""
var _pinch := 0.0

func _init(world: Node3D) -> void:
	_world = world

func _ready() -> void:
	_rig = _world.rig
	Input.emulate_mouse_from_touch = false

func _exit_tree() -> void:
	Input.emulate_mouse_from_touch = true

func _process(delta: float) -> void:
	if _doing != "down":
		return
	_held += delta
	if _held >= HOLD_S:
		_doing = ""
		_click(_start, MOUSE_BUTTON_RIGHT)

func _input(event: InputEvent) -> void:
	if event is InputEventScreenTouch:
		_touch(event.index, event.position, event.pressed and not event.canceled)
		get_viewport().set_input_as_handled()
	elif event is InputEventScreenDrag:
		_drag(event.index, event.position, event.relative)
		get_viewport().set_input_as_handled()

func _touch(index: int, at: Vector2, pressed: bool) -> void:
	if not pressed:
		_fingers.erase(index)
		if _doing == "down" and _world.cinema.active:
			_world.skip_cinema()
		elif _doing == "down":
			_click(at, MOUSE_BUTTON_LEFT)
		elif _doing == "drag":
			_button(at, MOUSE_BUTTON_LEFT, false)
		_doing = ""
		if _fingers.is_empty():
			_pointer_there(false)
		return
	_fingers[index] = at
	if _fingers.size() == 1:
		_start = at
		_held = 0.0
		_doing = "down"
		_pointer_there(true)
		if not _world.menu.visible:
			_move(at, Vector2.ZERO, 0)
	else:
		if _doing == "drag":
			_button(at, MOUSE_BUTTON_LEFT, false)
		_doing = ""
		_pinch = _spread()

func _drag(index: int, at: Vector2, relative: Vector2) -> void:
	_fingers[index] = at
	if _fingers.size() > 1:
		_zoom(at)
		return
	if _doing == "down" and at.distance_to(_start) > SLOP:
		if _world.pointer_in_world(_start):
			_doing = "turn"
			_pointer_there(false)
		else:
			_doing = "drag"
			_move(_start, Vector2.ZERO, 0)
			_button(_start, MOUSE_BUTTON_LEFT, true)
	if _doing == "turn":
		_rig.turn_by(relative)
	elif _doing == "drag":
		_move(at, relative, MOUSE_BUTTON_MASK_LEFT)

func _spread() -> float:
	var at: Array = _fingers.values()
	return maxf(at[0].distance_to(at[1]), 1.0)

## As wheel steps, so whatever is under the fingers zooms the way it does for a mouse: world, minimap, map or list.
func _zoom(at: Vector2) -> void:
	var now := _spread()
	while now > _pinch * ZOOM_STEP:
		_pinch *= ZOOM_STEP
		_click(at, MOUSE_BUTTON_WHEEL_UP)
	while now < _pinch / ZOOM_STEP:
		_pinch /= ZOOM_STEP
		_click(at, MOUSE_BUTTON_WHEEL_DOWN)

func _click(at: Vector2, button: MouseButton) -> void:
	# An open menu closes when the pointer leaves it, and a tap beside it should close it and do nothing else.
	if not _world.menu.visible:
		_move(at, Vector2.ZERO, 0)
	_button(at, button, true)
	_button(at, button, false)

func _button(at: Vector2, button: MouseButton, pressed: bool) -> void:
	var event := InputEventMouseButton.new()
	event.button_index = button
	event.pressed = pressed
	event.button_mask = MOUSE_BUTTON_MASK_LEFT if pressed and button == MOUSE_BUTTON_LEFT else 0
	_send(event, at)

func _move(at: Vector2, relative: Vector2, mask: int) -> void:
	var event := InputEventMouseMotion.new()
	event.relative = relative
	event.button_mask = mask
	_send(event, at)

func _send(event: InputEventMouse, at: Vector2) -> void:
	# Through `Input`, in window pixels, so that asking where the mouse is gives the finger.
	event.position = get_window().get_final_transform() * at
	event.global_position = event.position
	Input.parse_input_event(event)

## What is under a resting finger is lit and named; under no finger, nothing is.
func _pointer_there(there: bool) -> void:
	_world.notification(NOTIFICATION_WM_MOUSE_ENTER if there else NOTIFICATION_WM_MOUSE_EXIT)
