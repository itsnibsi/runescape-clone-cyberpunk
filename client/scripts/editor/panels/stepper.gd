extends HBoxContainer
## One number of the inspector: a name, a value to type, and a button either side to step it. An unset value is blank.

signal changed(value: Variant)

const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const NAME_WIDTH := 64

var edit := LineEdit.new()
var value: Variant = 0
var step := 1
var low := -1000000
var high := 1000000
## Whether clearing the field is a value (`null`).
var optional := false

## `enabled` false greys the whole row, for what this entry may not do.
static func make(label: String, start: Variant, on_change: Callable, by := 1, least := -1000000, most := 1000000,
		enabled := true, may_clear := false) -> HBoxContainer:
	var row = (load("res://scripts/editor/panels/stepper.gd") as GDScript).new()
	row.value = start
	row.step = by
	row.low = least
	row.high = most
	row.optional = may_clear
	row._build(label, enabled)
	row.changed.connect(on_change)
	return row

func _build(label: String, enabled: bool) -> void:
	var name_label := Label.new()
	name_label.text = label
	name_label.theme_type_variation = &"Note"
	name_label.custom_minimum_size.x = NAME_WIDTH
	add_child(name_label)
	var down := Kit.chip("-", func() -> void: nudge(-1))
	down.custom_minimum_size.x = 26
	add_child(down)
	edit.text = _text()
	edit.alignment = HORIZONTAL_ALIGNMENT_CENTER
	edit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	edit.add_theme_constant_override(&"minimum_character_width", 3)
	edit.editable = enabled
	edit.text_submitted.connect(func(_text: String) -> void:
		commit()
		edit.release_focus())
	edit.focus_exited.connect(commit)
	add_child(edit)
	var up := Kit.chip("+", func() -> void: nudge(1))
	up.custom_minimum_size.x = 26
	add_child(up)
	down.disabled = not enabled
	up.disabled = not enabled

func nudge(steps: int) -> void:
	_set_to(clampi((0 if value == null else int(value)) + steps * step, low, high))

## Take what is typed; anything that is not a number is put back.
func commit() -> void:
	if not is_inside_tree():
		return
	var typed := edit.text.strip_edges()
	if typed.is_empty() and optional:
		_set_to(null)
	elif typed.is_valid_int():
		_set_to(clampi(typed.to_int(), low, high))
	else:
		edit.text = _text()

func _set_to(to: Variant) -> void:
	var same: bool = (to == null) == (value == null) and (to == null or int(to) == int(value))
	value = to
	edit.text = _text()
	if not same:
		changed.emit(to)

func _text() -> String:
	return "" if value == null else str(value)
