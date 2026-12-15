extends VBoxContainer
## The Abilities window: one scrolling list with a sub-heading for each style, a grid of ability icons under it (dimmed while
## locked, with the level that opens each) and a strip below with the detail of the one under the pointer: cost, cooldown, effect. A cell drags onto the ability bar.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const AbilityIcon := preload("res://scripts/ui/ability_icon.gd")
const AbilityBar := preload("res://scripts/ui/ability_bar.gd")
const AbilityState := preload("res://scripts/ui/ability_state.gd")

const CELL := 44.0
const ICON := 28.0
const COLUMNS := 4
const IMPLANTS := "Implants"

## A right click on an ability.
signal menu_requested(key: String, at: Vector2)
## A left click on an ability.
signal clicked(key: String)

var state: AbilityState

var _scroll := ScrollContainer.new()
var _stack := Control.new()  # the list, with the detail laid over it while an ability is pointed at
var _strip := PanelContainer.new()
var _sections := VBoxContainer.new()
var _name := Label.new()
var _detail := Label.new()
var _headings := {}  # category -> Label
var _grids := {}  # category -> GridContainer
var _tab := ""
var _cells := {}  # key -> Control
var _built: Array = []
var _hover := ""

func _init(shared: AbilityState) -> void:
	state = shared
	theme = UiTheme.theme()
	mouse_filter = Control.MOUSE_FILTER_PASS
	add_theme_constant_override("separation", UiTheme.GAP)
	var scroll := _scroll
	_stack.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_stack.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_stack.mouse_filter = Control.MOUSE_FILTER_PASS
	add_child(_stack)
	scroll.set_anchors_preset(Control.PRESET_FULL_RECT)
	scroll.theme_type_variation = &"Padded"
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.mouse_filter = Control.MOUSE_FILTER_PASS
	_sections.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_sections.add_theme_constant_override("separation", UiTheme.GAP)
	scroll.add_child(_sections)
	_stack.add_child(scroll)
	var strip := _strip
	strip.theme_type_variation = &"Card"
	strip.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var text := VBoxContainer.new()
	text.mouse_filter = Control.MOUSE_FILTER_IGNORE
	text.add_theme_constant_override("separation", UiTheme.TIGHT)
	_name.add_theme_color_override("font_color", UiTheme.AMBER)
	_name.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_detail.theme_type_variation = &"Note"
	_detail.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_detail.custom_minimum_size = Vector2(0.0, 48.0)
	_detail.mouse_filter = Control.MOUSE_FILTER_IGNORE
	text.add_child(_name)
	text.add_child(_detail)
	strip.add_child(text)
	strip.visible = false
	_stack.add_child(strip)
	_show_detail("")
	state.changed.connect(refresh)

func refresh() -> void:
	if _built != state.list:
		_build()
	for cell: Control in _cells.values():
		cell.queue_redraw()
	_show_detail(_hover)

## The categories, in order: one for each skill the abilities train, then the implants.
func tabs() -> Array:
	return _headings.keys()

## The category the last `show_ability` scrolled to (the first one until then).
func current_tab() -> String:
	return _tab

## Scroll a category's heading into view.
func select_tab(tab: String) -> void:
	if not _headings.has(tab):
		return
	_tab = tab
	_scroll.ensure_control_visible(_headings[tab])

## Scroll to an ability (so its cell can be pointed at).
func show_ability(key: String) -> void:
	_tab = _tab_of(state.by_key(key))
	if _cells.has(key):
		_scroll.ensure_control_visible(_cells[key])

## The keys listed, in order.
func keys_shown() -> Array:
	return _cells.keys()

func cell_rect(key: String) -> Rect2:
	return _cells[key].get_global_rect()

## The detail strip's two parts, for tests.
func detail() -> PackedStringArray:
	return PackedStringArray([_name.text, _detail.text])

func _tab_of(def: Dictionary) -> String:
	return IMPLANTS if AbilityState.of_implant(def) else String(def.skill)

func _build() -> void:
	_built = state.list
	for child: Node in _sections.get_children():
		_sections.remove_child(child)
		child.queue_free()
	_headings.clear()
	_grids.clear()
	_cells.clear()
	var order: Array = []
	for def: Dictionary in state.list:
		var tab := _tab_of(def)
		if tab != IMPLANTS and not order.has(tab):
			order.append(tab)
	if state.list.any(func(d: Dictionary) -> bool: return AbilityState.of_implant(d)):
		order.append(IMPLANTS)
	for tab: String in order:
		var heading := Label.new()
		heading.text = tab.to_upper()
		heading.theme_type_variation = &"Title"
		heading.add_theme_font_size_override("font_size", UiTheme.FONT_TITLE)
		heading.add_theme_color_override("font_color", UiTheme.AMBER)
		heading.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_sections.add_child(heading)
		_sections.add_child(HSeparator.new())
		var grid := GridContainer.new()
		grid.columns = COLUMNS
		grid.add_theme_constant_override("h_separation", UiTheme.TIGHT)
		grid.add_theme_constant_override("v_separation", UiTheme.TIGHT)
		_sections.add_child(grid)
		_headings[tab] = heading
		_grids[tab] = grid
	for def: Dictionary in state.list:
		_add_cell(def)
	_tab = _tab if _headings.has(_tab) else ("" if order.is_empty() else order[0])

func _add_cell(def: Dictionary) -> void:
	var key: String = def.key
	var cell := Control.new()
	cell.custom_minimum_size = Vector2(CELL, CELL)
	cell.mouse_filter = Control.MOUSE_FILTER_PASS
	cell.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	cell.draw.connect(_draw_cell.bind(key, cell))
	cell.gui_input.connect(_on_input.bind(key, cell))
	cell.mouse_entered.connect(func() -> void:
		_hover = key
		cell.queue_redraw()
		_show_detail(key))
	cell.mouse_exited.connect(func() -> void:
		if _hover == key:
			_hover = ""
		cell.queue_redraw()
		_show_detail(_hover))
	cell.set_drag_forwarding(_drag_from.bind(key, cell), Callable(), Callable())
	_grids[_tab_of(def)].add_child(cell)
	_cells[key] = cell

func _show_detail(key: String) -> void:
	var def := state.by_key(key)
	_strip.visible = not def.is_empty()
	if def.is_empty():
		_name.text = ""
		_detail.text = ""
		return
	# Over the foot of the list, or its head when the ability pointed at is in the lower half, so it never covers it.
	var low: bool = _cells.has(key) and _cells[key].get_global_rect().get_center().y > _stack.get_global_rect().get_center().y
	_strip.set_anchors_preset(Control.PRESET_TOP_WIDE if low else Control.PRESET_BOTTOM_WIDE)
	_strip.grow_vertical = Control.GROW_DIRECTION_END if low else Control.GROW_DIRECTION_BEGIN
	var lines := AbilityBar.tooltip_of(state, def).split("\n")
	_name.text = lines[0]
	_detail.text = "\n".join(lines.slice(1))

func _is_open(def: Dictionary) -> bool:
	return not state.locked(def) and (not AbilityState.of_implant(def) or def.id in state.given)

func _draw_cell(key: String, cell: Control) -> void:
	var def := state.by_key(key)
	if def.is_empty():
		return
	var open := _is_open(def)
	cell.draw_rect(Rect2(Vector2.ZERO, cell.size), Color(0.0, 0.0, 0.0, 0.35))
	if _hover == key:
		cell.draw_rect(Rect2(Vector2.ZERO, cell.size), Color(UiTheme.STEEL, 0.45))
		cell.draw_rect(Rect2(Vector2.ONE, cell.size - Vector2.ONE * 2.0), UiTheme.AMBER, false, 1.0)
	AbilityIcon.draw(cell, key, (cell.size - Vector2.ONE * ICON) / 2.0, ICON,
		UiTheme.TEXT if open else Color(UiTheme.DIM, 0.4))
	if not open:
		# What opens it, in the corner: the level, or a mark for an implant not fitted.
		var note := "-" if AbilityState.of_implant(def) else str(def.level)
		var font := get_theme_default_font()
		var at := Vector2(cell.size.x - font.get_string_size(note, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL).x - 3.0,
			cell.size.y - 3.0)
		cell.draw_string_outline(font, at, note, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL, 4, Color.BLACK)
		cell.draw_string(font, at, note, HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL, UiTheme.AMBER)

func _on_input(event: InputEvent, key: String, cell: Control) -> void:
	if not event is InputEventMouseButton:
		return
	if event.button_index == MOUSE_BUTTON_LEFT:
		cell.accept_event()
		if not event.pressed and Rect2(Vector2.ZERO, cell.size).has_point(event.position) \
				and not get_viewport().gui_is_dragging():
			clicked.emit(key)
	elif event.button_index == MOUSE_BUTTON_RIGHT and event.pressed:
		cell.accept_event()
		menu_requested.emit(key, event.global_position)

func _drag_from(_at: Vector2, key: String, cell: Control) -> Variant:
	cell.set_drag_preview(AbilityBar.preview_of(key))
	return {"ability": key}
