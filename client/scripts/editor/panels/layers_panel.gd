extends PanelContainer
## The layers of what is around, each with a tick to show it and one to lock it (`../layers.gd`). A click on a name shows
## that one alone. `setup(state, counts)`; `counts` is `func() -> Dictionary` of layer -> how many are near.

const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const SHOW := 0
const LOCK := 1
const NAME := 2
const COUNT := 3

var state: Object
var counts := Callable()
var tree := Tree.new()
var _reset: Button
var _filling := false

func setup(editor_state: Object, count: Callable) -> void:
	state = editor_state
	counts = count
	state.layers.changed.connect(refresh)
	visibility_changed.connect(refresh)
	refresh()

func _init() -> void:
	var column := Kit.frame(self, "Layers")
	tree.columns = 4
	tree.hide_root = true
	tree.column_titles_visible = true
	tree.focus_mode = Control.FOCUS_NONE
	tree.size_flags_vertical = Control.SIZE_EXPAND_FILL
	tree.custom_minimum_size.y = 90
	tree.add_theme_font_size_override(&"font_size", UiTheme.FONT_SMALL)
	tree.add_theme_font_size_override(&"title_button_font_size", UiTheme.FONT_SMALL)
	tree.add_theme_constant_override(&"v_separation", 1)
	for title: Array in [[SHOW, "Show", 44], [LOCK, "Lock", 42], [NAME, "", 60], [COUNT, "Near", 44]]:
		tree.set_column_title(title[0], title[1])
		tree.set_column_expand(title[0], title[0] == NAME)
		tree.set_column_custom_minimum_width(title[0], title[2])
	tree.item_edited.connect(_on_edited)
	tree.item_mouse_selected.connect(_on_clicked)
	column.add_child(tree)
	_reset = Kit.chip("Show and unlock all", func() -> void: state.layers.reset())
	column.add_child(_reset)

func names() -> PackedStringArray:
	var out := PackedStringArray()
	for item in tree.get_root().get_children():
		out.append(item.get_metadata(NAME))
	return out

func refresh() -> void:
	if state == null or _filling or not is_visible_in_tree():
		return
	var near: Dictionary = counts.call()
	for layer: String in state.layers.hidden.keys() + state.layers.locked.keys():
		if not near.has(layer):
			near[layer] = 0  # or there would be no way to bring it back
	var layers := near.keys()
	layers.sort()
	_filling = true
	tree.clear()
	var root := tree.create_item()
	for layer: String in layers:
		var row := tree.create_item(root)
		for column: Array in [[SHOW, not state.layers.hidden.has(layer), "Draw %s"], [LOCK, state.layers.locked.has(layer), "Leave %s alone"]]:
			row.set_cell_mode(column[0], TreeItem.CELL_MODE_CHECK)
			row.set_checked(column[0], column[1])
			row.set_editable(column[0], true)
			row.set_tooltip_text(column[0], column[2] % layer)
		row.set_text(NAME, layer.capitalize())
		row.set_metadata(NAME, layer)
		row.set_tooltip_text(NAME, "Click: only this one, and again for all")
		row.set_text(COUNT, str(near[layer]))
		row.set_text_alignment(COUNT, HORIZONTAL_ALIGNMENT_RIGHT)
		row.set_custom_color(NAME, UiTheme.DIM if state.layers.hidden.has(layer) else UiTheme.TEXT)
		row.set_custom_color(COUNT, UiTheme.DIM)
	_filling = false
	_reset.disabled = state.layers.hidden.is_empty() and state.layers.locked.is_empty()

func _on_edited() -> void:
	var row := tree.get_edited()
	var layer: String = row.get_metadata(NAME)
	var on := row.is_checked(tree.get_edited_column())
	# After this signal: the tree may not be filled again from inside it.
	if tree.get_edited_column() == SHOW:
		state.layers.set_hidden.call_deferred(layer, not on)
	else:
		state.layers.set_locked.call_deferred(layer, on)

func _on_clicked(_at: Vector2, button: int) -> void:
	if button == MOUSE_BUTTON_LEFT and tree.get_selected_column() == NAME:
		state.layers.solo.call_deferred(tree.get_selected().get_metadata(NAME), names())
