extends PanelContainer
## The palette: every object, person and item with a picture, searched by name, narrowed by kind and category, with
## favourites and the recently used. A click makes it the brush; a right click keeps it as a favourite or replaces
## every one in the maps.
## Follows `../README.md`: `setup(state)`, `focus_search()`.

const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const Catalogue := preload("res://scripts/editor/panels/catalogue.gd")
const UserLists := preload("res://scripts/editor/panels/user_lists.gd")
const Thumbnails := preload("res://scripts/editor/panels/thumbnails.gd")
const Dialogs := preload("res://scripts/editor/panels/dialogs.gd")
const ItemIcons := preload("res://scripts/ui/item_icons.gd")

const ICON := 64
const COLUMN := 68
## Letters that fit on one line of a column.
const LINE := 10
const FAVOURITES := "Favourites"
const RECENT := "Recent"
const ALL := "All categories"
const KIND_TABS := [["All", ""], ["Objects", "object"], ["People", "npc"], ["Items", "item"]]

var state: Object
var catalogue := Catalogue.new()
var lists := UserLists.new()
var thumbs: Thumbnails
## "" for every kind.
var kind := "object"
## A category of `kind`, `FAVOURITES`, `RECENT`, or "" for all.
var category := ""
## What the grid shows, in order.
var shown: Array = []

var search := LineEdit.new()
var grid := ItemList.new()
var _categories := OptionButton.new()
var _tabs: Array[Button] = []
var _count: Label
var _menu := PopupMenu.new()
var _menu_key := ""
var _row_of_model := {}  # model -> Array[int], rows of `grid` that wait for its picture
var _wanted := false
var _stepped := false  # the arrows have chosen something in the search box
var _blanks := {}  # [width, length, wall] -> the drawn footprint
var _twice := {}  # names that more than one entry has

## `lists_path` is for tests, which must not touch the author's favourites.
func setup(editor_state: Object, lists_path := UserLists.PATH) -> void:
	state = editor_state
	lists.load_from(lists_path)
	var loaded := read_catalogue()
	if state.has_signal("brush_changed"):
		state.brush_changed.connect(_on_brush_changed)
	Dialogs.for_state(state, self)  # from the start, so unsaved work is offered and closing the window asks
	_fill_categories()
	refresh()
	if not loaded:
		_count.text = "No catalogue: " + catalogue.error

## The definitions as they are on disk now.
func read_catalogue() -> bool:
	var loaded := catalogue.load_content(state.get("content_dir") if state.get("content_dir") else Catalogue.content_dir())
	var seen := {}
	_twice.clear()
	for entry: Dictionary in catalogue.entries:
		if seen.has(entry.name):
			_twice[entry.name] = true
		seen[entry.name] = true
	return loaded

func focus_search() -> void:
	search.grab_focus()
	search.select_all()

func _init() -> void:
	var column := Kit.frame(self, "Palette")
	thumbs = Thumbnails.new()
	add_child(thumbs)
	thumbs.ready_for.connect(_on_thumb)

	search.placeholder_text = "/ search"
	search.clear_button_enabled = true
	search.text_changed.connect(func(_text: String) -> void:
		_stepped = false
		refresh())
	search.text_submitted.connect(func(_text: String) -> void: pick_first())
	search.gui_input.connect(_on_search_input)
	column.add_child(search)

	var tabs := HBoxContainer.new()
	tabs.add_theme_constant_override(&"separation", 2)
	for tab: Array in KIND_TABS:
		var button := Kit.toggle(tab[0])
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		button.button_pressed = tab[1] == kind
		button.pressed.connect(set_kind.bind(tab[1]))
		_tabs.append(button)
		tabs.add_child(button)
	column.add_child(tabs)

	_categories.focus_mode = Control.FOCUS_NONE
	_categories.theme_type_variation = &"Chip"
	_categories.fit_to_longest_item = false
	_categories.item_selected.connect(func(i: int) -> void: set_category(_categories.get_item_metadata(i)))
	column.add_child(_categories)

	grid.size_flags_vertical = Control.SIZE_EXPAND_FILL
	grid.custom_minimum_size.y = 120
	grid.max_columns = 0
	grid.icon_mode = ItemList.ICON_MODE_TOP
	grid.fixed_icon_size = Vector2i(ICON, ICON)
	grid.fixed_column_width = COLUMN
	grid.same_column_width = true
	grid.max_text_lines = 2
	grid.allow_rmb_select = true
	grid.focus_mode = Control.FOCUS_NONE
	grid.item_clicked.connect(_on_clicked)
	grid.resized.connect(_want)
	grid.get_v_scroll_bar().value_changed.connect(func(_v: float) -> void: _want())
	column.add_child(grid)

	_count = Kit.note("")
	column.add_child(_count)
	add_child(_menu)
	_menu.id_pressed.connect(_on_menu)

func set_kind(value: String) -> void:
	kind = value
	category = category if category in [FAVOURITES, RECENT] else ""
	for i in _tabs.size():
		_tabs[i].set_pressed_no_signal(KIND_TABS[i][1] == kind)
	_fill_categories()
	refresh()

func set_category(value: String) -> void:
	category = value
	for i in _categories.item_count:
		if _categories.get_item_metadata(i) == value:
			_categories.select(i)
	refresh()

## Make the first thing shown the brush, as `Enter` in the search box does.
func pick_first() -> void:
	var chosen := grid.get_selected_items()
	if not shown.is_empty():
		pick(shown[chosen[0] if _stepped and not chosen.is_empty() else 0])
	search.release_focus()

func pick(entry: Dictionary) -> void:
	lists.used(entry.key)
	state.set_brush({"type": "entry", "kind": entry.kind, "key": entry.key, "rot": 0})

func toggle_favourite(key: String) -> void:
	lists.toggle_favourite(key)
	refresh(true)

## Fill the grid again. `keep_scroll` for a change that moves little.
func refresh(keep_scroll := false) -> void:
	var at := grid.get_v_scroll_bar().value
	var query := search.text.strip_edges()
	if category == RECENT:
		var found := catalogue.search(query, kind)
		shown = []
		for key: String in lists.recent:
			var entry := catalogue.find(key)
			if not entry.is_empty() and found.has(entry):
				shown.append(entry)
	elif category == FAVOURITES:
		shown = catalogue.search(query, kind).filter(func(e: Dictionary) -> bool: return lists.is_favourite(e.key))
	else:
		shown = catalogue.search(query, kind, category)
	grid.clear()
	_row_of_model.clear()
	for entry: Dictionary in shown:
		var row := grid.add_item(_in_two_lines(label_of(entry)), _placeholder(entry))
		grid.set_item_tooltip(row, _tip(entry))
		var picture := _icon_of(entry)
		if picture != null:
			grid.set_item_icon(row, picture)
		elif not entry.model.is_empty():
			if not _row_of_model.has(entry.model):
				_row_of_model[entry.model] = []
			_row_of_model[entry.model].append(row)
	_count.text = "%d of %d  ·  right click: more" % [shown.size(), catalogue.entries.size()]
	grid.get_v_scroll_bar().value = at if keep_scroll else 0.0
	_select(state.brush if state != null and state.get("brush") != null else {})
	_want()

## The name under a picture; things that share one are told apart by their size.
func label_of(entry: Dictionary) -> String:
	var text: String = entry.name
	if _twice.has(text) and entry.kind == "object":
		text = "%dx%d %s" % [entry.width, entry.length, text]
	return ("★ " if lists.is_favourite(entry.key) else "") + text

## The list breaks a long name anywhere, so break it at the space that leaves the shortest longer line.
static func _in_two_lines(text: String) -> String:
	if text.length() <= LINE:
		return text
	var best := -1
	for i in text.length():
		if text[i] == " " and (best < 0 or maxi(i, text.length() - i - 1) < maxi(best, text.length() - best - 1)):
			best = i
	return text if best < 0 else text.substr(0, best) + "\n" + text.substr(best + 1)

## Items come with a painted icon; the rest is rendered when it is scrolled into view.
func _icon_of(entry: Dictionary) -> Texture2D:
	return ItemIcons.of(entry.key) if entry.kind == "item" else null

func _want() -> void:
	_wanted = true
	set_process(true)

## Ask for the pictures of what is in view, once the list has laid itself out.
func _process(_delta: float) -> void:
	if not _wanted or not grid.is_visible_in_tree():
		return
	_wanted = false
	set_process(false)
	thumbs.forget_queue()
	grid.force_update_list_size()
	var top := grid.get_v_scroll_bar().value
	var bottom := top + grid.size.y
	for model: String in _row_of_model.keys():
		for row: int in _row_of_model[model]:
			var rect := grid.get_item_rect(row)
			if rect.end.y >= top and rect.position.y <= bottom:
				var picture := thumbs.get_thumb(model)
				if picture != null:
					_on_thumb(model, picture)
				break

func _on_thumb(model: String, texture: Texture2D) -> void:
	for row: int in _row_of_model.get(model, []):
		grid.set_item_icon(row, texture)
	_row_of_model.erase(model)

## The footprint from above, for what has no picture (yet).
func _placeholder(entry: Dictionary) -> Texture2D:
	var width: int = entry.width
	var length: int = entry.length
	var shape := [width, length, entry.wall]
	if not _blanks.has(shape):
		var image := Image.create_empty(ICON, ICON, false, Image.FORMAT_RGBA8)
		var unit := mini(12, (ICON - 12) / maxi(width, length))
		var size := Vector2i(width, length) * maxi(unit, 1)
		var at := (Vector2i(ICON, ICON) - size) / 2
		# Edged, so that a small one still reads as a drawing and not as an empty cell.
		image.fill_rect(Rect2i(at, size), Color(0.78, 0.72, 0.6, 0.7))
		image.fill_rect(Rect2i(at, size).grow(-2), Color(0.78, 0.72, 0.6, 0.25))
		if entry.wall:
			image.fill_rect(Rect2i(at, Vector2i(size.x, 3)), Color(0.78, 0.72, 0.6, 0.6))
		_blanks[shape] = ImageTexture.create_from_image(image)
	return _blanks[shape]

static func _tip(entry: Dictionary) -> String:
	var lines := PackedStringArray([entry.name, entry.key, entry.category])
	if entry.kind == "object":
		lines.append("%d x %d%s%s" % [entry.width, entry.length, ", wall" if entry.wall else "",
			", blocks walking" if entry.blocks_walk else ""])
	if not entry.examine.is_empty():
		lines.append(entry.examine)
	return "\n".join(lines)

func _fill_categories() -> void:
	_categories.clear()
	var choices := [["", ALL], [FAVOURITES, FAVOURITES], [RECENT, RECENT]]
	if not kind.is_empty():
		for name: String in catalogue.categories(kind):
			choices.append([name, name.capitalize()])
	for choice: Array in choices:
		_categories.add_item(choice[1])
		_categories.set_item_metadata(_categories.item_count - 1, choice[0])
		if choice[0] == category:
			_categories.select(_categories.item_count - 1)

func _on_clicked(row: int, _at: Vector2, button: int) -> void:
	if button == MOUSE_BUTTON_LEFT:
		pick(shown[row])
	elif button == MOUSE_BUTTON_RIGHT:
		_menu_key = shown[row].key
		_menu.clear()
		_menu.add_item("Remove favourite" if lists.is_favourite(_menu_key) else "Add to favourites", 0)
		_menu.add_item("Replace all of these...", 1)
		_menu.position = Vector2i(grid.get_screen_position() + grid.get_local_mouse_position())
		_menu.popup()

func _on_menu(id: int) -> void:
	if id == 0:
		toggle_favourite(_menu_key)
	else:
		Dialogs.for_state(state, self).replace_all(_menu_key, state.selection)

func _on_search_input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key != null and key.pressed and key.keycode in [KEY_DOWN, KEY_UP] and not shown.is_empty():
		search.accept_event()
		var now := grid.get_selected_items()
		var from: int = now[0] if _stepped and not now.is_empty() else (-1 if key.keycode == KEY_DOWN else 1)
		_stepped = true
		grid.select(clampi(from + (1 if key.keycode == KEY_DOWN else -1), 0, shown.size() - 1))
		grid.ensure_current_is_visible()
	if key != null and key.pressed and key.keycode == KEY_ESCAPE:
		search.accept_event()
		search.release_focus()
		if not search.text.is_empty():
			search.text = ""
			refresh()

func _on_brush_changed(brush: Dictionary) -> void:
	if brush.get("type") == "entry" and (lists.recent.is_empty() or lists.recent.front() != brush.key):
		lists.used(brush.key)
	_select(brush)

## Show the brush as chosen, if the grid holds it.
func _select(brush: Dictionary) -> void:
	grid.deselect_all()
	if brush.get("type") != "entry":
		return
	for row in shown.size():
		if shown[row].key == brush.key:
			grid.select(row)
			grid.ensure_current_is_visible()
			_want()
			return
