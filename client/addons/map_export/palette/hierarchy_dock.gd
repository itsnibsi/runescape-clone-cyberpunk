@tool
extends VBoxContainer
## The hierarchy dock: everything in the open area, grouped and searchable. Picking rows selects those nodes in the
## editor. The logic is in `hierarchy.gd`; edits go through `Ops` as one undo step.

signal template_saved

const Catalogue := preload("res://addons/map_export/catalogue.gd")
const Hierarchy := preload("res://addons/map_export/palette/hierarchy.gd")
const MapArea := preload("res://addons/map_export/nodes/map_area.gd")
const Ops := preload("res://addons/map_export/palette/ops.gd")
const Templates := preload("res://addons/map_export/palette/templates.gd")

## Kinds the dock may delete: the same pieces Erase takes.
const DELETABLE: Array[String] = ["object", "item_spawn"]

var undo: EditorUndoRedoManager

var _search: LineEdit
var _tree: Tree
var _count: Label
var _name: LineEdit
var _hidden: Array = []
var _entries: Array = []
var _syncing := false

func _ready() -> void:
	name = "Map hierarchy"
	custom_minimum_size = Vector2(180, 260)
	_search = LineEdit.new()
	_search.placeholder_text = "Search the area"
	_search.clear_button_enabled = true
	_search.text_changed.connect(func(_text: String) -> void: _fill())
	add_child(_search)
	var groups := HFlowContainer.new()
	for group in Hierarchy.GROUPS:
		var box := CheckBox.new()
		box.text = group
		box.button_pressed = true
		box.toggled.connect(_on_group_toggled.bind(group))
		groups.add_child(box)
	add_child(groups)
	_tree = Tree.new()
	_tree.hide_root = true
	_tree.select_mode = Tree.SELECT_MULTI
	_tree.size_flags_vertical = Control.SIZE_EXPAND_FILL
	# The tree reports each row it selects or drops one at a time, so read the whole selection once it has settled.
	_tree.multi_selected.connect(func(_item: TreeItem, _column: int, _selected: bool) -> void: _select_in_editor.call_deferred())
	_tree.item_activated.connect(frame_selection)
	add_child(_tree)
	_count = Label.new()
	add_child(_count)
	var buttons := HFlowContainer.new()
	buttons.add_child(_button("Refresh", "Read the open area again", refresh))
	buttons.add_child(_button("Frame", "Move the 3D view to the selection (double-click a row does the same)", frame_selection))
	buttons.add_child(_button("Delete selected", "Remove the selected pieces, as one undo step", _delete_selected))
	add_child(buttons)
	_name = LineEdit.new()
	_name.placeholder_text = "Template name"
	add_child(_name)
	add_child(_button("Keep selection as template", "Save the selected pieces as a placement template", _keep_selection))
	refresh()

## Read the open area again and redraw.
func refresh() -> void:
	var area := _area()
	_entries = [] if area == null else Hierarchy.collect(area, _describe)
	_fill()

func _fill() -> void:
	var picked := _selected_nodes()
	_syncing = true
	_tree.clear()
	var root := _tree.create_item()
	var shown := 0
	for group: Dictionary in Hierarchy.build(_entries, _search.text, _hidden):
		var parent := _tree.create_item(root)
		parent.set_text(0, "%s (%d)" % [group.group, group.entries.size()])
		parent.set_selectable(0, false)
		for entry: Dictionary in group.entries:
			var row := _tree.create_item(parent)
			row.set_text(0, "%s  %d,%d" % [entry.name, entry.tile.x, entry.tile.y])
			row.set_tooltip_text(0, entry.key if not entry.key.is_empty() else entry.kind)
			row.set_metadata(0, entry)
			if entry.node in picked:
				row.select(0)
			shown += 1
	_count.text = "%d of %d shown" % [shown, _entries.size()]
	_syncing = false

func _on_group_toggled(on: bool, group: String) -> void:
	if on:
		_hidden.erase(group)
	else:
		_hidden.append(group)
	_fill()

func _selected_entries() -> Array:
	var out: Array = []
	var row := _tree.get_next_selected(null)
	while row != null:
		out.append(row.get_metadata(0))
		row = _tree.get_next_selected(row)
	return out

func _selected_nodes() -> Array:
	return _selected_entries().filter(func(e: Dictionary) -> bool: return is_instance_valid(e.node)).map(
		func(e: Dictionary) -> Node: return e.node) if _tree.get_root() != null else []

func _select_in_editor() -> void:
	if _syncing:
		return
	var selection := EditorInterface.get_selection()
	selection.clear()
	for node: Node in _selected_nodes():
		selection.add_node(node)

## Ask the 3D view to do what its Focus on Selection (`F`) does. The editor has no call for it, so this sends it the key
## on its own input surface; if that surface cannot be found nothing happens.
func frame_selection() -> void:
	_select_in_editor()
	var node: Node = EditorInterface.get_editor_viewport_3d(0)
	while node != null and node.get_class() != "Node3DEditorViewport":
		node = node.get_parent()
	if node == null:
		return
	var key := InputEventKey.new()
	key.keycode = KEY_F
	key.physical_keycode = KEY_F
	key.pressed = true
	for control: Node in node.find_children("*", "Control", true, false):
		for link: Dictionary in (control as Control).gui_input.get_connections():
			if link.callable.get_method() == &"_sinput":
				(control as Control).gui_input.emit(key)
				return

func _delete_selected() -> void:
	var area := _area()
	var doomed := _selected_entries().filter(func(e: Dictionary) -> bool: return e.kind in DELETABLE).map(
		func(e: Dictionary) -> Node: return e.node)
	if area == null or doomed.is_empty() or undo == null:
		return
	Ops.remove_undoable(undo, area, doomed, "Map hierarchy: delete")
	refresh()

func _keep_selection() -> void:
	var objects := _selected_entries().filter(func(e: Dictionary) -> bool: return e.kind == "object").map(
		func(e: Dictionary) -> Dictionary: return {"key": e.key, "tile": e.tile, "rot": e.rot})
	if objects.is_empty():
		push_warning("Nothing saved: select at least one object.")
		return
	var low: Vector2i = objects[0].tile
	var high := low
	for o: Dictionary in objects:
		low = low.min(o.tile)
		high = high.max(o.tile)
	var template := Templates.capture(objects, Rect2i(low, high - low + Vector2i.ONE), _name.text.strip_edges())
	if Templates.save(template):
		template_saved.emit()
		print("Template saved: %s (%d objects)" % [template.name, template.objects.size()])
	else:
		push_warning("Nothing saved: give the template a name.")

func _area() -> Node3D:
	var root := EditorInterface.get_edited_scene_root()
	return root as Node3D if root != null and root.get_script() == MapArea else null

func _describe(key: String) -> Dictionary:
	var def: Dictionary = Catalogue.library().object(key)
	return {"name": def.get("name", ""), "category": def.get("category", ""), "interactable": not def.get("options", []).is_empty()}

func _button(text: String, tip: String, action: Callable) -> Button:
	var button := Button.new()
	button.text = text
	button.tooltip_text = tip
	button.pressed.connect(action)
	return button
