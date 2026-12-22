extends PanelContainer
## Levels and map squares: go to one, create one here or a level up or down, drag out a region. `setup(state)`.

const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const Overview := preload("res://scripts/editor/panels/map_overview.gd")
const Dialogs := preload("res://scripts/editor/panels/dialogs.gd")

var state: Object
var overview := Overview.new()
var _levels := HFlowContainer.new()
var _status: Label
var _new_level: Button
var _changed: Array = []  # squares whose files moved on under us, as last looked
var _later := false

func setup(editor_state: Object) -> void:
	state = editor_state
	var dialogs := Dialogs.for_state(state, self)
	dialogs.saved.connect(func(_written: PackedStringArray) -> void: look_at_disk())
	# Once a frame at the most: a brush stroke changes the document many times in one.
	state.document_changed.connect(func(_delta: Dictionary) -> void: refresh_soon())
	state.level_changed.connect(func(_level: int) -> void: look_at_disk())
	look_at_disk()

func _init() -> void:
	var column := Kit.frame(self, "Map")
	_levels.add_theme_constant_override(&"h_separation", 4)
	column.add_child(_levels)
	overview.custom_minimum_size.y = 120
	overview.square_clicked.connect(func(square: Vector2i) -> void:
		state.fly_to(square * 64 + Vector2i(32, 32), state.level)
		refresh())
	overview.region_dragged.connect(func(squares: Rect2i) -> void:
		Dialogs.for_state(state, self).new_region(squares, state.level))
	column.add_child(overview)
	_status = Kit.note("")
	column.add_child(_status)
	var row := HBoxContainer.new()
	var region := Kit.chip("New region...", func() -> void:
		var at: Vector2i = overview.current if overview.current != Vector2i.MAX else Vector2i.ZERO
		Dialogs.for_state(state, self).new_region(Rect2i(at, Vector2i.ONE), state.level))
	region.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(region)
	_new_level = Kit.chip("This square here", create_here, "Create the chosen square on this level (Ctrl+N)")
	_new_level.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(_new_level)
	column.add_child(row)

## Create the chosen square on the level being edited.
func create_here() -> void:
	var square: Vector2i = overview.current
	if square != Vector2i.MAX:
		state.edit("New square", func() -> Dictionary: return state.doc.create_square(square, state.level))

## Go to another level, keeping the chosen square.
func go_level(level: int) -> void:
	var square: Vector2i = overview.current if overview.current != Vector2i.MAX else Vector2i.ZERO
	state.fly_to(square * 64 + Vector2i(32, 32), level)
	refresh()

func levels() -> Array:
	var out: Array = [state.level]
	for square: Vector3i in state.doc.squares():
		if not out.has(square.z):
			out.append(square.z)
	out.sort()
	return out

## `changed_on_disk` reads every map file (100 ms and more), so it is asked only when the answer may have changed:
## on opening, saving, changing level, and coming back to the window from another program.
func look_at_disk() -> void:
	_changed = state.doc.changed_on_disk()
	refresh()

func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_IN and state != null and is_visible_in_tree():
		look_at_disk()

func refresh_soon() -> void:
	if not _later:
		_later = true
		refresh.call_deferred()

func refresh() -> void:
	_later = false
	var all: Array = state.doc.squares()
	overview.dirty = state.doc.dirty()
	overview.changed = _changed
	overview.show_level(all, state.level)
	Kit.clear(_levels)
	var used := levels()
	_levels.add_child(Kit.chip("-", func() -> void: go_level(state.level - 1), "Level down (PageDown)"))
	for level: int in used:
		var button := Kit.toggle(str(level), "Level %d" % level)
		button.button_pressed = level == state.level
		button.pressed.connect(go_level.bind(level))
		_levels.add_child(button)
	_levels.add_child(Kit.chip("+", func() -> void: go_level(state.level + 1), "Level up (PageUp)"))
	var here: Vector2i = overview.current
	var exists := all.has(Vector3i(here.x, here.y, state.level))
	_new_level.disabled = here == Vector2i.MAX or exists
	var unsaved: int = overview.dirty.size()
	_status.text = "%d unsaved" % unsaved if unsaved > 0 else "All saved"
	if here != Vector2i.MAX:
		_status.text += "  ·  square %d, %d%s" % [here.x, here.y, "" if exists else " is empty here"]
