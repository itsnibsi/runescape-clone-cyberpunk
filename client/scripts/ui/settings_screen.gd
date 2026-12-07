extends Control
## The `Esc` screen. The game carries on behind it, but nothing there can be clicked or scrolled.

signal edit_requested
signal quit_requested

var _buttons := {}  # label -> Button

func _init() -> void:
	visible = false
	mouse_filter = Control.MOUSE_FILTER_STOP
	set_anchors_preset(Control.PRESET_FULL_RECT)
	var shade := ColorRect.new()
	shade.color = Color(0.0, 0.0, 0.0, 0.45)
	shade.mouse_filter = Control.MOUSE_FILTER_IGNORE
	shade.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(shade)
	var middle := CenterContainer.new()
	middle.mouse_filter = Control.MOUSE_FILTER_IGNORE
	middle.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(middle)
	var panel := PanelContainer.new()
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0.12, 0.10, 0.09, 0.97)
	style.border_color = Color(0.46, 0.38, 0.28)
	style.set_border_width_all(2)
	style.set_content_margin_all(16.0)
	panel.add_theme_stylebox_override(&"panel", style)
	middle.add_child(panel)
	var rows := VBoxContainer.new()
	rows.add_theme_constant_override(&"separation", 8)
	panel.add_child(rows)
	for entry: Array in [
		["Resume", close],
		["Edit interface", func() -> void: edit_requested.emit()],
		["Quit game", func() -> void: quit_requested.emit()],
	]:
		var button := Button.new()
		button.text = entry[0]
		button.custom_minimum_size = Vector2(220.0, 36.0)
		button.focus_mode = Control.FOCUS_NONE
		button.pressed.connect(entry[1])
		rows.add_child(button)
		_buttons[entry[0]] = button

func open() -> void:
	visible = true

func close() -> void:
	visible = false

func button_rect(label: String) -> Rect2:
	return _buttons[label].get_global_rect()

## The wheel is passed up by default even from a control that stops the mouse; it ends here.
func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		accept_event()
