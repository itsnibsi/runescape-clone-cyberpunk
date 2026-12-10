extends ScrollContainer
## The Abilities window: every ability, a row each, with what opens it. A row drags onto the ability bar.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const AbilityIcon := preload("res://scripts/ui/ability_icon.gd")
const AbilityBar := preload("res://scripts/ui/ability_bar.gd")
const AbilityState := preload("res://scripts/ui/ability_state.gd")

const ROW := 34.0
const ICON := 24.0

## A right click on an ability.
signal menu_requested(key: String, at: Vector2)
## A left click on an ability.
signal clicked(key: String)

var state: AbilityState

var _list := VBoxContainer.new()
var _rows := {}  # key -> Control
var _hover := ""

func _init(shared: AbilityState) -> void:
	state = shared
	theme = UiTheme.theme()
	theme_type_variation = &"Padded"
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	mouse_filter = Control.MOUSE_FILTER_PASS
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", 0)
	add_child(_list)
	state.changed.connect(refresh)

func refresh() -> void:
	if _rows.size() != state.list.size():
		_build()
	for key: String in _rows:
		var row: Control = _rows[key]
		row.tooltip_text = AbilityBar.tooltip_of(state, state.by_key(key))
		row.queue_redraw()

func row_rect(key: String) -> Rect2:
	return _rows[key].get_global_rect()

func _build() -> void:
	for child: Node in _list.get_children():
		_list.remove_child(child)
		child.queue_free()
	_rows.clear()
	for def: Dictionary in state.list:
		var row := Control.new()
		var key: String = def.key
		row.custom_minimum_size = Vector2(0.0, ROW)
		row.mouse_filter = Control.MOUSE_FILTER_PASS
		row.clip_contents = true
		row.draw.connect(_draw_row.bind(key, row))
		row.gui_input.connect(_on_input.bind(key, row))
		row.mouse_entered.connect(func() -> void:
			_hover = key
			row.queue_redraw())
		row.mouse_exited.connect(func() -> void:
			_hover = ""
			row.queue_redraw())
		row.set_drag_forwarding(_drag_from.bind(key, row), Callable(), Callable())
		_list.add_child(row)
		_rows[key] = row

func _draw_row(key: String, row: Control) -> void:
	var def := state.by_key(key)
	if def.is_empty():
		return
	var implant := AbilityState.of_implant(def)
	var open: bool = not state.locked(def) and (not implant or def.id in state.given)
	if _hover == key:
		row.draw_rect(Rect2(Vector2.ZERO, row.size), Color(UiTheme.STEEL, 0.5))
	AbilityIcon.draw(row, key, Vector2(UiTheme.TIGHT, (ROW - ICON) / 2.0), ICON,
		UiTheme.TEXT if open else Color(UiTheme.DIM, 0.4))
	var font := get_theme_default_font()
	var left := ICON + UiTheme.TIGHT + UiTheme.GAP
	row.draw_string(font, Vector2(left, 15.0), def.name, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT,
		UiTheme.TEXT if open else UiTheme.DIM)
	var note := "%s · %s %d" % [def.kind, def.skill, def.level]
	if implant:
		note = "%s · %s" % [def.kind, "%d%% charge" % def.charge if open else "not fitted"]
	row.draw_string(font, Vector2(left, 29.0), note, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL, UiTheme.DIM)

func _on_input(event: InputEvent, key: String, row: Control) -> void:
	if not event is InputEventMouseButton:
		return
	if event.button_index == MOUSE_BUTTON_LEFT:
		row.accept_event()
		if not event.pressed and Rect2(Vector2.ZERO, row.size).has_point(event.position) \
				and not get_viewport().gui_is_dragging():
			clicked.emit(key)
	elif event.button_index == MOUSE_BUTTON_RIGHT and event.pressed:
		row.accept_event()
		menu_requested.emit(key, event.global_position)

func _drag_from(_at: Vector2, key: String, row: Control) -> Variant:
	row.set_drag_preview(AbilityBar.preview_of(key))
	return {"ability": key}
