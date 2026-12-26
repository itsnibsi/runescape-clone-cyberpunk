extends CanvasLayer
## The interface editor (developer builds): `F7` in the game, on the window under the pointer. Its parts on the left, the
## window itself in the middle, what the chosen part says on the right. `docs/design/ui-editor.md`.

const Fields := preload("res://scripts/editor/ui/ui_fields.gd")
const PartsTree := preload("res://scripts/editor/ui/ui_tree.gd")
const Stage := preload("res://scripts/editor/ui/ui_stage.gd")
const LookList := preload("res://scripts/editor/ui/ui_look_list.gd")
const Sheet := preload("res://scripts/editor/ui/ui_sheet.gd")
const Form := preload("res://scripts/editor/data/data_form.gd")
const Dialogs := preload("res://scripts/editor/ui/ui_dialogs.gd")
const Modal := preload("res://scripts/editor/panels/modal.gd")
const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const CommandPalette := preload("res://scripts/editor/panels/command_palette.gd")
const ContextMenu := preload("res://scripts/context_menu.gd")
const BuiltWindow := preload("res://scripts/ui/built_window.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const RECOVERY_DIR := "user://ui_recovery"
## What each type of part is, for the palette.
const ABOUT := {
	"row": "Holds others, side by side", "column": "Holds others, one under another", "panel": "A framed column", "scroll": "A column that scrolls when it is too high",
	"tabs": "Pages in one place, with a button for each", "label": "A line of words", "button": "Asks the server for something, or closes the window",
	"field": "A line to type in, for a search", "amount": "How many: 1, 5, 10, all", "slots": "Items of the bag, the gear, the bank or a shop",
	"list": "Rows that the game makes, such as the skills", "picture": "A small drawing",
	"line": "Words, and what the game says of them on the right", "choice": "Buttons of which one is down",
	"dropdown": "The one chosen, with the rest in a list under it", "cycle": "The one chosen; a press goes on to the next",
	"separator": "A line across", "price": "An amount of Scrip", "quantity": "How many of what is picked, up to the most there can be",
}
const LOOK := "theme.base"
## The window frames and buttons are pictures painted with these.
const PAINTED := ["steel", "highlight", "outline", "bezel_top", "bezel_mid", "bezel_bottom"]
const SIZES := [["Close up", Vector2.ZERO], ["1280 x 720", Vector2(1280, 720)], ["1600 x 900", Vector2(1600, 900)], ["1920 x 1080", Vector2(1920, 1080)]]

signal closed

var doc: Object
var content_dir: String
var window := ""
## The chosen part, or "" for the window itself.
var part := ""
## What of the look is chosen while it is edited in place of a window, or "".
var look := ""
var fields: Fields
var tree := PartsTree.new()
var stage: Stage
var form := Form.new()
var dialogs: Dialogs
var problems: Array = []
var _world: Node
var _back := PanelContainer.new()
var _windows := HBoxContainer.new()
var _trail := HBoxContainer.new()
var _heading := Label.new()
var _where := Label.new()
var _actions := HFlowContainer.new()
var _code_note := Kit.note("* The game's code asks for it by name.")
var _help := Label.new()
var _status := Label.new()
var _problem_list := Tree.new()
var _menu: PanelContainer = ContextMenu.new()
var _try := Kit.toggle("Try it", "Ctrl+T   Let the window take the mouse. Nothing is sent")
var _undo: Button
var _redo: Button
var _save: Button
var _last_state := ""
var _worn := ""  # the look last put on, as written
var _parts_side := VBoxContainer.new()
var _looks := LookList.new()
var _sheet: Sheet
var _picker := ColorPicker.new()
var _sizes := HBoxContainer.new()
var _which := Kit.toggle("This window only", "The window that was being edited, in place of one of each kind")

func _init(world: Node, content: String) -> void:
	_world = world
	content_dir = content
	layer = 55
	visible = false

## False, with the reason printed, if the files cannot be opened.
func open_content() -> bool:
	doc = ClassDB.instantiate("UiDocument")
	if doc == null:
		push_error("interface editor: the client extension has no UiDocument; build it (`studio build`)")
		return false
	var error: String = doc.open(content_dir)
	if not error.is_empty():
		push_error("interface editor: %s" % error)
		return false
	fields = Fields.new(doc, content_dir)
	_build()
	dialogs = Dialogs.new(self)
	add_child(dialogs)
	doc.set_recovery_dir(Kit.recovery_dir(RECOVERY_DIR))
	return true

# ---- the screen ----

func _build() -> void:
	_back.theme = Kit.theme()
	_back.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(_back)
	var ground := StyleBoxFlat.new()
	ground.bg_color = UiTheme.BEZEL_BOTTOM
	ground.set_content_margin_all(UiTheme.GAP)
	_back.add_theme_stylebox_override(&"panel", ground)
	var column := _column(_back, UiTheme.GAP)
	column.add_child(_top_bar())
	var split := HBoxContainer.new()
	split.size_flags_vertical = Control.SIZE_EXPAND_FILL
	split.add_theme_constant_override(&"separation", UiTheme.GAP)
	column.add_child(split)
	_build_left(split)
	_build_middle(split)
	_build_right(split)
	_status.theme_type_variation = &"Note"
	_status.clip_text = true
	column.add_child(_status)
	add_child(_menu)
	_menu.chosen.connect(func(entry: Dictionary) -> void:
		if entry.has("run"):
			entry.run.call())

func _column(into: Control, apart: int) -> VBoxContainer:
	var column := VBoxContainer.new()
	column.add_theme_constant_override(&"separation", apart)
	into.add_child(column)
	return column

func _panel(split: Control, width: int) -> VBoxContainer:
	var panel := PanelContainer.new()
	if width > 0:
		panel.custom_minimum_size.x = width
	else:
		panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	split.add_child(panel)
	return _column(panel, UiTheme.GAP)

func _top_bar() -> Control:
	var bar := HBoxContainer.new()
	bar.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	_windows.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	bar.add_child(_windows)
	bar.add_child(Kit.chip("New window", func() -> void: dialogs.create(), "Ctrl+N"))
	var gap := Control.new()
	gap.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bar.add_child(gap)
	_undo = Kit.chip("Undo", undo)
	_redo = Kit.chip("Redo", redo)
	_save = Kit.chip("Save", save)
	for button: Button in [_undo, _redo, _save, Kit.chip("Play", play, "F5   Save, and be back in the game"), Kit.chip("Close", close, "Esc")]:
		bar.add_child(button)
	return bar

func _build_left(split: Control) -> void:
	var column := _panel(split, 270)
	tree.picked.connect(choose)
	tree.dropped.connect(drop)
	tree.asked.connect(ask_about)
	_parts_side.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_parts_side.add_theme_constant_override(&"separation", UiTheme.GAP)
	_looks.picked.connect(show_look)
	column.add_child(_looks)
	column.add_child(_parts_side)
	column = _parts_side
	column.add_child(tree)
	_code_note.add_theme_color_override(&"font_color", UiTheme.DIM)
	column.add_child(_code_note)
	var title := Label.new()
	title.text = "Add a part"
	title.theme_type_variation = &"Title"
	column.add_child(title)
	column.add_child(Kit.note("Click, or drag it to its place."))
	var palette := HFlowContainer.new()
	palette.add_theme_constant_override(&"h_separation", UiTheme.TIGHT)
	palette.add_theme_constant_override(&"v_separation", UiTheme.TIGHT)
	column.add_child(palette)
	for type: String in doc.node_types():
		var add := Kit.chip(type, add_part.bind(type), ABOUT.get(type, ""))
		add.set_drag_forwarding(func(_at: Vector2) -> Variant: return PartsTree.carry(add, {"kind": type}, type), Callable(), Callable())
		palette.add_child(add)

func _build_middle(split: Control) -> void:
	var column := _panel(split, 0)
	_trail.add_theme_constant_override(&"separation", 2)
	column.add_child(_trail)
	stage = Stage.new(_world._library, tree)
	stage.picked.connect(choose)
	stage.dropped.connect(drop)
	stage.asked.connect(ask_about)
	stage.said.connect(say)
	column.add_child(stage)
	_sheet = Sheet.new(_world._library)
	column.add_child(_sheet)
	var foot := HBoxContainer.new()
	foot.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	column.add_child(foot)
	_try.toggled.connect(func(on: bool) -> void: stage.trying = on)
	foot.add_child(_try)
	_which.toggled.connect(func(_on: bool) -> void: _show_middle())
	foot.add_child(_which)
	var gap := Control.new()
	gap.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	foot.add_child(gap)
	_sizes.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	foot.add_child(_sizes)
	var group := ButtonGroup.new()
	for size: Array in SIZES:
		var pick := Kit.toggle(size[0], "The window by itself, at its own size" if size[1] == Vector2.ZERO else "Where it stands on a screen of this size")
		pick.button_group = group
		pick.set_pressed_no_signal(size[1] == Vector2.ZERO)
		pick.pressed.connect(func() -> void: stage.screen = size[1])
		_sizes.add_child(pick)

func _build_right(split: Control) -> void:
	var column := _panel(split, 380)
	var head := HBoxContainer.new()
	head.add_theme_constant_override(&"separation", UiTheme.GAP)
	column.add_child(head)
	_heading.theme_type_variation = &"Title"
	head.add_child(_heading)
	_where.theme_type_variation = &"Note"
	_where.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_where.clip_text = true
	head.add_child(_where)
	_actions.add_theme_constant_override(&"h_separation", UiTheme.TIGHT)
	_actions.add_theme_constant_override(&"v_separation", UiTheme.TIGHT)
	column.add_child(_actions)
	form.host = {"doc": fields, "schema": fields, "say": say}
	form.size_flags_vertical = Control.SIZE_EXPAND_FILL
	form.help.connect(func(text: String) -> void: _help.text = text)
	_picker.can_add_swatches = false
	_picker.color_modes_visible = false
	_picker.presets_visible = false
	_picker.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_picker.color_changed.connect(func(to: Color) -> void:
		var error: String = doc.set_value(LOOK, Array(look.split(".")), "#" + to.to_html(to.a < 1.0), true)
		if not error.is_empty():
			say(error, true))
	column.add_child(_picker)
	column.add_child(form)
	_help.theme_type_variation = &"Note"
	_help.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_help.max_lines_visible = 2
	_help.custom_minimum_size.y = 34
	column.add_child(_help)
	_problem_list.hide_root = true
	_problem_list.focus_mode = Control.FOCUS_NONE
	_problem_list.custom_minimum_size.y = 110
	_problem_list.item_selected.connect(func() -> void:
		show_problem.call_deferred(problems[_problem_list.get_selected().get_metadata(0)]))
	column.add_child(_problem_list)

# ---- opening and closing ----

func enter(at := "") -> void:
	if visible:
		return
	visible = true
	Modal.open_count += 1
	doc.refresh()
	if not at.is_empty() and at != window:
		part = ""
	var known := _known()
	window = at if at in known else (window if window in known else known[0])
	refresh()
	dialogs.offer_recovery()

func close() -> void:
	if not visible:
		return
	_commit()
	dialogs.guard(_leave)

func _leave() -> void:
	visible = false
	_sheet.empty()
	if _worn != "" and doc.file_of(LOOK) in doc.dirty():  # kept for later: the game goes on in the look on disk
		say(UiTheme.reload() + BuiltWindow.reload_all(get_tree()), true)
		_worn = ""
	_menu.close()
	Modal.open_count -= 1
	closed.emit()

func play() -> void:
	save(_leave)

func _notification(what: int) -> void:
	# Another program may have changed the files meanwhile.
	if what == NOTIFICATION_APPLICATION_FOCUS_IN and visible and doc != null and not doc.refresh().is_empty():
		refresh()
		say("Read again what changed on disk.")

# ---- what is shown ----

func _known() -> Array:
	return Array(doc.owners()).filter(func(o: String) -> bool: return o.begins_with("window.")).map(func(o: String) -> String:
		return o.trim_prefix("window."))

## Edit the look: a colour, the spaces or a kind of type.
func show_look(what: String) -> void:
	say("")
	_commit()
	var fresh := look.is_empty()
	look = what
	refresh()
	if fresh:
		_which.set_pressed_no_signal(false)
		_show_middle()

func _show_middle() -> void:
	_sheet.visible = not look.is_empty() and not _which.button_pressed
	stage.visible = not _sheet.visible
	_which.visible = not look.is_empty()
	_sizes.visible = stage.visible
	_try.visible = stage.visible
	if _sheet.visible:
		_sheet.remake()

## Put the look on, as it is edited.
func _wear() -> void:
	var now := JSON.stringify(doc.value(LOOK))
	var files: RefCounted = doc.files()
	if now == _worn or files == null:
		return
	if _worn != "" or doc.file_of(LOOK) in doc.dirty():
		UiTheme.use(files)
		_sheet.remake_soon()
	_worn = now

func show_window(id: String) -> void:
	say("")
	_commit()
	look = ""
	window = id
	part = ""
	refresh()

func choose(name: String) -> void:
	if name == part and look.is_empty():
		return
	say("")
	_commit()
	var from_look := not look.is_empty()
	look = ""
	part = name
	_uncover(name)
	refresh(from_look or _state() != _last_state)  # what was being typed may have changed it

## Turn to the page a part is on.
func _uncover(name: String) -> void:
	var inside := name
	while not inside.is_empty() and stage.built != null:
		var parent := tree.parent_of(inside)
		if tree.nodes.get(parent, {}).get("type", "") == "tabs" and stage.built.parts.get(parent) is BuiltWindow.Pages:
			var at: int = tree.nodes[parent].pages.find(inside)
			if at < stage.built.window.nodes.get(parent, {}).get("pages", []).size():
				stage.built.parts[parent].show_page(at)
		inside = parent

## Everything, after the document changed by more than a field; `made` unless only the choice did.
func refresh(made := true) -> void:
	if made and window not in _known():
		window = _known()[0]
		part = ""
	fields.window = window
	if not part.is_empty() and not fields.nodes().has(part):
		part = ""
	fields.part = part
	fields.look = "" if look.begins_with("color.") else look
	_parts_side.visible = look.is_empty()
	_looks.visible = not look.is_empty()
	_picker.visible = look.begins_with("color.")
	form.visible = not _picker.visible
	if look.is_empty() and _which.visible or not look.is_empty() and not _which.visible:
		_show_middle()
	_wear()
	_show_windows()
	problems = doc.problems()
	_show_tree()
	if made:
		stage.show_window(window, doc.files(), problems.size())
	stage.chosen = part
	_show_trail()
	_show_head()
	if _picker.visible:
		_picker.color = Color.from_string(fields.theme().get("color", {}).get(look.get_slice(".", 1), ""), Color.MAGENTA)
	else:
		form.show_key(fields.key())
	_show_problems()
	_last_state = _state()

## While a field is typed in: all but the form, which has the caret.
func _follow() -> void:
	_wear()
	problems = doc.problems()
	_show_windows()
	_show_tree()
	stage.show_window(window, doc.files(), problems.size())
	_show_head()
	_show_problems()

func _state() -> String:
	return doc.undo_label() + str(hash(doc.text(doc.file_of("window." + window if look.is_empty() else LOOK))))

func _process(_delta: float) -> void:
	if visible and _state() != _last_state:
		_last_state = _state()
		_follow()

func _show_windows() -> void:
	Kit.clear(_windows)
	var dirty: PackedStringArray = doc.dirty()
	for id: String in _known():
		var tab := Kit.toggle(("• " if doc.file_of("window." + id) in dirty else "") + id.replace("_", " ").capitalize(), doc.file_of("window." + id))
		tab.set_pressed_no_signal(id == window and look.is_empty())
		tab.pressed.connect(show_window.bind(id))
		_windows.add_child(tab)
	var all := Kit.toggle(("• " if doc.file_of(LOOK) in dirty else "") + "The look", "The colours, spaces and type of every window")
	all.set_pressed_no_signal(not look.is_empty())
	all.pressed.connect(func() -> void: show_look(look if not look.is_empty() else "color.amber"))
	_windows.add_child(VSeparator.new())
	_windows.add_child(all)
	_windows.add_child(VSeparator.new())

func _show_tree() -> void:
	_code_note.visible = not needs().is_empty()
	if not look.is_empty():
		_looks.fill(fields.theme(), look, problems.map(func(p: Dictionary) -> String: return p.key))
		return
	var wrong := problems.filter(func(p: Dictionary) -> bool: return Fields.part_of(p)[0] == window).map(func(p: Dictionary) -> String: return Fields.part_of(p)[1])
	tree.fill(window, doc.value("window." + window), part, needs(), wrong)

## The way down to the chosen part, each step to be clicked.
func _show_trail() -> void:
	Kit.clear(_trail)
	_trail.visible = look.is_empty()
	var steps: Array = []
	var name := part
	while not name.is_empty() and name not in steps:
		steps.push_front(name)
		name = tree.parent_of(name)
	for step: String in [""] + steps:
		if step != "":
			_trail.add_child(Kit.note("›"))
			_trail.get_child(-1).autowrap_mode = TextServer.AUTOWRAP_OFF
		var pick := Kit.toggle(window if step.is_empty() else step)
		pick.set_pressed_no_signal(step == part)
		pick.pressed.connect(func() -> void:
			choose(step)
			_show_trail())
		_trail.add_child(pick)

func _show_head() -> void:
	if look.is_empty():
		_heading.text = window.capitalize() if part.is_empty() else part
		_where.text = "%s     %s" % ["the window" if part.is_empty() else fields.type_of(part), doc.file_of("window." + window)]
	else:
		_heading.text = look.get_slice(".", 1) if look.contains(".") else "Spaces"
		_where.text = "%s     %s" % [{"color": "a colour", "type": "a kind of type"}.get(look.get_slice(".", 0), ""), doc.file_of(LOOK)]
		_help.text = _about_look()
	for step: Array in [[_undo, doc.undo_label(), "Ctrl+Z"], [_redo, doc.redo_label(), "Ctrl+Y"]]:
		step[0].disabled = step[1].is_empty()
		step[0].tooltip_text = "%s   %s" % [step[2], step[1]]
	var dirty: PackedStringArray = doc.dirty()
	_save.disabled = dirty.is_empty()
	_save.text = "Save" if dirty.is_empty() else "Save (%d)" % dirty.size()
	_save.tooltip_text = "Ctrl+S   " + ", ".join(dirty)
	Kit.clear(_actions)
	for action: Array in _part_actions(part):
		var chip := Kit.chip(action[0], action[1], action[2])
		chip.disabled = not action[3].is_empty()
		if chip.disabled:
			chip.tooltip_text = action[3]
		_actions.add_child(chip)

## `[words, call, tip, why not]` of everything that can be done with a part.
func _part_actions(name: String) -> Array:
	if name.is_empty() or not look.is_empty():
		return []
	var top: bool = name == doc.value("window." + window).get("root", "")
	var held := "It holds the whole window" if top else ""
	var here: Array = tree.under(name).filter(func(n: String) -> bool: return needs().has(n))
	var kept := "" if here.is_empty() else "The game's code asks for %s by name" % ", ".join(here)
	return [
		["Duplicate", duplicate_part, "Ctrl+D   With all in it", held],
		["Rename", dialogs.rename, "F2   Wherever this window names it", "The game's code asks for it by this name" if needs().has(name) else ""],
		["Delete", delete_part, "Del   With all in it", held if not held.is_empty() else kept],
		["In a row", wrap_part.bind("row"), "Put a row around it, to have something beside it", ""],
		["In a column", wrap_part.bind("column"), "Put a column around it, to have something over or under it", ""],
		["In a panel", wrap_part.bind("panel"), "Put a frame around it", ""],
	]

## What the file says over the chosen colour, and what else has to be done.
func _about_look() -> String:
	if not look.begins_with("color."):
		return ""
	var name := look.get_slice(".", 1)
	var said := PackedStringArray()
	var lines: PackedStringArray = doc.text(doc.file_of(LOOK)).split("\n")
	for i: int in lines.size():
		if lines[i].begins_with(name + " = \"#"):
			while i > 0 and lines[i - 1].begins_with("# "):
				i -= 1
				said.insert(0, lines[i].trim_prefix("# "))
			break
	if name in PAINTED:
		said.append("The frames and buttons are pictures painted with it: run client/tools/make_ui_textures.gd after saving.")
	return " ".join(said)

## The right-click menu of a part, in the tree or in the window.
func ask_about(name: String, at: Vector2) -> void:
	choose(name)
	var entries: Array = []
	for action: Array in _part_actions(name):
		if action[3].is_empty():
			entries.append({"kind": "panel", "verb": action[0], "target": {"kind": "item", "name": name, "examine": "", "level": 0}, "run": action[1]})
	if not entries.is_empty():
		_menu.open(at, entries + [{"kind": "cancel"}])

func _show_problems() -> void:
	form.show_problems(fields.problems_here(problems))
	_problem_list.visible = not problems.is_empty()
	_problem_list.clear()
	var root := _problem_list.create_item()
	for i: int in problems.size():
		var row := _problem_list.create_item(root)
		row.set_autowrap_mode(0, TextServer.AUTOWRAP_WORD_SMART)
		row.set_text(0, "%s: %s" % [problems[i].key.trim_prefix("window.").replace(".node.", ": "), problems[i].message])
		row.set_tooltip_text(0, "%s:%d" % [problems[i].file, problems[i].line])
		row.set_custom_color(0, UiTheme.WORSE)
		row.set_metadata(0, i)

## The names the game's code asks this window for.
func needs() -> Dictionary:
	for one: BuiltWindow in get_tree().get_nodes_in_group(BuiltWindow.GROUP):
		if one.id() == window:
			return one.needs
	return {}

func say(text: String, bad := false) -> void:
	_status.text = text
	_status.add_theme_color_override(&"font_color", UiTheme.WORSE if bad else UiTheme.TEXT)

# ---- building ----

## A new part in the chosen one if that holds others, else right after it.
func add_part(type: String) -> void:
	_commit()
	var into: String = part if not part.is_empty() else doc.value("window." + window).get("root", "")
	var at := tree.inside(into).size()
	if not tree.is_open(into):
		at = tree.inside(tree.parent_of(into)).find(into) + 1
		into = tree.parent_of(into)
	_made(doc.add_part(window, type, into, at))

func drop(carried: Dictionary, parent: String, at: int) -> void:
	_commit()
	if carried.has("kind"):
		_made(doc.add_part(window, carried.kind, parent, at))
		return
	_made({"error": doc.move_part(window, carried.part, parent, at), "name": carried.part})

func duplicate_part() -> void:
	_commit()
	_made(doc.duplicate_part(window, part))

func wrap_part(type: String) -> void:
	_commit()
	_made(doc.wrap_part(window, part, type))

func delete_part() -> void:
	if not look.is_empty():
		return
	for action: Array in _part_actions(part):
		if action[0] == "Delete" and not action[3].is_empty():
			say(action[3], true)
			return
	if part.is_empty():
		return
	_commit()
	var parent := tree.parent_of(part)
	var was := part
	var error: String = doc.remove_part(window, part)
	if not error.is_empty():
		say(error, true)
		return
	part = parent
	refresh()
	say("%s is gone. Ctrl+Z brings it back." % was)

## Move the chosen part among those beside it.
func nudge(by: int) -> void:
	var parent := tree.parent_of(part)
	if parent.is_empty():
		return
	var beside := tree.inside(parent)
	var at := beside.find(part) + by
	if at >= 0 and at < beside.size():
		drop({"part": part}, parent, at + (1 if by > 0 else 0))

func _made(done: Dictionary) -> void:
	if not done.error.is_empty():
		say(done.error, true)
		return
	part = done.name
	refresh()
	_uncover(part)
	say(doc.undo_label() + ".")

# ---- what `document_dialogs.gd` asks ----

func changed() -> PackedStringArray:
	return doc.dirty()

func can_show(problem: Dictionary) -> bool:
	return problem.key.begins_with(LOOK) or Fields.part_of(problem)[0] in _known()

func show_problem(problem: Dictionary) -> void:
	if problem.key.begins_with(LOOK):
		var steps: PackedStringArray = problem.key.split(".")
		if steps.size() > 3 and steps[2] in ["color", "space", "type"]:
			show_look("space" if steps[2] == "space" else "%s.%s" % [steps[2], steps[3]])
		return
	if not can_show(problem):
		return
	_commit()
	look = ""
	var at := Fields.part_of(problem)
	window = at[0]
	part = at[1]
	refresh()
	_uncover(part)

func taken_from_disk() -> void:
	refresh()

## Written: the game takes it up at once.
func saved(_changed: PackedStringArray, _report: Dictionary) -> void:
	if _world.ui_watch == null:
		return
	var wrong: String = _world.ui_watch.take()
	if wrong.is_empty():
		say(_status.text + " The game has it.")
	else:
		say("%s The game stays as it was: %s" % [_status.text, wrong], true)

# ---- undo and saving ----

func _typing() -> Control:
	var held := get_viewport().gui_get_focus_owner() if is_inside_tree() else null
	return held if held != null and is_ancestor_of(held) else null

## Take what is typed but not entered.
func _commit() -> void:
	if _typing() != null:
		_typing().release_focus()

func undo() -> void:
	_commit()
	_step(doc.undo(), "Undid")

func redo() -> void:
	_commit()
	_step(doc.redo(), "Did again")

func _step(done: Dictionary, what: String) -> void:
	if not done.error.is_empty():
		say(done.error, true)
	elif not done.label.is_empty():
		refresh()
		say("%s: %s" % [what, done.label])

func save(then := Callable()) -> void:
	_commit()
	dialogs.save(then)

# ---- keys ----

func _input(event: InputEvent) -> void:
	if not visible or Modal.open_count > 1:
		return
	var pressed := event as InputEventKey
	if pressed == null or not pressed.pressed:
		return
	var in_text := _typing() is LineEdit
	var done := true
	match [pressed.keycode, pressed.ctrl_pressed, pressed.alt_pressed]:
		[KEY_S, true, false]:
			save()
		[KEY_F5, false, false]:
			play()
		[KEY_Z, true, false]:
			redo() if pressed.shift_pressed else undo()
		[KEY_Y, true, false]:
			redo()
		[KEY_N, true, false]:
			dialogs.create()
		[KEY_T, true, false]:
			_try.button_pressed = not _try.button_pressed
		[KEY_P, true, false]:
			CommandPalette.open(self, [_find])
		[KEY_D, true, false]:
			if not part.is_empty() and look.is_empty():
				duplicate_part()
		[KEY_F2, false, false]:
			if look.is_empty():
				dialogs.rename()
		[KEY_ESCAPE, false, false]:
			if _menu.visible:
				_menu.close()
			elif in_text:
				_commit()
			else:
				close()
		[KEY_F7, false, false]:
			close()
		[KEY_DELETE, false, false] when not in_text:
			delete_part()
		[KEY_UP, false, true], [KEY_DOWN, false, true]:
			if look.is_empty():
				nudge(-1 if pressed.keycode == KEY_UP else 1)
		[KEY_UP, false, false], [KEY_DOWN, false, false] when not in_text:
			var by := -1 if pressed.keycode == KEY_UP else 1
			if look.is_empty():
				choose(tree.beside(part, by))
			else:
				show_look(_looks.beside(look, by))
		_:
			done = false
	if done:
		get_viewport().set_input_as_handled()

func _unhandled_input(event: InputEvent) -> void:
	if visible and event is InputEventKey:
		get_viewport().set_input_as_handled()

func _find(query: String) -> Array:
	var out: Array = []
	for id: String in doc.window_names():
		var score := CommandPalette.score(query, id, "window")
		if score >= 0:
			out.append({"text": id, "note": "window", "score": score, "run": show_window.bind(id)})
	var look_note := "look"
	var look_score := CommandPalette.score(query, "The look", look_note)
	if look_score >= 0:
		out.append({"text": "The look", "note": look_note, "score": look_score, "run": show_look.bind("color.amber")})
	if window.is_empty():
		return out
	for name: String in _part_names(doc.window(window).get("parts", [])):
		var score := CommandPalette.score(query, name, window)
		if score >= 0:
			out.append({"text": name, "note": window + " part", "score": score + 1, "run": choose.bind(name)})
	return out

func _part_names(parts: Array) -> Array:
	var out: Array = []
	for one: Variant in parts:
		var entry: Dictionary = one
		var name := str(entry.get("name", ""))
		if not name.is_empty():
			out.append(name)
		out.append_array(_part_names(entry.get("parts", [])))
	return out
