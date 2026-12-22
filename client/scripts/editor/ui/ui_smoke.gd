## The interface editor's part of the editor smoke (`editor_smoke.gd`), on a copy of the content: looks at every part, sets
## and clears every key, builds a window from nothing, changes the bank by clicks, drags and keys, saves, and finds the
## change in the running game. Answers what went wrong, or "".

const Modal := preload("res://scripts/editor/panels/modal.gd")
const Fields := preload("res://scripts/editor/ui/ui_fields.gd")
const BANK := "ui/bank.toml"
const LOOKS := "ui/base.toml"
const REDDER := Color("#ff9a5a")
## What `_builds` makes, written by hand.
const BY_HAND := """
[window.smoke_box]
title = "Smoke box"
place = "dock"
icon = "inventory"
min = [160, 100]
home = [854, 376, 212, 328]
root = "frame"

[window.smoke_box.node]
frame = { type = "column", gap = "gap", children = ["top", "pages"] }
top = { type = "row", children = ["find", "label"] }
label = { type = "label", text = "Carried", style = "note" }
find = { type = "field", text = "Search", clear = true, width = "fill" }
pages = { type = "tabs", pages = ["bag"], titles = ["Bag"] }

[window.smoke_box.node.bag]
type = "slots"
bind = "inventory.slots"
cell = 40
across = 4
rows = 7
search = "find"
menu = [{ do = "examine" }, { do = "cancel" }]
"""

var _smoke: Node
var _world: Node
var _ui: Object
var _doc: Object

func _init(smoke: Node, world: Node) -> void:
	_smoke = smoke
	_world = world

func run() -> String:
	var bag: Control = _world.bag_window
	if _world.window_at(bag.get_global_rect().get_center()) != "inventory":
		return "the bag is not found under the pointer"
	_world.open_ui_editor("inventory")
	if not _world.editing_ui() or _world.ui_editor.window != "inventory":
		return "the editor did not open on the inventory"
	_smoke._key(KEY_ESCAPE)
	await _smoke._frames(2)
	if _world.editing_ui():
		return "Esc did not close it"
	_smoke._key(KEY_F7)
	await _smoke._frames(3)
	if not _world.editing_ui():
		return "F7 did not open it"
	_ui = _world.ui_editor
	_doc = _ui.doc
	for part: Callable in [_looks_at_everything, _every_key, _clicks_and_types, _asks_until_answered, _builds, _tries, _changes_the_bank, _refuses, _changes_the_look, _keeps_work, _saves]:
		var why: String = await part.call()
		if not why.is_empty():
			return "%s: %s" % [part.get_method(), why]
	return "" if Modal.open_count == 0 else "a question stayed open"

func _click(at: Vector2, button := MOUSE_BUTTON_LEFT) -> void:
	_press(at, true, button)
	_press(at, false, button)

func _press(at: Vector2, down: bool, button := MOUSE_BUTTON_LEFT) -> void:
	var event := InputEventMouseButton.new()
	event.button_index = button
	event.pressed = down
	event.position = at
	event.global_position = at
	event.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
	_send(event)

## The way a mouse's events come: a drag asks the engine where the mouse is.
func _send(event: InputEvent) -> void:
	Input.parse_input_event(event)
	Input.flush_buffered_events()

func _drag(from: Vector2, to: Vector2, carried: Dictionary) -> void:
	if DisplayServer.get_name() != "headless":  # a window has the user's own mouse: only the end is tried
		var at: Vector2 = _ui.stage.get_global_transform().affine_inverse() * to
		var spot: Dictionary = _ui.stage.spot_at(at)
		_ui.drop(carried, spot.parent, spot.at)
		await _smoke._frames(2)
		return
	_press(from, true)
	for i in 6:
		var event := InputEventMouseMotion.new()
		event.position = from.lerp(to, (i + 1) / 6.0)
		event.global_position = event.position
		event.relative = (to - from) / 6.0
		event.button_mask = MOUSE_BUTTON_MASK_LEFT
		_send(event)
		await _smoke._frames(1)
	_press(to, false)
	await _smoke._frames(2)

## A point of a part in the preview, on the screen.
func _on(part: String, across := 0.5, down := 0.5) -> Vector2:
	var there: Rect2 = _ui.stage.rect_of(part)
	return _ui.stage.get_global_transform() * (there.position + there.size * Vector2(across, down))

func _looks_at_everything() -> String:
	for id: String in _ui._known():
		_ui.show_window(id)
		await _smoke._frames(2)
		if _ui.form._controls.is_empty():
			return "no form for the window %s" % id
		for name: String in _ui.fields.nodes():
			_ui.choose(name)
			await _smoke._frames(2)
			if _ui.form._controls.is_empty() and _ui.fields.type_of(name) != "row":
				return "no form for %s of %s" % [name, id]
			if not _ui.stage.rect_of(name).has_area():
				return "%s of %s is not to be seen when it is chosen" % [name, id]
	if not _doc.dirty().is_empty():
		return "looking changed %s" % _doc.dirty()
	# Chosen in the window by a click, and by the arrows in the tree.
	_ui.show_window("bank")
	await _smoke._frames(2)
	_click(_on("search"))
	if _ui.part != "search":
		return "a click on the search chose %s" % _ui.part
	_smoke._key(KEY_DOWN)
	await _smoke._shot("ui_slots")
	if _ui.part != "stored":
		return "the arrow went to %s" % _ui.part
	for screen: Array in _ui.SIZES:
		_ui.stage.screen = screen[1]
		await _smoke._frames(2)
		await _smoke._shot("ui_screen_%d" % int(screen[1].x))
		if not Rect2(Vector2.ZERO, _ui.stage.size).encloses(_ui.stage.rect_of("frame")):
			return "at %s the bank is not whole" % screen[0]
	_ui.stage.screen = Vector2.ZERO
	return ""

## Every key a part of every type can have is set to something else and left out again, by the form's own way.
func _every_key() -> String:
	var before: String = _doc.text(BANK)
	for type: String in _doc.node_types():
		_ui.choose("side")
		_ui.add_part(type)
		if _ui.part != type:
			return "%s was not added (%s)" % [type, _ui._status.text]
		_ui.choose(type)
		var spec: Dictionary = _ui.fields.kind(type)
		var missing: Array = _doc.node_keys(type).keys().filter(func(k: String) -> bool: return k not in Fields.NOT_HERE and not spec.fields.has(k))
		if not missing.is_empty() and missing != ["drag"]:
			return "a %s shows no %s" % [type, missing]
		for name: String in spec.fields:
			var of: Dictionary = spec.fields[name]
			if name.begins_with(Fields.TITLE_OF):
				continue
			for value: Variant in _values(of):
				_ui.form.put([name], value)
				if _ui.fields.value("").get(name) != value:
					return "%s.%s is %s, not %s (%s)" % [type, name, _ui.fields.value("").get(name), value, _ui._status.text]
			_ui.form.drop([name])
			if _ui.fields.value("").has(name):
				return "%s.%s is still there" % [type, name]
		await _smoke._frames(2)
	while not _doc.undo().label.is_empty():
		pass
	_ui.refresh()
	return "" if _doc.text(BANK) == before and _doc.dirty().is_empty() else "undoing it all did not bring the file back"

func _values(of: Dictionary) -> Array:
	match of.type:
		"text":
			return ["Some words"]
		"int":
			return [3]
		"bool":
			return [true, false]
		"enum":
			return of.choices.slice(0, 3)
		"either":
			return [3] + of.choices
		"list":
			return [[_values(of.items)[0]]]
		"table":
			return [of.get("default", {})]
	return []

## Clicks in the lists, and what is typed but not entered.
func _clicks_and_types() -> String:
	_ui.show_window("bank")
	await _smoke._frames(2)
	for name: String in ["search", "picks", "store"]:
		_click(_row_at(_ui.tree, name))
		await _smoke._frames(2)
		if _ui.part != name or _ui.tree.get_selected() == null or _ui.tree.get_selected().get_metadata(0) != name:
			return "a click on %s in the tree chose %s" % [name, _ui.part]
	_ui.show_look("color.text")
	await _smoke._frames(2)
	for what: String in ["color.dim", "color.amber"]:
		_click(_row_at(_ui._looks, what))
		await _smoke._frames(2)
		if _ui.look != what:
			return "a click on %s in the look chose %s" % [what, _ui.look]
	_ui.show_window("inventory")
	await _smoke._frames(2)
	_ui.form.put(["title"], "Smoke", true)
	var steps: String = _doc.text("ui/inventory.toml")
	_type_width(77)
	_ui.undo()
	if _doc.text("ui/inventory.toml") != steps:
		return "undo took back something other than what was being typed"
	await _smoke._frames(2)
	_type_width(178)
	_ui.choose(_ui.fields.nodes().keys()[0])
	await _smoke._frames(2)
	if not _doc.text("ui/inventory.toml").contains("178") or _ui.stage.built.window.min[0] != 178:
		return "a number typed but not entered is lost, or not shown: %s, shown %s, %s" % [_doc.value("window.inventory").min,
			_ui.stage.built.window.min, _ui._status.text]
	while not _doc.undo().label.is_empty():
		pass
	# A window whose size was taken out by hand can still be mended here.
	_doc.clear("window.inventory", ["min"])
	_ui.choose("")
	_ui.refresh()
	await _smoke._frames(2)
	_type_width(160)
	_ui.choose(_ui.fields.nodes().keys()[0])
	if not _doc.problems().is_empty():
		return "a missing size cannot be put back: %s" % _doc.problems()[0].message
	while not _doc.undo().label.is_empty():
		pass
	_ui.show_window("bank")
	return "" if _doc.dirty().is_empty() else "undoing left %s" % _doc.dirty()

## Type a number for how wide the window at least is, and do not press Enter.
func _type_width(to: int) -> void:
	_ui.choose("")
	var edit: LineEdit = _number_field()
	edit.grab_focus()
	edit.text = str(to)

func _number_field() -> LineEdit:
	var row: Node = _ui.form._rows[str(["min"])]
	return row.find_children("*", "LineEdit", true, false)[0]

func _row_at(tree: Tree, what: String) -> Vector2:
	var row: TreeItem = tree._rows[what]
	tree.scroll_to_item(row)
	for y: int in range(2, int(tree.size.y), 4):  # an item's own rectangle leaves the hidden root out of the count
		if tree.get_item_at_position(Vector2(60, y)) == row:
			return tree.get_global_transform() * Vector2(60, y + 4)
	return Vector2.ZERO

## Esc must not wave the question of recovery away: until it is answered nothing new is kept.
func _asks_until_answered() -> String:
	var asked: Node = _ui.dialogs._ask("Smoke", "?")
	asked.must_answer = true
	_smoke._key(KEY_ESCAPE)
	await _smoke._frames(2)
	if not is_instance_valid(asked) or asked.is_queued_for_deletion():
		return "Esc closed a question that has to be answered"
	asked.close()
	await _smoke._frames(2)
	return ""

func _builds() -> String:
	_smoke._key(KEY_N, true)
	await _smoke._frames(2)
	if not is_instance_valid(_ui.dialogs.modal):
		return "Ctrl+N asked nothing"
	_ui.dialogs.modal.find_children("*", "LineEdit", true, false)[0].text = "Smoke box"
	_smoke._key(KEY_ENTER)
	await _smoke._frames(3)
	if _ui.window != "smoke_box":
		return "the new window is not shown (%s)" % _ui.window
	if not _doc.problems().is_empty():
		return "a new window has something wrong: %s" % _doc.problems()[0].message
	_ui.add_part("label")
	_ui.form.put(["text"], "Carried", true)
	_ui.form.put(["style"], "note")
	_ui.wrap_part("row")
	_ui.dialogs.rename()
	_ui.dialogs.modal.find_children("*", "LineEdit", true, false)[0].text = "top"
	_smoke._key(KEY_ENTER)
	await _smoke._frames(3)
	# Dragged from the palette to before the label.
	var chips: Array = _ui.find_children("*", "Button", true, false).filter(func(b: Button) -> bool: return b.text == "field")
	await _drag(chips[0].get_global_rect().get_center(), _on("label", 0.1), {"kind": "field"})
	if _ui.part != "field" or _ui.tree.inside("top") != ["field", "label"]:
		return "a field dropped before the label: %s (%s)" % [_ui.tree.inside("top"), _ui._status.text]
	_ui.form.put(["width"], "fill")
	_ui.dialogs.rename()
	_ui.dialogs.modal.find_children("*", "LineEdit", true, false)[0].text = "find"
	_smoke._key(KEY_ENTER)
	_ui.choose("frame")
	_ui.add_part("tabs")
	_ui.dialogs.rename()
	_ui.dialogs.modal.find_children("*", "LineEdit", true, false)[0].text = "pages"
	_smoke._key(KEY_ENTER)
	await _smoke._frames(3)
	_ui.add_part("slots")
	_ui.form.put(["search"], "find")
	_ui.dialogs.rename()
	_ui.dialogs.modal.find_children("*", "LineEdit", true, false)[0].text = "bag"
	_smoke._key(KEY_ENTER)
	await _smoke._frames(3)
	_ui.choose("page")
	_smoke._key(KEY_DELETE)
	_ui.choose("pages")
	_ui.form.put([Fields.TITLE_OF + "bag"], "Bag", true)
	_ui.refresh()
	if not _doc.problems().is_empty():
		return "it has something wrong: %s" % _doc.problems()[0].message
	var hand: RefCounted = ClassDB.instantiate("UiFiles")
	if not hand.load_with(_world.content_path(), "ui/smoke_box.toml", BY_HAND):
		return hand.last_error()
	var made: Dictionary = _doc.files().window("smoke_box")
	if made != hand.window("smoke_box"):
		return "it is not the one written by hand:\n%s" % _doc.text("ui/smoke_box.toml")
	await _smoke._shot("ui_new_window")
	while not _doc.undo().label.is_empty():
		pass
	_ui.show_window("bank")
	await _smoke._frames(2)
	return "" if _doc.dirty().is_empty() else "undoing left %s" % _doc.dirty()

func _tries() -> String:
	_smoke._key(KEY_T, true)
	await _smoke._frames(2)
	_click(_on("bank_all"))
	await _smoke._frames(1)
	var heard: String = _ui._status.text
	_smoke._key(KEY_T, true)
	await _smoke._shot("ui_try")
	if not heard.contains("deposit_all") or _ui.part == "bank_all":
		return "with Try it the button did not work (%s)" % heard
	return ""

func _changes_the_bank() -> String:
	# A button, by a click in the palette, that does what "Deposit all" does.
	_ui.choose("bank_all")
	_ui.add_part("button")
	_ui.form.put(["text"], "Put it all away", true)
	_ui.form.put(["intent"], "deposit_all")
	await _smoke._frames(2)
	if _ui.problems.is_empty() or _ui.form._notes.is_empty():
		return "the missing page is not said beside its field"
	await _smoke._shot("ui_problem")
	_ui.form.put(["worn_when_shown"], "gear")
	await _smoke._frames(2)
	if not _ui.problems.is_empty():
		return "still wrong: %s" % _ui.problems[0].message
	await _smoke._shot("ui_bank_button")
	if _ui.tree.inside("side") != ["pages", "bank_all", "button"]:
		return "the button is not under the other: %s" % [_ui.tree.inside("side")]
	# The search goes under the slots, by hand.
	await _drag(_on("search"), _on("stored", 0.5, 0.995), {"part": "search"})
	if _ui.tree.inside("store") != ["stored", "search", "picks"]:
		return "the search was dropped elsewhere: %s (%s)" % [_ui.tree.inside("store"), _ui._status.text]
	_smoke._key(KEY_Z, true)
	if _ui.tree.inside("store")[0] != "search":
		return "one undo did not take the move back"
	_smoke._key(KEY_Y, true)
	return "" if _ui.tree.inside("store")[1] == "search" else "it was not done again"

func _refuses() -> String:
	_ui.choose("search")
	_smoke._key(KEY_DELETE)
	_smoke._key(KEY_F2)
	await _smoke._frames(2)
	if not _ui.fields.nodes().has("search") or is_instance_valid(_ui.dialogs.modal):
		return "what the code needs could be deleted or renamed"
	_ui.choose("side")
	_smoke._key(KEY_DELETE)
	return "" if _ui.fields.nodes().has("side") else "what holds something the code needs could be deleted"

func _changes_the_look() -> String:
	var before: String = _doc.text(LOOKS)
	for what: String in ["color.steel", "space", "type.title", "color.amber"]:
		_ui.show_look(what)
		await _smoke._frames(2)
		if not _ui._picker.visible and _ui.form._controls.is_empty():
			return "nothing to edit %s with" % what
	if not _ui._sheet.broken.is_empty() or _ui._sheet._flow.get_child_count() != _ui.Sheet.SHOWN.size():
		return "the windows that show the look were not made: %s" % _ui._sheet.broken
	if not _ui._help.text.contains("selected"):
		return "what the file says of amber is not told"
	# Turned over many values, it is one step.
	for part_way: float in [0.2, 0.6, 1.0]:
		_ui._picker.color_changed.emit(Color("#ffbe6a").lerp(REDDER, part_way))
		await _smoke._frames(2)
	if _ui.UiTheme.AMBER != REDDER or _doc.value("theme.base").color.amber != "#ff9a5a":
		return "amber is %s, written %s" % [_ui.UiTheme.AMBER, _doc.value("theme.base").color.amber]
	await _smoke._shot("ui_look")
	_ui.show_look("type.title")
	_ui.form.put(["size"], 20)
	await _smoke._shot("ui_look_type")
	_smoke._key(KEY_Z, true)
	_smoke._key(KEY_Z, true)
	if _doc.text(LOOKS) != before or _ui.UiTheme.AMBER != Color("#ffbe6a"):
		return "undone, the look is not as it was"
	_smoke._key(KEY_Y, true)
	_ui.show_window("bank")
	await _smoke._frames(2)
	return ""

func _keeps_work() -> String:
	# What an editor that stopped here would find the next time.
	var next: Object = ClassDB.instantiate("UiDocument")
	next.open(_world.content_path())
	next.set_recovery_dir(_ui.Kit.recovery_dir(_ui.RECOVERY_DIR))
	if next.recovery().get("files", PackedStringArray()) != PackedStringArray([BANK, LOOKS]) or next.recover() != "":
		return "nothing is kept for recovery: %s" % next.recovery()
	if next.text(BANK) != _doc.text(BANK):
		return "what is recovered is not what was edited"
	# A file changed by something else is not written over.
	var path: String = _world.content_path().path_join(BANK)
	var was := FileAccess.get_file_as_string(path)
	_write(path, was + "\n# by someone else\n")
	_smoke._key(KEY_S, true)
	await _smoke._frames(2)
	if not is_instance_valid(_ui.dialogs.modal) or not FileAccess.get_file_as_string(path).ends_with("else\n"):
		return "a file changed on disk was written over"
	_ui.dialogs.modal.close()
	_write(path, was)
	await _smoke._frames(2)
	return ""

func _write(path: String, text: String) -> void:
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_string(text)
	file.close()

func _saves() -> String:
	_smoke._key(KEY_F5)
	await _smoke._frames(3)
	if _world.editing_ui():
		return "F5 did not go back to the game: %s" % _ui._status.text
	if not _doc.dirty().is_empty():
		return "not saved: %s" % _doc.dirty()
	if _ui.UiTheme.AMBER != REDDER or not FileAccess.get_file_as_string(_world.content_path().path_join(LOOKS)).contains("amber = \"#ff9a5a\""):
		return "the game's amber is as it was"
	var bank: Control = _world.bank
	if not bank.parts.has("button") or bank.parts.button.text != "Put it all away":
		return "the game's bank has no new button"
	if bank.search.get_index() < bank.grid.get_index():
		return "the game's bank has its search where it was"
	return ""
