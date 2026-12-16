extends Control
## A window in the middle of the screen: a framed board with a title and a close button. What goes on it is added to
## `body`. The world stays visible and usable round it.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const CloseButton := preload("res://scripts/ui/close_button.gd")

var body := VBoxContainer.new()
var _panel := PanelContainer.new()

func _init(heading: String, board_size: Vector2) -> void:
	theme = UiTheme.theme()
	visible = false
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_anchors_preset(Control.PRESET_FULL_RECT)
	var middle := CenterContainer.new()
	middle.mouse_filter = Control.MOUSE_FILTER_IGNORE
	middle.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(middle)
	_panel.theme_type_variation = &"BoardPanel"
	_panel.custom_minimum_size = board_size
	_panel.gui_input.connect(_on_panel_input)
	middle.add_child(_panel)
	var rows := VBoxContainer.new()
	rows.add_theme_constant_override(&"separation", UiTheme.GAP)
	_panel.add_child(rows)

	var top := HBoxContainer.new()
	var title := Label.new()
	title.text = heading
	title.theme_type_variation = &"Title"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(title)
	var shut := CloseButton.new()
	shut.pressed.connect(close)
	top.add_child(shut)
	rows.add_child(top)

	body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	rows.add_child(body)

## Stand the board against the left edge, the full height of the screen and `width` wide, instead of in the middle.
func dock_left(width: float) -> void:
	var middle := _panel.get_parent()
	middle.remove_child(_panel)
	middle.queue_free()
	add_child(_panel)
	_panel.custom_minimum_size = Vector2(width, 0.0)
	_panel.set_anchors_and_offsets_preset(Control.PRESET_LEFT_WIDE)
	_panel.offset_left = UiTheme.GAP
	_panel.offset_right = UiTheme.GAP + width
	_panel.offset_top = UiTheme.GAP
	_panel.offset_bottom = -UiTheme.GAP

func open() -> void:
	visible = true

func close() -> void:
	visible = false

func toggle() -> void:
	visible = not visible

func covers(point: Vector2) -> bool:
	return visible and _panel.get_global_rect().has_point(point)

## The wheel is passed up by default even from a control that stops the mouse; it ends here.
func _on_panel_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		_panel.accept_event()
