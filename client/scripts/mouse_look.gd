extends Node
## The mouse over the world. A click is a press let go where it was: left does the first thing there is to do, right opens
## the menu. Dragged, the left button takes the camera round us and the right one steers us with it; both run. While it
## drags the pointer is held, and is put back where it was. Only the
## controls behind us drag: with the others a press acts at once, and with the click controls the left button held on the
## ground goes on walking us towards the pointer.

## How far the mouse goes before a press is a drag.
const SLOP := 5.0

## How long a press is a click before it is a hold, and how often a hold sends us on, in seconds.
const HOLD := 0.25
const AGAIN := 0.2

var world: Node3D
var _walking := false  # the left button went down on the ground and is still down
var _held_for := 0.0
var _sent_to := Vector2i.ZERO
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
	if world.rig.controls != world.rig.BEHIND:
		if button == MOUSE_BUTTON_LEFT:
			_walking = world.rig.clicks and world.click_world(at) == "walk"
			_held_for = 0.0
		else:
			world.open_menu(at)
		return
	if _down.is_empty():
		_travel = 0.0
		_home = at
	_down[button] = at
	if both():
		_drag()

## The left button is held on from a click that walked us.
func leading() -> bool:
	return _walking and _held_for >= HOLD

func _process(delta: float) -> void:
	if not _walking:
		return
	var before := _held_for
	_held_for += delta
	if _held_for < HOLD or world.menu.visible or not world.pointer_in_world(world.pointer()):
		return
	if before >= HOLD and floori(before / AGAIN) == floori(_held_for / AGAIN):
		return
	var tile: Variant = world.tile_at_screen(world.pointer())
	if tile != null and (tile != _sent_to or before < HOLD):
		_sent_to = tile
		world.lead_to(tile)

func let_go() -> void:
	_walking = false
	_down.clear()
	_free()

func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_WINDOW_FOCUS_OUT or what == NOTIFICATION_EXIT_TREE:
		let_go()

func _input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT and not event.pressed:
		_walking = false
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
