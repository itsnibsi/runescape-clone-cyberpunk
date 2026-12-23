extends "res://scripts/ui/built_window.gd"
## The Abilities window (`content/ui/abilities.toml`): one scrolling list with a sub-heading for each style, a grid of ability icons under it (dimmed while
## locked, with the level that opens each). Pointing at one gives its detail as a tooltip: cost, cooldown, effect. A cell drags
## onto the ability bar.

const AbilityIcon := preload("res://scripts/ui/ability_icon.gd")
const AbilityBar := preload("res://scripts/ui/ability_bar.gd")
const AbilityState := preload("res://scripts/ui/ability_state.gd")

const CELL := 44.0
const ICON := 28.0
const COLUMNS := 4
const IMPLANTS := "Implants"

## A right click on an ability.
signal menu_wanted(key: String, at: Vector2)
## A left click on an ability.
signal clicked(key: String)

var state: AbilityState

var _headings := {}  # category -> Label
var _grids := {}  # category -> GridContainer
var _tab := ""
var _cells := {}  # key -> Control
var _built: Array = []
var _hover := ""

func _init(shared: AbilityState) -> void:
	super("abilities", null)
	needs = {"all": "scroll", "book": "list"}
	state = shared
	state.changed.connect(refresh)
	rebuilt.connect(_make_rows)

func refresh() -> void:
	if _built != state.list:
		_make_rows()
	for cell: Control in _cells.values():
		cell.queue_redraw()
	_set_tooltips()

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
	parts.all.ensure_control_visible(_headings[tab])

## Scroll to an ability (so its cell can be pointed at).
func show_ability(key: String) -> void:
	_tab = _tab_of(state.by_key(key))
	if _cells.has(key):
		parts.all.ensure_control_visible(_cells[key])

## The keys listed, in order.
func keys_shown() -> Array:
	return _cells.keys()

func cell_rect(key: String) -> Rect2:
	return _cells[key].get_global_rect()

## What pointing at an ability says, for tests.
func tooltip(key: String) -> String:
	return _cells[key].tooltip_text

func _tab_of(def: Dictionary) -> String:
	return IMPLANTS if AbilityState.of_implant(def) else String(def.skill)

func _make_rows() -> void:
	_built = state.list
	var rows := []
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
		UiTheme.dress(heading, "heading")
		heading.mouse_filter = Control.MOUSE_FILTER_IGNORE
		rows.append_array([heading, HSeparator.new()])
		var grid := GridContainer.new()
		grid.columns = COLUMNS
		grid.add_theme_constant_override("h_separation", UiTheme.TIGHT)
		grid.add_theme_constant_override("v_separation", UiTheme.TIGHT)
		rows.append(grid)
		_headings[tab] = heading
		_grids[tab] = grid
	fill_list("abilities.book", rows)
	for def: Dictionary in state.list:
		_add_cell(def)
	_set_tooltips()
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
		cell.queue_redraw())
	cell.mouse_exited.connect(func() -> void:
		if _hover == key:
			_hover = ""
		cell.queue_redraw())
	cell.set_drag_forwarding(_drag_from.bind(key, cell), Callable(), Callable())
	_grids[_tab_of(def)].add_child(cell)
	_cells[key] = cell

func _set_tooltips() -> void:
	for key: String in _cells:
		var def := state.by_key(key)
		_cells[key].tooltip_text = "" if def.is_empty() else AbilityBar.tooltip_of(state, def)

func _is_open(def: Dictionary) -> bool:
	return not state.locked(def) and (not AbilityState.of_implant(def) or def.id in state.given)

func _draw_cell(key: String, cell: Control) -> void:
	var def := state.by_key(key)
	if def.is_empty():
		return
	var open := _is_open(def)
	cell.draw_rect(Rect2(Vector2.ZERO, cell.size), UiTheme.ink("ability_cell"))
	AbilityIcon.plate(cell, def, Rect2(Vector2.ZERO, cell.size), 1.0 if open else 0.4)
	if _hover == key:
		cell.draw_rect(Rect2(Vector2.ZERO, cell.size), UiTheme.ink("ability_cell", "hover"))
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
		menu_wanted.emit(key, event.global_position)

func _drag_from(_at: Vector2, key: String, cell: Control) -> Variant:
	cell.set_drag_preview(AbilityBar.preview_of(key))
	return {"ability": key}
