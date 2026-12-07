extends Control
## A row of icons, one per window, that shows and hides them. Icons are simple drawn shapes until the art pass.

signal pressed(id: String)

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

var _buttons := {}  # id -> Control
var _lit := {}  # id -> bool

func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_PASS
	resized.connect(_arrange)

func add_icon(id: String, title: String) -> void:
	var button := Control.new()
	button.tooltip_text = title
	button.mouse_filter = Control.MOUSE_FILTER_PASS
	button.draw.connect(_draw_icon.bind(button, id))
	button.gui_input.connect(func(event: InputEvent) -> void:
		if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
			button.accept_event()
			if event.pressed:
				pressed.emit(id))
	add_child(button)
	_buttons[id] = button
	_arrange()

## An icon is lit while its window is in view.
func show_lit(id: String, lit: bool) -> void:
	if _lit.get(id) != lit:
		_lit[id] = lit
		_buttons[id].queue_redraw()

func icon_rect(id: String) -> Rect2:
	return _buttons[id].get_global_rect()

func _arrange() -> void:
	var count := _buttons.size()
	if count == 0:
		return
	var side := floorf(minf(size.y, size.x / count))
	var left := floorf((size.x - side * count) / 2.0)
	for button: Control in _buttons.values():
		button.position = Vector2(left, floorf((size.y - side) / 2.0))
		button.size = Vector2(side, side)
		button.queue_redraw()
		left += side

## Shapes are laid out on a 24 x 24 grid and scaled to the button.
func _draw_icon(on: Control, id: String) -> void:
	var lit: bool = _lit.get(id, false)
	var color := UiTheme.AMBER if lit else Color(UiTheme.DIM, 0.7)
	on.draw_style_box(UiTheme.theme().get_stylebox("normal" if lit else "pressed", "Button"),
		Rect2(Vector2.ONE, on.size - Vector2(2.0, 2.0)))
	on.draw_set_transform(Vector2.ZERO, 0.0, on.size / 24.0)
	match id:
		"minimap":
			on.draw_arc(Vector2(12, 12), 7.0, 0.0, TAU, 24, color, 1.5, true)
			on.draw_colored_polygon([Vector2(12, 6), Vector2(15, 13), Vector2(9, 13)], color)
		"messages":
			on.draw_rect(Rect2(5, 6, 14, 10), color, false, 1.5)
			on.draw_colored_polygon([Vector2(7, 16), Vector2(11, 16), Vector2(7, 20)], color)
		"inventory":
			on.draw_rect(Rect2(6, 9, 12, 10), color, false, 1.5)
			on.draw_arc(Vector2(12, 9), 4.0, PI, TAU, 16, color, 1.5, true)
		"equipment":
			on.draw_circle(Vector2(12, 7), 3.0, color)
			on.draw_polyline([Vector2(6, 19), Vector2(7, 13), Vector2(12, 11), Vector2(17, 13), Vector2(18, 19)],
				color, 1.5, true)
		"skills":
			for bar: Rect2 in [Rect2(6, 13, 3, 6), Rect2(11, 9, 3, 10), Rect2(16, 5, 3, 14)]:
				on.draw_rect(bar, color)
