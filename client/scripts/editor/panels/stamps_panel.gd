extends PanelContainer
## The stamps under the palette: pick one to place it, mirror it first, save the selection as a new one.
## Follows `../README.md`: `setup(state)`. `Ctrl+G` reaches it as `state.stamp_requested`.

const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const Catalogue := preload("res://scripts/editor/panels/catalogue.gd")
const Store := preload("res://scripts/editor/panels/stamp_store.gd")
const Preview := preload("res://scripts/editor/panels/stamp_preview.gd")

var state: Object
var store := Store.new()
var catalogue := Catalogue.new()
var stamps: Array = []
## The stamp in hand, mirrored as asked; empty if none.
var chosen: Dictionary = {}

var list := ItemList.new()
var name_edit := LineEdit.new()
var preview := Preview.new()
var _east_west: Button
var _north_south: Button
var _delete: Button
var _save: Button
var _body := VBoxContainer.new()
var _note: Label
## What a second click would do: "" , "delete" or "overwrite".
var _armed := ""

## `dir` is for tests.
func setup(editor_state: Object, dir := Store.DIR) -> void:
	state = editor_state
	store.dir = dir
	catalogue.load_content(state.get("content_dir") if state.get("content_dir") else Catalogue.content_dir())
	preview.catalogue = catalogue
	if state.has_signal("stamp_requested"):
		state.stamp_requested.connect(ask_name)
	if state.has_signal("brush_changed"):
		state.brush_changed.connect(_on_brush_changed)
	refresh()

func _init() -> void:
	theme = Kit.theme()
	var column := VBoxContainer.new()
	add_child(column)
	var head := Kit.toggle("Stamps", "Show or hide the stamps")
	head.button_pressed = true
	head.toggled.connect(func(open: bool) -> void: _body.visible = open)
	column.add_child(head)
	column.add_child(_body)

	list.custom_minimum_size.y = 84
	list.focus_mode = Control.FOCUS_NONE
	list.item_selected.connect(func(row: int) -> void: choose(stamps[row].name))
	_body.add_child(list)
	preview.custom_minimum_size.y = 90
	_body.add_child(preview)

	var row := HBoxContainer.new()
	_east_west = Kit.toggle("Mirror E-W", "Place it reflected left to right")
	_north_south = Kit.toggle("Mirror N-S", "Place it reflected top to bottom")
	for button: Button in [_east_west, _north_south]:
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		button.toggled.connect(func(_on: bool) -> void: _take())
		row.add_child(button)
	_body.add_child(row)

	name_edit.placeholder_text = "name"
	name_edit.text_submitted.connect(func(_text: String) -> void: save_selection())
	name_edit.text_changed.connect(func(_text: String) -> void: _disarm())
	name_edit.gui_input.connect(func(event: InputEvent) -> void:
		if event.is_action_pressed(&"ui_cancel"):
			name_edit.accept_event()
			name_edit.release_focus())
	_body.add_child(name_edit)
	var actions := HBoxContainer.new()
	_save = Kit.chip("Save selection", save_selection, "Ctrl+G")
	_save.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	actions.add_child(_save)
	actions.add_child(Kit.chip("Rename", rename_chosen, "Give the chosen stamp the name typed above"))
	_delete = Kit.chip("Delete", delete_chosen)
	actions.add_child(_delete)
	_body.add_child(actions)
	_note = Kit.note("")
	_body.add_child(_note)

func refresh() -> void:
	stamps = store.all()
	list.clear()
	for stamp: Dictionary in stamps:
		var row := list.add_item("%s   %dx%d" % [stamp.name, stamp.size[0], stamp.size[1]])
		list.set_item_tooltip(row, "%d objects, %d people, %d items%s" % [stamp.objects.size(), stamp.npcs.size(),
			stamp.items.size(), ", with ground" if not stamp.ground.is_empty() else ""])
		if stamp.name == chosen.get("name", ""):
			list.select(row)

## Take the stamp of this name in hand.
func choose(name: String) -> void:
	for row in stamps.size():
		if stamps[row].name == name:
			list.select(row)
			chosen = stamps[row]
			name_edit.text = name
			_disarm()
			_take()
			return

func ask_name() -> void:
	_body.visible = true
	name_edit.grab_focus()
	name_edit.select_all()

func save_selection() -> void:
	var name := name_edit.text.strip_edges()
	if Store.file_name(name).is_empty():
		_tell("Give it a name first.", true)
		name_edit.grab_focus()
		return
	var clip: Dictionary = state.selection_clip(name)
	if clip.is_empty() and not state.selection.is_empty():
		return  # the state has said why
	if clip.is_empty() or Store.is_empty(clip):
		_tell("Select something first.", true)
		return
	if store.has(name) and _armed != "overwrite":
		_armed = "overwrite"
		_save.text = "Replace it?"
		_tell("There is a stamp called that. Click again to replace it.", true)
		return
	clip.name = name
	var saved := store.save(clip)
	_disarm()
	name_edit.release_focus()
	refresh()
	_tell("Saved %s." % name if saved else "Could not write %s." % store.path_of(name), not saved)

func rename_chosen() -> void:
	var to := name_edit.text.strip_edges()
	if chosen.is_empty() or to == chosen.name:
		_tell("Pick a stamp, type its new name, then Rename.", true)
		return
	if not store.rename(chosen.name, to):
		_tell("Not renamed: that name is taken or unusable.", true)
		return
	chosen.name = to
	refresh()
	_tell("Renamed to %s." % to)

func delete_chosen() -> void:
	if chosen.is_empty():
		return
	if _armed != "delete":
		_armed = "delete"
		_delete.text = "Really?"
		_tell("Click again to delete %s." % chosen.name, true)
		return
	var name: String = chosen.name
	var removed := store.remove(name)
	chosen = {}
	preview.show_clip({})
	_disarm()
	refresh()
	if state.brush.get("type") == "clip":
		state.set_brush({})
	_tell("Deleted %s." % name if removed else "Could not delete %s." % name, not removed)

## `chosen` with the mirroring asked for.
func as_placed() -> Dictionary:
	var clip := chosen
	var size_of := func(key: String) -> Vector2i:
		var def := catalogue.find(key)
		return Vector2i(def.get("width", 1), def.get("length", 1))
	if _east_west.button_pressed:
		clip = Store.mirrored(clip, true, size_of)
	if _north_south.button_pressed:
		clip = Store.mirrored(clip, false, size_of)
	return clip

func _take() -> void:
	if chosen.is_empty():
		return
	var clip := as_placed()
	preview.show_clip(clip)
	state.set_brush({"type": "clip", "clip": clip})

func _on_brush_changed(brush: Dictionary) -> void:
	if brush.get("type") != "clip":
		list.deselect_all()
		chosen = {}
		preview.show_clip({})

func _tell(text: String, bad := false) -> void:
	_note.text = text
	state.say(text, bad)

func _disarm() -> void:
	_armed = ""
	_delete.text = "Delete"
	_save.text = "Save selection"
