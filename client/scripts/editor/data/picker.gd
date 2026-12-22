extends CanvasLayer
## Choose a definition or a model by name and picture. Type to find, arrows to move, `Enter` or a click to take it.
## `Picker.open(parent, title, entries, chosen, then)`: an entry is `{key, name, note, model}`.

const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const Modal := preload("res://scripts/editor/panels/modal.gd")
const CommandPalette := preload("res://scripts/editor/panels/command_palette.gd")
const Thumbnails := preload("res://scripts/editor/panels/thumbnails.gd")
const ItemIcons := preload("res://scripts/ui/item_icons.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const SIZE := Vector2(860, 520)
const MOST := 240
const PICTURE := 48

var search := LineEdit.new()
var list := ItemList.new()
var _count := Label.new()
var _thumbs := Thumbnails.new()
var _entries: Array = []
var _shown: Array = []
var _then := Callable()
var _pictured := false  # whether any of them has a picture

static func open(parent: Node, title: String, entries: Array, chosen: String, then: Callable) -> CanvasLayer:
	var made = (load("res://scripts/editor/data/picker.gd") as GDScript).new()
	made._entries = entries
	made._then = then
	made._pictured = entries.any(func(e: Dictionary) -> bool: return not e.get("model", "").is_empty())
	made._build(title)
	parent.add_child(made)
	made.refresh()
	made._choose_key.call_deferred(chosen)
	made.search.grab_focus()
	return made

func _build(title: String) -> void:
	layer = 70
	var away := ColorRect.new()
	away.color = Color(0, 0, 0, 0.45)
	away.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	away.gui_input.connect(func(event: InputEvent) -> void:
		if event is InputEventMouseButton and event.pressed:
			queue_free())
	add_child(away)
	var panel := PanelContainer.new()
	panel.custom_minimum_size = SIZE
	away.add_child(panel)
	panel.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	panel.grow_horizontal = Control.GROW_DIRECTION_BOTH
	panel.grow_vertical = Control.GROW_DIRECTION_BOTH
	var column := Kit.frame(panel, title)
	var row := HBoxContainer.new()
	column.add_child(row)
	search.placeholder_text = "search"
	search.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	search.text_changed.connect(func(_t: String) -> void: refresh())
	search.gui_input.connect(_on_key)
	search.text_submitted.connect(func(_t: String) -> void: take())
	row.add_child(search)
	_count.theme_type_variation = &"Note"
	row.add_child(_count)
	list.focus_mode = Control.FOCUS_NONE
	list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	list.max_columns = 0
	list.same_column_width = true
	list.fixed_column_width = 262
	list.fixed_icon_size = Vector2i(PICTURE, PICTURE)
	list.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	list.item_clicked.connect(func(_index: int, _at: Vector2, button: int) -> void:
		if button == MOUSE_BUTTON_LEFT:
			take.call_deferred())
	column.add_child(list)
	add_child(_thumbs)
	_thumbs.ready_for.connect(func(model: String, texture: Texture2D) -> void:
		for i: int in _shown.size():
			if _shown[i].get("model", "") == model:
				list.set_item_icon(i, texture))

func _enter_tree() -> void:
	Modal.open_count += 1

func _exit_tree() -> void:
	Modal.open_count -= 1

func refresh() -> void:
	var query := search.text.strip_edges()
	var ranked: Array = []
	for entry: Dictionary in _entries:
		var score := CommandPalette.score(query, entry.name, entry.key + " " + entry.get("note", ""))
		if score >= 0:
			ranked.append([score, ranked.size(), entry])
	ranked.sort_custom(func(a: Array, b: Array) -> bool: return [a[0], a[1]] < [b[0], b[1]])
	_shown = ranked.slice(0, MOST).map(func(r: Array) -> Dictionary: return r[2])
	_same_names()
	_count.text = "%d of %d" % [_shown.size(), ranked.size()] if ranked.size() > MOST else str(ranked.size())
	_thumbs.forget_queue()
	list.clear()
	list.fixed_icon_size = Vector2i(PICTURE, PICTURE) if _pictured else Vector2i.ZERO
	for entry: Dictionary in _shown:
		list.add_item(entry.name, _picture(entry))
		list.set_item_tooltip(list.item_count - 1, "%s\n%s" % [entry.name, entry.key])
	if not _shown.is_empty():
		list.select(0)

## Two things of one name are told apart by their keys.
func _same_names() -> void:
	var seen := {}
	for entry: Dictionary in _shown:
		seen[entry.name] = seen.get(entry.name, 0) + 1
	_shown = _shown.map(func(entry: Dictionary) -> Dictionary:
		if seen[entry.name] == 1:
			return entry
		var told := entry.duplicate()
		told.name = "%s  (%s)" % [entry.name, entry.get("note", entry.key)]
		return told)

func _picture(entry: Dictionary) -> Texture2D:
	var icon: Texture2D = ItemIcons.of(entry.key) if entry.key.begins_with("item.") else null
	return icon if icon != null else _thumbs.get_thumb(entry.get("model", ""))

func _choose_key(key: String) -> void:
	for i: int in _shown.size():
		if _shown[i].key == key:
			_choose(i)

func _choose(index: int) -> void:
	list.select(clampi(index, 0, _shown.size() - 1))
	list.ensure_current_is_visible()

func _on_key(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key == null or not key.pressed or _shown.is_empty():
		return
	var across := maxi(1, int(list.size.x / (list.fixed_column_width + 8)))
	var step: int = {KEY_DOWN: across, KEY_UP: -across, KEY_PAGEDOWN: across * 5, KEY_PAGEUP: -across * 5}.get(key.keycode, 0)
	if key.keycode == KEY_TAB:
		step = -1 if key.shift_pressed else 1
	if step != 0:
		search.accept_event()
		_choose(list.get_selected_items()[0] + step)

func take() -> void:
	var at := list.get_selected_items()
	if at.is_empty() or is_queued_for_deletion():
		return
	var key: String = _shown[at[0]].key
	queue_free()
	_then.call(key)

func _input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key != null and key.pressed and key.keycode == KEY_ESCAPE:
		get_viewport().set_input_as_handled()
		queue_free()

func _unhandled_key_input(_event: InputEvent) -> void:
	get_viewport().set_input_as_handled()
