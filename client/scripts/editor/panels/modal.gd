extends CanvasLayer
## A question over the whole screen. Its buttons close it; `Esc` closes it and does nothing, unless it has to be answered.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const WIDTH := 420

## How many are up, so the shell can leave the keys alone.
static var open_count := 0

var column: VBoxContainer
## Esc does not close it.
var must_answer := false
var buttons := HBoxContainer.new()
var _body := VBoxContainer.new()
var _closed := false

static func is_open() -> bool:
	return open_count > 0

static func make(title: String, message := "") -> CanvasLayer:
	var modal = (load("res://scripts/editor/panels/modal.gd") as GDScript).new()
	modal._build(title, message)
	return modal

func _build(title: String, message: String) -> void:
	layer = 60
	var shade := ColorRect.new()
	shade.color = Color(0.0, 0.0, 0.0, 0.55)
	shade.theme = Kit.theme()
	add_child(shade)
	shade.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var centre := CenterContainer.new()
	shade.add_child(centre)
	centre.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var panel := PanelContainer.new()
	panel.custom_minimum_size.x = WIDTH
	centre.add_child(panel)
	column = Kit.frame(panel, title)
	if not message.is_empty():
		column.add_child(Kit.note(message))
	_body.add_theme_constant_override(&"separation", UiTheme.GAP)
	column.add_child(_body)
	buttons.alignment = BoxContainer.ALIGNMENT_END
	buttons.add_theme_constant_override(&"separation", UiTheme.GAP)
	column.add_child(buttons)

## Something between the message and the buttons.
func add(control: Control) -> void:
	_body.add_child(control)

## A button that closes this and then does `then`, if there is one.
func button(text: String, then := Callable()) -> Button:
	var made := Kit.chip(text, func() -> void:
		close()
		if then.is_valid():
			then.call())
	buttons.add_child(made)
	return made

func close() -> void:
	if not _closed:
		_closed = true
		queue_free()

func _enter_tree() -> void:
	open_count += 1

func _exit_tree() -> void:
	open_count -= 1

func _input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key != null and key.pressed and key.keycode == KEY_ESCAPE:
		get_viewport().set_input_as_handled()
		if not must_answer:
			close()

## Keys no field took do not reach the editor behind.
func _unhandled_key_input(_event: InputEvent) -> void:
	get_viewport().set_input_as_handled()
