extends Node
## The mouse over the world. A click is a press let go where it was: left does the first thing there is to do, right opens
## the menu. Dragged, the left button takes the camera round us and the right one steers us with it; both run. While it
## drags the pointer is held, and is put back where it was. Seen from overhead there is no drag: a press acts at once.

## How far the mouse goes before a press is a drag.
const SLOP := 5.0

var world: Node3D
var _down := {}  # button -> where it was pressed
var _dragging := false
var _travel := 0.0
var _home := Vector2.ZERO

func _init(of: Node3D) -> void:
	world = of
	name = "MouseLook"

func holding() -> bool:
	return not _down.is_empty()

func dragging() -> bool:
	return _dragging

## The right button is down: we face where the camera looks.
func steering() -> bool:
	return _down.has(MOUSE_BUTTON_RIGHT)

func orbiting() -> bool:
	return _down.has(MOUSE_BUTTON_LEFT) and not steering()

func both() -> bool:
	return _down.has(MOUSE_BUTTON_LEFT) and steering()

## A button went down over the world.
func press(button: MouseButton, at: Vector2) -> void:
	if world.rig.overhead:
		if button == MOUSE_BUTTON_LEFT:
			world.click_world(at)
		else:
			world.open_menu(at)
		return
	if _down.is_empty():
		_travel = 0.0
		_home = at
	_down[button] = at
	if both():
		_drag()

func let_go() -> void:
	_down.clear()
	_free()

func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_WINDOW_FOCUS_OUT or what == NOTIFICATION_EXIT_TREE:
		let_go()

func _input(event: InputEvent) -> void:
	if _down.is_empty():
		return
	if event is InputEventMouseMotion:
		_travel += event.relative.length()
		if _travel > SLOP and not _dragging:
			_drag()
		if _dragging:
			world.rig.turn_by(event.relative)
			get_viewport().set_input_as_handled()
	elif event is InputEventMouseButton and not event.pressed and _down.has(event.button_index):
		var at: Vector2 = _down[event.button_index]
		_down.erase(event.button_index)
		if _dragging:
			get_viewport().set_input_as_handled()
			if _down.is_empty():
				_free()
		elif event.button_index == MOUSE_BUTTON_LEFT:
			world.click_world(at)
		else:
			world.open_menu(at)

func _drag() -> void:
	_dragging = true
	world.menu.close()
	if DisplayServer.get_name() != "headless":
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED

func _free() -> void:
	_dragging = false
	if Input.mouse_mode == Input.MOUSE_MODE_CAPTURED:
		Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
		get_viewport().warp_mouse(_home)
