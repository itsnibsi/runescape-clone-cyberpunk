extends HBoxContainer
## The toolbar's Stage list: see the world at one value of a var, and give what is placed from then on its `from`.
## `setup(state)`; the shell ghosts what `shows()` says is not there, after `stage_changed`.

## `var_name` "" or `value` null means All.
signal stage_changed(var_name: String, value: Variant)

const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const Stepper := preload("res://scripts/editor/panels/stepper.gd")

var state: Object
var var_name := ""
var value: Variant = null
## Whether new entries get `var` and `from`.
var give := true

var vars := OptionButton.new()
var _value_box := HBoxContainer.new()
var _give := CheckBox.new()

func setup(editor_state: Object) -> void:
	state = editor_state
	vars.clear()
	vars.add_item("All")
	for name: String in state.doc.vars():
		vars.add_item(name)
	state.brush_changed.connect(func(_brush: Dictionary) -> void: _stamp_brush())
	_fill_value()

func _init() -> void:
	theme = Kit.theme()
	var label := Label.new()
	label.text = "Stage:"
	add_child(label)
	vars.theme_type_variation = &"Chip"
	vars.focus_mode = Control.FOCUS_NONE
	vars.fit_to_longest_item = false
	vars.custom_minimum_size.x = 70
	vars.item_selected.connect(func(i: int) -> void:
		choose("" if i == 0 else vars.get_item_text(i), null if i == 0 else 0))
	add_child(vars)
	add_child(_value_box)
	_give.text = "new from here"
	_give.tooltip_text = "Give what you place this var and value as its From"
	_give.button_pressed = give
	_give.focus_mode = Control.FOCUS_NONE
	_give.toggled.connect(func(on: bool) -> void:
		give = on
		_stamp_brush())
	add_child(_give)

func choose(name: String, at: Variant) -> void:
	var_name = name
	value = at if not name.is_empty() else null
	for i in vars.item_count:
		if vars.get_item_text(i) == (name if not name.is_empty() else "All"):
			vars.select(i)
	_fill_value()
	_stamp_brush()
	stage_changed.emit(var_name, value)

## Whether `entry` is there at this stage.
static func shows(entry: Dictionary, name: String, at: Variant) -> bool:
	if name.is_empty() or at == null or entry.get("var", "") != name:
		return true
	return (not entry.has("from") or int(at) >= int(entry.from)) and (not entry.has("until") or int(at) < int(entry.until))

## `entry` with the stage's condition, if it is to get one and has none of its own.
func conditioned(entry: Dictionary) -> Dictionary:
	if not give or var_name.is_empty() or value == null or int(value) <= 0 or entry.has("var") or entry.get("kind") == "item":
		return entry
	var out := entry.duplicate(true)
	out["var"] = var_name
	out.from = int(value)
	return out

func _fill_value() -> void:
	Kit.clear(_value_box)
	_give.visible = not var_name.is_empty()
	if var_name.is_empty():
		return
	var row := Stepper.make("at", value, func(to: Variant) -> void: choose(var_name, to), 1, 0, 1000000, true, true)
	row.custom_minimum_size.x = 140
	(row.get_child(0) as Label).custom_minimum_size.x = 0
	row.tooltip_text = "Blank shows every stage"
	_value_box.add_child(row)

## Put the condition on what is in hand. What this list put there is marked, so it can be taken off again.
func _stamp_brush() -> void:
	var brush: Dictionary = state.brush
	if brush.is_empty():
		return
	var next := brush.duplicate(true)
	if next.type == "entry":
		next = _restamp(next, next.kind)
	elif next.type == "clip":
		for part: String in ["objects", "npcs"]:
			next.clip[part] = next.clip.get(part, []).map(func(e: Dictionary) -> Dictionary:
				return _restamp(e, "npc" if part == "npcs" else "object"))
	if next != brush:
		state.set_brush(next)

func _restamp(entry: Dictionary, kind: String) -> Dictionary:
	var out := entry.duplicate(true)
	if out.get("staged", false):
		for field: String in ["var", "from", "staged"]:
			out.erase(field)
	if kind == "item":
		return out
	var made := conditioned(out)
	if made.has("var") and not out.has("var"):
		made.staged = true
	return made
