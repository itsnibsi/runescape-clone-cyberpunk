extends Node
## The mouse over the world. A press acts at once: left does the first thing there is to do, right opens the menu. The left
## button held on the ground goes on walking us towards the pointer.

## How long a press is a click before it is a hold, and how often a hold sends us on, in seconds.
const HOLD := 0.25
const AGAIN := 0.2

var world: Node3D
var _walking := false  # the left button went down on the ground and is still down
var _held_for := 0.0
var _sent_to := Vector2i.ZERO

func _init(of: Node3D) -> void:
	world = of
	name = "MouseLook"

## A button went down over the world.
func press(button: MouseButton, at: Vector2) -> void:
	if button == MOUSE_BUTTON_LEFT:
		_walking = world.click_world(at)
		_held_for = 0.0
	else:
		world.open_menu(at)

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

func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_WINDOW_FOCUS_OUT or what == NOTIFICATION_EXIT_TREE:
		let_go()

func _input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT and not event.pressed:
		_walking = false
