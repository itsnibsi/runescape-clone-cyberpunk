extends CanvasLayer
## `Ctrl+P`: everything the editor can do and everything it can place, found by typing a few letters. Arrows choose,
## `Enter` does it, `Esc` closes. Typing a tile ("120, 34") goes there.
## `open(parent, sources)`: each source is `func(query: String) -> Array` of `{text, note, run, score}`.

const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const Modal := preload("res://scripts/editor/panels/modal.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const WIDTH := 620
const MOST := 60
const TALL := 380

var search := LineEdit.new()
var list := Tree.new()
var shown: Array = []
var _sources: Array = []

static func open(parent: Node, sources: Array) -> CanvasLayer:
	var made = (load("res://scripts/editor/panels/command_palette.gd") as GDScript).new()
	made._sources = sources
	parent.add_child(made)
	return made

func _init() -> void:
	layer = 60
	var away := Control.new()  # a click beside it closes it
	away.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	away.gui_input.connect(func(event: InputEvent) -> void:
		if event is InputEventMouseButton and event.pressed:
			queue_free())
	add_child(away)
	var panel := PanelContainer.new()
	panel.custom_minimum_size = Vector2(WIDTH, TALL)
	panel.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
	panel.offset_left = -WIDTH / 2.0
	panel.offset_right = WIDTH / 2.0
	panel.offset_top = 96
	away.add_child(panel)
	var column := Kit.frame(panel, "Do or place")
	search.placeholder_text = "a command, a thing to place, or a tile such as 120, 34"
	search.text_changed.connect(func(_t: String) -> void: refresh())
	search.gui_input.connect(_on_key)
	search.text_submitted.connect(func(_t: String) -> void: run_chosen())
	column.add_child(search)
	list.columns = 2
	list.hide_root = true
	list.focus_mode = Control.FOCUS_NONE
	list.select_mode = Tree.SELECT_ROW
	list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	list.set_column_expand_ratio(0, 3)
	list.item_mouse_selected.connect(func(_at: Vector2, button: int) -> void:
		if button == MOUSE_BUTTON_LEFT:
			run_chosen.call_deferred())
	column.add_child(list)

func _ready() -> void:
	refresh()
	search.grab_focus()

func _enter_tree() -> void:
	Modal.open_count += 1

func _exit_tree() -> void:
	Modal.open_count -= 1

func refresh() -> void:
	var query := search.text.strip_edges()
	var found: Array = []
	for source: Callable in _sources:
		found.append_array(source.call(query))
	for i in found.size():
		found[i].order = i
	found.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return [a.score, a.order] < [b.score, b.order])
	shown = found.slice(0, MOST)
	list.clear()
	var root := list.create_item()
	for one: Dictionary in shown:
		var row := list.create_item(root)
		row.set_text(0, one.text)
		row.set_text(1, one.note)
		row.set_custom_color(1, UiTheme.DIM)
		row.set_text_alignment(1, HORIZONTAL_ALIGNMENT_RIGHT)
	if shown.is_empty():
		var row := list.create_item(root)
		row.set_text(0, "Nothing is called that.")
		row.set_custom_color(0, UiTheme.DIM)
	else:
		_choose(0)

func _choose(index: int) -> void:
	var row := list.get_root().get_child(clampi(index, 0, shown.size() - 1))
	row.select(0)
	list.scroll_to_item(row)

func _on_key(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key == null or not key.pressed or shown.is_empty():
		return
	var step: int = {KEY_DOWN: 1, KEY_UP: -1, KEY_PAGEDOWN: 10, KEY_PAGEUP: -10}.get(key.keycode, 0)
	if step != 0:
		search.accept_event()
		_choose(list.get_selected().get_index() + step)

func run_chosen() -> void:
	if shown.is_empty() or list.get_selected() == null:
		return
	var chosen: Dictionary = shown[list.get_selected().get_index()]
	queue_free()
	Modal.open_count -= 1  # what it does may ask something of its own at once
	chosen.run.call()
	Modal.open_count += 1

func _input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key != null and key.pressed and key.keycode == KEY_ESCAPE:
		get_viewport().set_input_as_handled()
		queue_free()

func _unhandled_key_input(_event: InputEvent) -> void:
	get_viewport().set_input_as_handled()

## How well `text` answers `query`, best lowest; -1 for not at all. Every word has to be in `text` or `more`.
static func score(query: String, text: String, more := "") -> int:
	var name := text.to_lower()
	var asked := query.to_lower()
	if asked.is_empty() or name == asked:
		return 0
	var total := 1 if name.begins_with(asked) else 2
	var starts := " " + name.replace("(", " ").replace("-", " ")
	for word in asked.split(" ", false):
		if starts.contains(" " + word):
			continue
		if name.contains(word):
			total += 2
		elif more.to_lower().contains(word):
			total += 6
		else:
			return -1
	return total
