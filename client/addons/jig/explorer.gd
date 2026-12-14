@tool
extends VBoxContainer
## The Content Explorer tab: every definition from `studio content-index`, searchable, with what each uses and what
## uses it, and `New ...` starters from `studio new`. Nothing waits on `studio`: the last index is shown at once.

const Model := preload("res://addons/jig/explorer_model.gd")
const Opener := preload("res://addons/jig/opener.gd")
const CACHE := "res://.godot/jig_index.json"

signal open_file(path: String)

var bridge: Node
var _index := {"error": "", "entries": [], "used_by": {}}
var _refresh: Button
var _new: MenuButton
var _status: Label
var _kind: OptionButton
var _search: LineEdit
var _sort: OptionButton
var _unused: CheckBox
var _group: CheckBox
var _count: Label
var _list: ItemList
var _shown: Array = []
var _title: Label
var _facts: Label
var _open: Button
var _uses: ItemList
var _used_by: ItemList
var _uses_keys: Array = []
var _used_by_keys: Array = []
var _dialog: ConfirmationDialog
var _name_edit: LineEdit
var _name_hint: Label
var _new_kind := ""
var _select_after := ""
var _loaded := false

func _ready() -> void:
	_build()
	bridge.finished.connect(_on_finished)
	if FileAccess.file_exists(CACHE):
		_show_index(Model.parse_index(FileAccess.get_file_as_string(CACHE)), " (last run)")
	visibility_changed.connect(func() -> void:
		if is_visible_in_tree() and not _loaded:
			_load_index())

func _build() -> void:
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	var bar := HBoxContainer.new()
	add_child(bar)
	_refresh = Button.new()
	_refresh.text = "Refresh"
	_refresh.tooltip_text = "studio content-index: reread every definition and script"
	_refresh.pressed.connect(_load_index)
	bar.add_child(_refresh)
	_new = MenuButton.new()
	_new.text = "New"
	_new.tooltip_text = "studio new: starter content that passes content-check"
	var popup := _new.get_popup()
	for kind: String in Model.NEW_KINDS:
		popup.add_item("New %s..." % kind.capitalize())
	popup.index_pressed.connect(func(i: int) -> void: _ask_name(Model.NEW_KINDS[i]))
	bar.add_child(_new)
	_status = Label.new()
	_status.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bar.add_child(_status)

	var split := HSplitContainer.new()
	split.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(split)

	var left := VBoxContainer.new()
	left.custom_minimum_size.x = 380
	split.add_child(left)
	var filters := HBoxContainer.new()
	left.add_child(filters)
	_kind = OptionButton.new()
	_kind.item_selected.connect(func(_i: int) -> void: _refill())
	filters.add_child(_kind)
	_search = LineEdit.new()
	_search.placeholder_text = "Search key, name or file"
	_search.clear_button_enabled = true
	_search.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_search.text_changed.connect(func(_t: String) -> void: _refill())
	filters.add_child(_search)
	var options := HBoxContainer.new()
	left.add_child(options)
	_sort = OptionButton.new()
	_sort.tooltip_text = "Order of the list"
	for mode: String in Model.SORTS:
		_sort.add_item("Sort: " + Model.SORTS[mode])
	_sort.item_selected.connect(func(_i: int) -> void: _refill())
	options.add_child(_sort)
	_group = CheckBox.new()
	_group.text = "By file"
	_group.tooltip_text = "Group the list under the file each definition is in"
	_group.toggled.connect(func(_on: bool) -> void: _refill())
	options.add_child(_group)
	_unused = CheckBox.new()
	_unused.text = "Unused"
	_unused.tooltip_text = "Only what no definition, script or map refers to. Quests, vars and abilities the engine reads show here too."
	_unused.toggled.connect(func(_on: bool) -> void: _refill())
	options.add_child(_unused)
	_count = Label.new()
	_count.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_count.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	options.add_child(_count)
	_list = ItemList.new()
	_list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_list.item_selected.connect(func(_i: int) -> void: _show_selected())
	left.add_child(_list)

	var right := VBoxContainer.new()
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	split.add_child(right)
	_title = Label.new()
	_title.add_theme_font_size_override("font_size", 18)
	right.add_child(_title)
	_facts = Label.new()
	_facts.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	right.add_child(_facts)
	_open = Button.new()
	_open.text = "Open file"
	_open.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_open.pressed.connect(func() -> void: _open_ref(_current_key()))
	right.add_child(_open)
	var columns := HBoxContainer.new()
	columns.size_flags_vertical = Control.SIZE_EXPAND_FILL
	right.add_child(columns)
	_uses = _reference_list(columns, "Uses")
	_used_by = _reference_list(columns, "Used by")
	_uses.item_activated.connect(func(i: int) -> void: _follow(_uses_keys[i]))
	_used_by.item_activated.connect(func(i: int) -> void: _follow(_used_by_keys[i]))

	_dialog = ConfirmationDialog.new()
	_dialog.confirmed.connect(_create)
	var box := VBoxContainer.new()
	_name_edit = LineEdit.new()
	_name_edit.custom_minimum_size.x = 320
	_name_edit.text_changed.connect(_check_name)
	_name_edit.text_submitted.connect(func(_t: String) -> void:
		if not _dialog.get_ok_button().disabled:
			_dialog.hide()
			_create())
	box.add_child(_name_edit)
	_name_hint = Label.new()
	box.add_child(_name_hint)
	_dialog.add_child(box)
	add_child(_dialog)
	_show_nothing()

func _reference_list(parent: Control, title: String) -> ItemList:
	var box := VBoxContainer.new()
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(box)
	var label := Label.new()
	label.text = title + " (double-click to go there)"
	box.add_child(label)
	var list := ItemList.new()
	list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	box.add_child(list)
	return list

# --- the index -----------------------------------------------------------------------------------------------

func _load_index() -> void:
	if bridge.run("index", PackedStringArray(["content-index"])):
		_refresh.disabled = true
		_status.text = "Reading content..."

func _on_finished(id: String, result: Dictionary) -> void:
	match id:
		"index":
			_loaded = true
			_refresh.disabled = false
			var parsed := Model.parse_index(result.stdout)
			if parsed.error != "":
				_status.text = "%s %s" % [parsed.error, result.stderr.left(200)]
				return
			var file := FileAccess.open(CACHE, FileAccess.WRITE)
			if file:
				file.store_string(result.stdout)
			_show_index(parsed, "")
		"new":
			var failed: bool = result.stdout.find("created ") < 0
			if failed:
				_status.text = "Could not create it. " + result.stderr.left(300)
			else:
				_status.text = "Created " + _select_after
				_loaded = false
				_load_index()

func _show_index(parsed: Dictionary, note: String) -> void:
	if parsed.error != "":
		_status.text = parsed.error
		return
	_index = parsed
	var kinds := Model.kinds(_index.entries)
	var chosen := _kind.get_item_text(_kind.selected) if _kind.selected >= 0 else "All kinds"
	_kind.clear()
	_kind.add_item("All kinds")
	for kind: String in kinds:
		_kind.add_item(kind)
	for i in _kind.item_count:
		if _kind.get_item_text(i) == chosen:
			_kind.select(i)
	if _status.text.begins_with("Created "):
		pass
	else:
		_status.text = "%d definitions%s" % [_index.entries.size(), note]
	_refill()
	if _select_after != "":
		_select(_select_after)
		_select_after = ""

func _kind_filter() -> String:
	return "" if _kind.selected <= 0 else _kind.get_item_text(_kind.selected)

func _refill() -> void:
	var keep := _current_key()
	var entries := Model.filter(_index.entries, _kind_filter(), _search.text)
	if _unused.button_pressed:
		entries = Model.unreferenced(entries, _index)
	entries = Model.sort_entries(entries, Model.SORTS.keys()[maxi(_sort.selected, 0)], _index)
	_shown = Model.rows(entries, _group.button_pressed)
	_list.clear()
	for row: Dictionary in _shown:
		if row.has("header"):
			_list.add_item(row.header)
			var at := _list.item_count - 1
			_list.set_item_disabled(at, true)
			_list.set_item_selectable(at, false)
			_list.set_item_custom_fg_color(at, Color(0.55, 0.65, 0.8))
			continue
		_list.add_item(row.key if row.name == "" else "%s   %s" % [row.key, row.name])
	_count.text = "%d of %d" % [entries.size(), _index.entries.size()]
	_select(keep)

func _select(key: String) -> void:
	for i in _shown.size():
		if _shown[i].get("key", "") == key and key != "":
			_list.select(i)
			_list.ensure_current_is_visible()
			_show_selected()
			return
	if _list.get_selected_items().is_empty():
		_show_nothing()

func _current_key() -> String:
	var picked := _list.get_selected_items()
	return "" if picked.is_empty() else _shown[picked[0]].get("key", "")

# --- one definition ------------------------------------------------------------------------------------------

func _show_nothing() -> void:
	_title.text = "Select a definition"
	_facts.text = ""
	_open.disabled = true
	_uses.clear()
	_used_by.clear()
	_uses_keys = []
	_used_by_keys = []

func _show_selected() -> void:
	var key := _current_key()
	if key == "":
		return _show_nothing()
	var entry: Dictionary = _shown[_list.get_selected_items()[0]]
	_title.text = key
	var parts := []
	if entry.name != "":
		parts.append(entry.name)
	if entry.id > 0:
		parts.append("id %d" % entry.id)
	parts.append(entry.file)
	_facts.text = "   ".join(parts)
	_open.disabled = false
	_uses_keys = Model.uses(_index, key)
	_used_by_keys = Model.used_by(_index, key)
	_fill(_uses, _uses_keys)
	_fill(_used_by, _used_by_keys)

func _fill(list: ItemList, keys: Array) -> void:
	list.clear()
	for key: String in keys:
		list.add_item(key)
	if keys.is_empty():
		list.add_item("nothing")
		list.set_item_disabled(0, true)

## A definition is selected (clearing a filter that hides it); a script is opened.
func _follow(ref: String) -> void:
	if ref.begins_with("script:"):
		return _open_ref(ref)
	if _kind_filter() != "" or _search.text != "" or _unused.button_pressed:
		_kind.select(0)
		_search.text = ""
		_unused.button_pressed = false
		_refill()
	_select(ref)

func _open_ref(ref: String) -> void:
	var path := Model.reference_path(_index, ref, bridge.repo_root())
	if path == "":
		return
	var problem := Opener.open_external(path, 1)
	if problem != "":
		_status.text = problem

# --- starters ------------------------------------------------------------------------------------------------

func _ask_name(kind: String) -> void:
	_new_kind = kind
	_dialog.title = "New %s" % kind
	_name_edit.text = ""
	_name_edit.placeholder_text = "key name, e.g. rusty_hinge"
	_check_name("")
	_dialog.popup_centered()
	_name_edit.grab_focus()

func _check_name(text: String) -> void:
	var problem := Model.name_problem(text)
	_dialog.get_ok_button().disabled = problem != ""
	_name_hint.text = "" if text == "" else (problem if problem != "" else "Creates %s.%s" % [_new_kind, text])
	if text == "":
		_name_hint.text = "A recipe needs its item first (New Item with the same name)." if _new_kind == "recipe" else ""

func _create() -> void:
	var name := _name_edit.text
	if bridge.run("new", Model.new_args(_new_kind, name)):
		_select_after = "%s.%s" % [_new_kind, name]
		_status.text = "Creating %s..." % _select_after
