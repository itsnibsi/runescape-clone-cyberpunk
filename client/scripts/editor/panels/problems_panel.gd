extends PanelContainer
## What the maps would be refused or warned for. A click flies there and selects it. `setup(state)`.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
## The spec's wait after the last edit before checking again.
const WAIT := 0.25

var state: Object
## What the list shows, errors first.
var shown: Array = []
var errors := 0
var warnings := 0
var _all: Array = []

var list := ItemList.new()
var _title: Label
var _errors: Button
var _warnings: Button
var _timer := Timer.new()

func setup(editor_state: Object) -> void:
	state = editor_state
	state.document_changed.connect(func(_delta: Dictionary) -> void: _timer.start(WAIT))
	refresh()

func _init() -> void:
	var column := Kit.frame(self, "Problems")
	_title = column.get_child(0)
	var row := HBoxContainer.new()
	_errors = Kit.toggle("Errors")
	_warnings = Kit.toggle("Warnings")
	for button: Button in [_errors, _warnings]:
		button.button_pressed = true
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		button.toggled.connect(func(_on: bool) -> void: _fill())
		row.add_child(button)
	column.add_child(row)
	list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	list.custom_minimum_size.y = 80
	list.focus_mode = Control.FOCUS_NONE
	# One column as wide as the list, so that a long message wraps.
	list.max_columns = 1
	list.max_text_lines = 4
	list.icon_mode = ItemList.ICON_MODE_TOP
	list.resized.connect(func() -> void:
		list.fixed_column_width = maxi(int(list.size.x) - 20, 60)
		_fill.call_deferred())
	list.item_clicked.connect(func(i: int, _at: Vector2, button: int) -> void:
		if button == MOUSE_BUTTON_LEFT:
			jump(shown[i]))
	column.add_child(list)
	_timer.one_shot = true
	_timer.timeout.connect(refresh)
	add_child(_timer)

func refresh() -> void:
	_all = state.doc.problems()
	errors = _all.filter(func(p: Dictionary) -> bool: return p.severity == "error").size()
	warnings = _all.size() - errors
	_title.text = "Problems (%d)" % _all.size()
	_errors.text = "Errors %d" % errors
	_warnings.text = "Warnings %d" % warnings
	_fill()

## The first error, or empty: where `F5` sends the author.
func first_error() -> Dictionary:
	for problem: Dictionary in _all:
		if problem.severity == "error":
			return problem
	return {}

func jump(problem: Dictionary) -> void:
	state.fly_to(problem.tile, problem.square.z)
	var uid: int = problem.get("uid", 0)
	state.set_selection(PackedInt64Array([uid]) if uid != 0 else PackedInt64Array())

## Break between words to the column's width: the list itself breaks anywhere.
func _wrapped(text: String) -> String:
	var font := list.get_theme_font(&"font")
	var size := list.get_theme_font_size(&"font_size")
	var width := maxf(list.fixed_column_width - 8, 60)
	var lines: Array[String] = [""]
	for word in text.split(" "):
		var longer := word if lines[-1].is_empty() else lines[-1] + " " + word
		if lines[-1].is_empty() or font.get_string_size(longer, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x <= width:
			lines[-1] = longer
		else:
			lines.append(word)
	return "\n".join(lines)

func _fill() -> void:
	shown = []
	for severity: String in ["error", "warning"]:
		if (_errors if severity == "error" else _warnings).button_pressed:
			shown.append_array(_all.filter(func(p: Dictionary) -> bool: return p.severity == severity))
	list.clear()
	for problem: Dictionary in shown:
		var row := list.add_item(_wrapped("%s %s" % ["!" if problem.severity == "error" else "?", problem.message]))
		list.set_item_custom_fg_color(row, UiTheme.WORSE if problem.severity == "error" else UiTheme.AMBER)
		list.set_item_tooltip(row, "%s\ntile %d, %d  level %d" % [problem.message, problem.tile.x, problem.tile.y, problem.square.z])
	if shown.is_empty():
		var row := list.add_item("Nothing to fix." if _all.is_empty() else "All hidden.")
		list.set_item_selectable(row, false)
		list.set_item_disabled(row, true)
