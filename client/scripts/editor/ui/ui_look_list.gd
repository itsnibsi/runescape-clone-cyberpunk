extends Tree
## What of the look can be edited: its colours, its spaces and its kinds of type. The frames and styles made of them are in
## the file.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const SWATCH := Vector2i(28, 14)

## `color.<name>`, `space` or `type.<name>`.
signal picked(what: String)

var _rows := {}  # what -> TreeItem
var _filling := false
var _shown := ""  # what was chosen when it was last filled

func _init() -> void:
	columns = 2
	hide_root = true
	focus_mode = Control.FOCUS_NONE
	select_mode = Tree.SELECT_ROW
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	set_column_expand_ratio(0, 5)
	set_column_expand_ratio(1, 3)
	item_selected.connect(func() -> void:
		if not _filling:
			picked.emit.call_deferred(get_selected().get_metadata(0)))  # a tree cannot be filled again within its own click

func fill(look: Dictionary, chosen: String, wrong: Array) -> void:
	_filling = true
	clear()
	_rows.clear()
	var root := create_item()
	var colors: Dictionary = look.get("color", {})
	_head(root, "Colours")
	for name: String in colors:
		var row := _row(root, "color." + name, name, colors[name], wrong)
		var swatch := Image.create(SWATCH.x, SWATCH.y, false, Image.FORMAT_RGBA8)
		swatch.fill(Color.from_string(colors[name], Color.MAGENTA))
		row.set_icon(0, ImageTexture.create_from_image(swatch))
	_head(root, "Spaces")
	var spaces: Dictionary = look.get("space", {})
	_row(root, "space", ", ".join(spaces.keys()), ", ".join(spaces.values().map(func(v: Variant) -> String: return str(v))), wrong)
	_head(root, "Type")
	for name: String in look.get("type", {}):
		_row(root, "type." + name, name, str(look.type[name].get("size", "")), wrong)
	if _rows.has(chosen):
		_rows[chosen].select(0)
	if chosen != _shown and _rows.has(chosen):
		scroll_to_item(_rows[chosen])
	_shown = chosen
	_filling = false

func beside(what: String, by: int) -> String:
	var all := _rows.keys()
	return all[clampi(all.find(what) + by, 0, all.size() - 1)]

func _head(root: TreeItem, text: String) -> void:
	var row := create_item(root)
	row.set_text(0, text)
	row.set_custom_color(0, UiTheme.DIM)
	for column in 2:
		row.set_selectable(column, false)

func _row(root: TreeItem, what: String, text: String, note: String, wrong: Array) -> TreeItem:
	var row := create_item(root)
	_rows[what] = row
	row.set_metadata(0, what)
	row.set_text(0, text)
	row.set_text(1, note)
	row.set_custom_color(1, UiTheme.DIM.darkened(0.2))
	if wrong.any(func(key: String) -> bool: return key.begins_with("theme.base." + what)):
		row.set_custom_color(0, UiTheme.WORSE)
	return row
