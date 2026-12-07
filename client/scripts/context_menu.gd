extends PanelContainer
## The right-click menu. It closes when something is chosen, on Escape, or when the pointer wanders off it.

const Interaction := preload("res://scripts/interaction.gd")
const NPC_NAME := Color(1.0, 0.78, 0.30)
const OBJECT_NAME := Color(0.55, 0.87, 0.84)
const LEAVE_MARGIN := 40.0

signal chosen(entry: Dictionary)

var _entries: Array = []
var _rows := VBoxContainer.new()

func _init() -> void:
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0.12, 0.10, 0.09, 0.96)
	style.border_color = Color(0.45, 0.30, 0.18)
	style.set_border_width_all(2)
	style.set_content_margin_all(4.0)
	add_theme_stylebox_override(&"panel", style)
	_rows.add_theme_constant_override(&"separation", 0)
	add_child(_rows)
	visible = false

func open(at: Vector2, entries: Array) -> void:
	_entries = entries
	for row in _rows.get_children():
		_rows.remove_child(row)
		row.queue_free()
	for i in entries.size():
		_rows.add_child(_row(i, entries[i]))
	visible = true
	size = get_combined_minimum_size()
	var screen := get_viewport_rect().size
	position = (at - Vector2(size.x / 2.0, 8.0)).clamp(Vector2.ZERO, (screen - size).max(Vector2.ZERO))

func close() -> void:
	visible = false

func entry_texts() -> Array:
	return _entries.map(func(e: Dictionary) -> String: return Interaction.text(e))

func row(index: int) -> Control:
	return _rows.get_child(index)

func choose(index: int) -> void:
	if not visible or index < 0 or index >= _entries.size():
		return
	close()
	chosen.emit(_entries[index])

func _input(event: InputEvent) -> void:
	if not visible:
		return
	if event is InputEventKey and event.pressed and event.keycode == KEY_ESCAPE:
		close()
		get_viewport().set_input_as_handled()  # this Esc was for the menu
	elif event is InputEventMouseMotion and not get_global_rect().grow(LEAVE_MARGIN).has_point(event.position):
		close()

func _row(index: int, entry: Dictionary) -> Control:
	var row := PanelContainer.new()
	var plain := StyleBoxEmpty.new()
	plain.set_content_margin_all(3.0)
	var lit := StyleBoxFlat.new()
	lit.bg_color = Color(0.45, 0.30, 0.18, 0.55)
	lit.set_content_margin_all(3.0)
	row.add_theme_stylebox_override(&"panel", plain)
	row.mouse_entered.connect(func() -> void: row.add_theme_stylebox_override(&"panel", lit))
	row.mouse_exited.connect(func() -> void: row.add_theme_stylebox_override(&"panel", plain))
	row.gui_input.connect(func(event: InputEvent) -> void:
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
			row.accept_event()
			choose(index))
	var words := HBoxContainer.new()
	words.mouse_filter = Control.MOUSE_FILTER_IGNORE
	words.add_child(_word(Interaction.verb(entry), Color(0.92, 0.89, 0.82)))
	if entry.has("target"):
		var target: Dictionary = entry.target
		words.add_child(_word(target.name, NPC_NAME if target.kind == "npc" else OBJECT_NAME))
		if target.level > 0:
			words.add_child(_word("(level-%d)" % target.level, Color(0.8, 0.8, 0.8)))
	row.add_child(words)
	return row

func _word(text: String, color: Color) -> Label:
	var label := Label.new()
	label.text = text
	label.add_theme_color_override(&"font_color", color)
	return label
