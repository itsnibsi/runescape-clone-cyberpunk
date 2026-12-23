extends Tree
## The parts of a window as a tree. Click one to choose it, drag it to another place, or drop a new one from the palette.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const LISTS := {"row": "children", "column": "children", "panel": "children", "scroll": "children", "tabs": "pages"}

signal picked(name: String)
## Something dragged came down: `carried` is `{part}` or `{kind}`.
signal dropped(carried: Dictionary, parent: String, at: int)
signal asked(name: String, at: Vector2)

var nodes := {}
var chosen := ""
var _rows := {}  # name -> TreeItem
var _filling := false

func _init() -> void:
	columns = 2
	focus_mode = Control.FOCUS_NONE
	select_mode = Tree.SELECT_ROW
	allow_rmb_select = true
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	set_column_expand_ratio(0, 5)
	set_column_expand_ratio(1, 3)
	for column in 2:
		set_column_clip_content(column, true)
	item_selected.connect(func() -> void:
		if not _filling:
			picked.emit.call_deferred(get_selected().get_metadata(0)))  # a tree cannot be filled again within its own click
	item_mouse_selected.connect(func(at: Vector2, button: int) -> void:
		if button == MOUSE_BUTTON_RIGHT:
			asked.emit.call_deferred(get_selected().get_metadata(0), get_global_transform() * at))

## `needs` are the names the game's code asks for; `wrong` those with something wrong. "" is the window itself.
func fill(title: String, window: Dictionary, chosen_one: String, needs: Dictionary, wrong: Array) -> void:
	_filling = true
	var shut: Array = _rows.keys().filter(func(name: String) -> bool: return is_instance_valid(_rows[name]) and _rows[name].collapsed)
	clear()
	_rows.clear()
	chosen = chosen_one
	var held: Variant = window.get("node", {})
	nodes = held if held is Dictionary else {}
	var top := _row(null, "", title, "window", needs, wrong)
	_branch(top, window.get("root", ""), needs, wrong)
	var lost := nodes.keys().filter(func(name: String) -> bool: return not _rows.has(name))
	if not lost.is_empty():
		var head := create_item(top)
		head.set_text(0, "In no part")
		head.set_tooltip_text(0, "Drag them in, or delete them: a window with these cannot be saved")
		head.set_selectable(0, false)
		head.set_selectable(1, false)
		head.set_custom_color(0, UiTheme.WORSE)
		for name: String in lost:
			if not _rows.has(name):
				_branch(head, name, needs, wrong)
	for name: String in shut:
		if _rows.has(name) and name != "":
			_rows[name].collapsed = true
	if _rows.has(chosen):
		var up: TreeItem = _rows[chosen].get_parent()
		while up != null:
			up.collapsed = false
			up = up.get_parent()
		_rows[chosen].select(0)
		scroll_to_item(_rows[chosen])
	_filling = false

func _branch(under: TreeItem, name: String, needs: Dictionary, wrong: Array) -> void:
	if not nodes.get(name) is Dictionary or _rows.has(name):
		return
	var row := _row(under, name, name, nodes[name].get("type", "?"), needs, wrong)
	for child: Variant in inside(name):
		_branch(row, str(child), needs, wrong)

func _row(under: TreeItem, name: String, text: String, type: String, needs: Dictionary, wrong: Array) -> TreeItem:
	var row := create_item(under)
	_rows[name] = row
	row.set_metadata(0, name)
	row.set_text(0, text)
	row.set_text(1, type)
	row.set_custom_color(1, UiTheme.DIM.darkened(0.2))
	if needs.has(name):
		row.set_text(1, type + " *")
		row.set_tooltip_text(0, "The game's code asks for it by this name: it cannot be deleted or renamed")
	if name in wrong:
		row.set_custom_color(0, UiTheme.WORSE)
	return row

func inside(name: String) -> Array:
	var node: Dictionary = nodes.get(name, {})
	var list: Variant = node.get(LISTS.get(node.get("type", ""), ""), [])
	return list if list is Array else []

## Every name with something in it that is `name` or in it.
func under(name: String) -> Array:
	var out := [name]
	for child: Variant in inside(name):
		if str(child) not in out:
			out.append_array(under(str(child)))
	return out

func parent_of(name: String) -> String:
	for parent: String in nodes:
		if name in inside(parent):
			return parent
	return ""

func is_open(name: String) -> bool:
	return LISTS.has(nodes.get(name, {}).get("type", ""))

## The name `by` rows further on in what is shown.
func beside(name: String, by: int) -> String:
	var row: TreeItem = _rows.get(name)
	for i: int in absi(by):
		var next := row.get_next_visible() if by > 0 else row.get_prev_visible()
		while next != null and not next.is_selectable(0):
			next = next.get_next_visible() if by > 0 else next.get_prev_visible()
		if next == null:
			break
		row = next
	return row.get_metadata(0)

# ---- dragging ----

func _get_drag_data(at: Vector2) -> Variant:
	var row := get_item_at_position(at)
	if row == null or not row.get_metadata(0) is String or row.get_metadata(0) == "":
		return null
	return carry(self, {"part": row.get_metadata(0)}, row.get_text(0))

## Show what is being dragged under the pointer.
static func carry(from: Control, what: Dictionary, text: String) -> Dictionary:
	var tag := Label.new()
	tag.text = "  " + text
	from.set_drag_preview(tag)
	return what

func _can_drop_data(at: Vector2, carried: Variant) -> bool:
	var fits: bool = carried is Dictionary and (carried.has("part") or carried.has("kind"))
	drop_mode_flags = DROP_MODE_ON_ITEM | DROP_MODE_INBETWEEN if fits else DROP_MODE_DISABLED
	return fits and not _spot(at).is_empty() and not (carried.has("part") and _spot(at)[0] in under(carried.part))

func _drop_data(at: Vector2, carried: Variant) -> void:
	var spot := _spot(at)
	dropped.emit(carried, spot[0], spot[1])

## `[parent, place]` for something dropped at a point, or empty.
func _spot(at: Vector2) -> Array:
	var row := get_item_at_position(at)
	if row == null or not row.get_metadata(0) is String or row.get_metadata(0) == "":
		return []
	var name: String = row.get_metadata(0)
	var section := get_drop_section_at_position(at)
	if is_open(name) and (section == 0 or section == 1 and row.get_first_child() != null and not row.collapsed):
		return [name, inside(name).size() if section == 0 else 0]
	var parent := parent_of(name)
	return [] if parent.is_empty() else [parent, inside(parent).find(name) + (0 if section < 0 else 1)]
