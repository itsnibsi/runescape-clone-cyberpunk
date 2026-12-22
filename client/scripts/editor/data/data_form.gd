extends ScrollContainer
## The fields of one definition, made from the schema. Every change goes straight to the document as an undo step;
## typing in one field is one step. What is not written is shown with what it then is, and fields that are whole
## sections or lists are offered as buttons until they are used.

## A help line for what the pointer or the caret is on.
signal help(text: String)
## The author wants to see another definition.
signal follow(key: String)

const Schema := preload("res://scripts/editor/data/data_schema.gd")
const Stepper := preload("res://scripts/editor/panels/stepper.gd")
const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const NAME_WIDTH := 132
const CELL := 280
const NUMBER := 150

## `{doc, schema, names: Callable(key) -> String, pick: Callable(kind, chosen, then), pick_model: Callable(chosen, then),
## slots: Callable(container) -> Array, here: Callable() -> Array, say: Callable(text, bad)}`
var host: Dictionary
var key := ""
var _column := VBoxContainer.new()
var _building := false
var _rebuild_due := false
## path as text -> the control to give the caret after a rebuild
var _controls := {}
var _focus_next := ""
## path as text -> the line the field is on
var _rows := {}
var _problems: Array = []
var _notes: Array = []

func _init() -> void:
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	follow_focus = true
	_column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_column.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	add_child(_column)
	resized.connect(func() -> void:
		if not key.is_empty():
			rebuild_soon())

func show_key(which: String) -> void:
	if which != key:
		scroll_vertical = 0
		help.emit("")
	key = which
	rebuild()

func rebuild_soon() -> void:
	if not _rebuild_due:
		_rebuild_due = true
		rebuild.call_deferred()

func rebuild() -> void:
	_rebuild_due = false
	_building = true
	var held := _focus_next
	_focus_next = ""
	Kit.clear(_column)
	_controls.clear()
	_rows.clear()
	_notes.clear()  # gone with their rows
	if not key.is_empty() and host.doc.has(key):
		_table(_column, host.schema.kind(key.get_slice(".", 0)), host.doc.value(key), [])
	_show_problems()
	_building = false
	if _controls.has(held):
		_controls[held].grab_focus.call_deferred()

## Give the caret to the field at `path`.
func focus_field(path: Array) -> void:
	if _controls.has(str(path)):
		_controls[str(path)].grab_focus()

## What is wrong, under the field it is about: `[{path, message}]`. What no field shown here is for comes first.
func show_problems(of: Array) -> void:
	_problems = of
	_show_problems()

func _show_problems() -> void:
	for note: Label in _notes:
		note.get_parent().remove_child(note)
		note.queue_free()
	_notes.clear()
	for problem: Dictionary in _problems:
		var path: Array = problem.path
		while not path.is_empty() and not _rows.has(str(path)):
			path = path.slice(0, -1)
		var note := Kit.note(problem.message)
		note.add_theme_color_override(&"font_color", UiTheme.WORSE)
		var row: Control = _rows.get(str(path))
		var into: Node = _column if row == null else row.get_parent()
		into.add_child(note)
		into.move_child(note, 0 if row == null else row.get_index() + 1)
		_notes.append(note)

# ---- changes ----

func put(path: Array, value: Variant, typing := false) -> void:
	if _building:
		return
	_told(host.doc.set_value(key, path, value, typing))
	if not typing:
		rebuild_soon()

func drop(path: Array) -> void:
	_told(host.doc.clear(key, path))
	rebuild_soon()

func _insert(path: Array, at: int, value: Variant) -> void:
	# Lists of a quest are written with a header for each element, as the shipped ones are.
	var headed: bool = value is Dictionary and key.begins_with("quest.") and path.size() == 1
	if _told(host.doc.insert(key, path, at, value, headed)):
		_focus_next = str(path + [at])
	rebuild_soon()

func _told(error: String) -> bool:
	if not error.is_empty():
		host.say.call(error, true)
	return error.is_empty()

# ---- sections ----

func _table(parent: Control, spec: Dictionary, value: Dictionary, path: Array) -> void:
	var small: GridContainer = null
	var unused: Array = []
	var fields: Dictionary = spec.fields.duplicate()
	for name: String in value:
		if not fields.has(name):
			fields[name] = Schema.like(value[name])
	for name: String in fields:
		var of: Dictionary = fields[name]
		var has := value.has(name)
		var needed: bool = name in spec.required
		if name == "data" and path.is_empty() and name not in spec.required:
			continue
		if not has and not needed and (of.type in ["table", "list", "map", "any"] or of.optional):
			unused.append(name)
			continue
		var now: Variant = value[name] if has else of.get("default", "" if of.type in ["text", "enum"] else Schema.fresh(of))
		if Schema.is_small(of):
			if small == null:
				small = GridContainer.new()
				small.columns = maxi(1, int((size.x - 40 - path.size() * 12) / CELL))
				small.add_theme_constant_override(&"h_separation", UiTheme.PAD)
				small.add_theme_constant_override(&"v_separation", UiTheme.TIGHT)
				parent.add_child(small)
			var cell := _row(small, name, of, path + [name], has and not needed, not has)
			cell.custom_minimum_size.x = CELL - UiTheme.PAD
			_control(cell, of, now, path + [name], has)
		else:
			small = null
			_field(parent, name, of, now, path + [name], has, needed)
	if not unused.is_empty():
		_offer(parent, fields, unused, path)
	if path.is_empty() and fields.has("data"):
		_free(parent, fields["data"], value.get("data", {}), ["data"], value.has("data"))
	elif spec.get("open", false) and not path.is_empty():
		_offer_free(parent, path)

## A field on a line of its own, or a section.
func _field(parent: Control, name: String, of: Dictionary, now: Variant, path: Array, has: bool, needed: bool) -> void:
	match of.type:
		"table":
			var body := _section(parent, name, of, path, not needed)
			_table(body, of, now, path)
		"list":
			if of.items.type == "int":
				_control(_row(parent, name, of, path, has and not needed, not has), of, now, path, has)
			else:
				_list(_section(parent, name, of, path, has and not needed), of, now, path)
		"map":
			_map(_section(parent, name, of, path, has and not needed), of, now, path)
		_:
			_control(_row(parent, name, of, path, has and not needed, not has), of, now, path, has)

## `data`: the fields the engine reads as any others, and what only scripts read.
func _free(parent: Control, of: Dictionary, now: Dictionary, path: Array, has: bool) -> void:
	if not has and of.type == "table" and not of.fields.is_empty():
		_offer(parent, of.fields, of.fields.keys(), path)
		_offer_free(parent, path)
		return
	if of.type == "map":
		of = {"type": "table", "fields": {}, "required": [], "open": true, "about": of.about, "optional": false}
	if not has:
		_offer_free(parent, path)
		return
	_table(_section(parent, "data", of, path, not key.begins_with("recipe.")), of, now, path)

func _offer(parent: Control, fields: Dictionary, names: Array, path: Array) -> void:
	var flow := HFlowContainer.new()
	flow.add_theme_constant_override(&"h_separation", UiTheme.TIGHT)
	flow.add_theme_constant_override(&"v_separation", UiTheme.TIGHT)
	parent.add_child(flow)
	for name: String in names:
		var of: Dictionary = fields[name]
		var add := Kit.chip("+ " + pretty(name), func() -> void:
			_start(of, func(value: Variant) -> void:
				_focus_next = str(path + [name])
				put(path + [name], value)), of.about)
		_helps(add, name, of)
		flow.add_child(add)

## What only a script reads can have any name.
func _offer_free(parent: Control, path: Array) -> void:
	var add := Kit.chip("+ field for scripts", func() -> void:
		host.script_field.call(func(name: String, value: Variant) -> void:
			_focus_next = str(path + [name])
			put(path + [name], value)), "A value that only scripts read")
	add.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	parent.add_child(add)

## Ask for the thing a new value is about, if it is about one, then make it.
func _start(of: Dictionary, then: Callable) -> void:
	if of.has("names"):
		host.pick.call(of.names, "", then)
		return
	if of.get("file", "") == "model":
		host.pick_model.call("", then)
		return
	if of.type == "table" and not of.required.is_empty() and of.fields[of.required[0]].has("names"):
		var first: String = of.required[0]
		host.pick.call(of.fields[first].names, "", func(chosen: String) -> void:
			var made: Dictionary = Schema.fresh(of)
			made[first] = chosen
			then.call(made))
		return
	then.call(Schema.fresh(of))

# ---- lists ----

func _list(parent: Control, of: Dictionary, now: Array, path: Array) -> void:
	for i: int in now.size():
		var here := path + [i]
		var line := HBoxContainer.new()
		line.add_theme_constant_override(&"separation", UiTheme.TIGHT)
		parent.add_child(line)
		_rows[str(here)] = line
		var tall: bool = of.items.type == "table" and not _fits_a_line(of.items)
		if tall:
			var card := PanelContainer.new()
			card.theme_type_variation = &"Card"
			card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			line.add_child(card)
			var body := VBoxContainer.new()
			body.add_theme_constant_override(&"separation", UiTheme.TIGHT)
			card.add_child(body)
			_table(body, of.items, now[i], here)
		elif of.items.type == "table":
			_table_line(line, of.items, now[i], here)
		else:
			_control(line, of.items, now[i], here, true)
		_list_buttons(line, path, i, now.size())
	var add := Kit.chip("+ " + _one_of(str(path[-1])), func() -> void:
		_start(of.items, func(value: Variant) -> void: _insert(path, now.size(), value)))
	add.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	parent.add_child(add)

func _list_buttons(line: Control, path: Array, i: int, count: int) -> void:
	var gap := VBoxContainer.new()
	var row := HBoxContainer.new()
	row.add_theme_constant_override(&"separation", 2)
	gap.add_child(row)
	line.add_child(gap)
	var up := Kit.chip("▲", func() -> void: _shift(path, i, i - 1), "Move up")
	up.disabled = i == 0
	var down := Kit.chip("▼", func() -> void: _shift(path, i, i + 1), "Move down")
	down.disabled = i == count - 1
	for button: Button in [up, down, Kit.chip("×", func() -> void: drop(path + [i]), "Take it out")]:
		button.custom_minimum_size.x = 24
		row.add_child(button)

func _shift(path: Array, from: int, to: int) -> void:
	_told(host.doc.shift(key, path, from, to))
	rebuild_soon()

## Few enough fields, all short: a shop's stock, a drop.
static func _fits_a_line(of: Dictionary) -> bool:
	if of.fields.size() > 4:
		return false
	for name: String in of.fields:
		var field: Dictionary = of.fields[name]
		if not Schema.is_small(field) and not field.has("names"):
			return false
	return true

func _table_line(line: Control, of: Dictionary, now: Dictionary, path: Array) -> void:
	for name: String in of.fields:
		var field: Dictionary = of.fields[name]
		if not field.has("names"):
			var label := Label.new()
			label.text = pretty(name)
			label.theme_type_variation = &"Note"
			line.add_child(label)
		_control(line, field, now.get(name, field.get("default")), path + [name], now.has(name))

func _map(parent: Control, of: Dictionary, now: Dictionary, path: Array) -> void:
	for name: String in now:
		var line := HBoxContainer.new()
		line.add_theme_constant_override(&"separation", UiTheme.TIGHT)
		parent.add_child(line)
		if of.has("keys"):
			_reference(line, of.keys, name, func(chosen: String) -> void: _rename_entry(now, path, name, chosen))
		else:
			var label := LineEdit.new()
			label.text = name
			label.custom_minimum_size.x = 200
			var commit := func() -> void: _rename_entry(now, path, name, label.text.strip_edges())
			label.text_submitted.connect(func(_t: String) -> void: commit.call())
			label.focus_exited.connect(commit)
			line.add_child(label)
		_control(line, of.items, now[name], path + [name], true)
		var out := Kit.chip("×", func() -> void: drop(path + [name]), "Take it out")
		out.custom_minimum_size.x = 24
		line.add_child(out)
	var add := Kit.chip("+ " + _one_of(str(path[-1])), func() -> void:
		if of.has("keys"):
			host.pick.call(of.keys, "", func(chosen: String) -> void:
				if now.has(chosen):
					host.say.call("%s is there already." % chosen, true)
				else:
					put(path + [chosen], Schema.fresh(of.items)))
			return
		var number := now.size()
		while now.has("name_%d" % number):
			number += 1
		put(path + ["name_%d" % number], now.values().max() + 1 if of.items.type == "int" and not now.is_empty() else Schema.fresh(of.items)))
	add.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	parent.add_child(add)

func _rename_entry(now: Dictionary, path: Array, from: String, to: String) -> void:
	if to == from or to.is_empty() or _building or not is_inside_tree():
		return
	if now.has(to):
		host.say.call("%s is there already." % to, true)
		rebuild_soon()
		return
	var fresh := {}
	for name: String in now:
		fresh[to if name == from else name] = now[name]
	put(path, fresh)

# ---- lines ----

func _section(parent: Control, name: String, of: Dictionary, path: Array, may_clear: bool) -> VBoxContainer:
	var head := HBoxContainer.new()
	parent.add_child(head)
	_rows[str(path)] = head
	var label := Label.new()
	label.text = pretty(name)
	label.add_theme_font_override(&"font", UiTheme.FONT_HEADER)
	label.add_theme_font_size_override(&"font_size", UiTheme.FONT + 1)
	label.mouse_filter = Control.MOUSE_FILTER_STOP
	_helps(label, name, of)
	head.add_child(label)
	var line := HSeparator.new()
	line.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.add_child(line)
	if may_clear:
		var out := Kit.chip("×", func() -> void: drop(path), "Leave all of it out")
		out.custom_minimum_size.x = 24
		head.add_child(out)
	var indent := MarginContainer.new()
	indent.add_theme_constant_override(&"margin_left", 12)
	indent.add_theme_constant_override(&"margin_bottom", UiTheme.TIGHT)
	parent.add_child(indent)
	var body := VBoxContainer.new()
	body.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	indent.add_child(body)
	return body

func _row(parent: Control, name: String, of: Dictionary, path: Array, may_clear: bool, unwritten: bool) -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	parent.add_child(row)
	_rows[str(path)] = row
	var label := Label.new()
	label.text = pretty(name)
	label.custom_minimum_size.x = NAME_WIDTH
	label.clip_text = true
	label.mouse_filter = Control.MOUSE_FILTER_STOP
	label.add_theme_font_size_override(&"font_size", UiTheme.FONT_SMALL)
	label.add_theme_color_override(&"font_color", UiTheme.DIM.darkened(0.25) if unwritten else UiTheme.TEXT)
	_helps(label, name, of)
	row.add_child(label)
	if may_clear:
		label.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		label.tooltip_text = "Right-click to leave it out"
		label.gui_input.connect(func(event: InputEvent) -> void:
			if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_RIGHT:
				drop(path))
	return row

func _control(row: Control, of: Dictionary, now: Variant, path: Array, written: bool) -> void:
	var made: Control
	if of.has("names"):
		made = _reference(row, of.names, str(now), func(chosen: String) -> void: put(path, chosen))
	elif of.get("file", "") == "model":
		made = _model(row, str(now), path)
	elif of.has("slot"):
		made = _choice(host.slots.call(of.slot), str(now), path)
		row.add_child(made)
	elif of.type == "either":
		made = _either(row, of, now, path)
	elif of.has("choices"):
		made = _choice(of.choices, now, path, of.get("nothing", "usual"))
		row.add_child(made)
	elif of.type == "int":
		made = _number(now, of, path)
		row.add_child(made)
	elif of.type == "number":
		made = _fraction(now, path)
		row.add_child(made)
	elif of.type == "bool":
		made = CheckBox.new()
		made.button_pressed = now == true
		made.toggled.connect(func(on: bool) -> void: put(path, on))
		row.add_child(made)
	elif of.type == "list":
		made = _numbers(row, of, now, path)
	else:
		made = _text(str(now), of, path, written)
		row.add_child(made)
	if made != null:
		_controls[str(path)] = made.edit if made is Stepper else made
		_helps(_controls[str(path)], str(path[-1]), of)

func _text(now: String, of: Dictionary, path: Array, written: bool) -> LineEdit:
	var edit := LineEdit.new()
	edit.text = now if written else ""
	edit.placeholder_text = "" if written else ("none" if now.is_empty() else now)
	edit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	edit.tooltip_text = now
	edit.text_changed.connect(func(text: String) -> void:
		put(path, text, true)
		if not text.contains("TODO"):
			edit.remove_theme_color_override(&"font_color")
		if not written:
			written = true
			_focus_next = str(path))
	if now.contains("TODO"):
		edit.add_theme_color_override(&"font_color", UiTheme.WORSE)
		edit.select_all_on_focus = true
	return edit

## A number that need not be whole.
func _fraction(now: Variant, path: Array) -> LineEdit:
	var edit := LineEdit.new()
	edit.text = str(now)
	edit.custom_minimum_size.x = NUMBER
	var commit := func() -> void:
		if _building or not edit.is_inside_tree() or edit.text == str(now):
			return
		if edit.text.is_valid_float():
			put(path, edit.text.to_float())
		else:
			host.say.call("%s is not a number." % edit.text, true)
			edit.text = str(now)
	edit.text_submitted.connect(func(_t: String) -> void: commit.call())
	edit.focus_exited.connect(commit)
	return edit

func _number(now: Variant, of: Dictionary, path: Array) -> Control:
	var stepper: Stepper = Stepper.make("", now, func(to: Variant) -> void: put(path, to), 1, of.low, of.high)
	stepper.get_child(0).visible = false
	stepper.custom_minimum_size.x = NUMBER
	return stepper

## Whole numbers in one field, or as many steppers as there must be.
func _numbers(row: Control, of: Dictionary, now: Array, path: Array) -> Control:
	if of.least == of.most and not of.has("places") and path[0] != "places":
		var first: Control = null
		for i: int in now.size():
			var one := _number(now[i], of.items, path + [i])
			# The list has to be there for one of it to change.
			for link: Dictionary in one.changed.get_connections():
				one.changed.disconnect(link.callable)
			one.changed.connect(func(to: Variant) -> void:
				var all := now.duplicate()
				all[i] = to
				put(path, all))
			one.custom_minimum_size.x = 92
			row.add_child(one)
			if first == null:
				first = one
		return first
	var edit := LineEdit.new()
	edit.text = ", ".join(now.map(func(n: Variant) -> String: return str(n)))
	edit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var commit := func() -> void:
		if not edit.is_inside_tree() or _building:
			return
		var typed: Array = []
		for word: String in edit.text.replace(",", " ").split(" ", false):
			if not word.is_valid_int():
				host.say.call("%s is not a whole number." % word, true)
				edit.text = ", ".join(now.map(func(n: Variant) -> String: return str(n)))
				return
			typed.append(word.to_int())
		if typed != now:
			put(path, typed)
	edit.text_submitted.connect(func(_t: String) -> void: commit.call())
	edit.focus_exited.connect(commit)
	row.add_child(edit)
	if path[0] in ["places", "steps"] and of.least == 3:
		row.add_child(Kit.chip("Where I stand", func() -> void: put(path, host.here.call()), "The tile your character is on"))
	return edit

## One of the words, or a number.
func _either(row: Control, of: Dictionary, now: Variant, path: Array) -> OptionButton:
	const NUMBER_TOO := "number"
	var words: Array = of.choices + [NUMBER_TOO]
	var numeric := now is int or now is float
	var button := _choice(words, NUMBER_TOO if numeric else now, path)
	for link: Dictionary in button.item_selected.get_connections():
		button.item_selected.disconnect(link.callable)
	button.item_selected.connect(func(index: int) -> void:
		if index < of.choices.size():
			put(path, words[index])
		elif not numeric:
			_focus_next = str(path)
			put(path, of.get("start", clampi(1, of.low, of.high))))
	row.add_child(button)
	if numeric:
		var stepper := _number(now, of, path)
		row.add_child(stepper)
	return button

## `nothing` "none" is always there to choose, and leaves the field out.
func _choice(choices: Array, now: Variant, path: Array, nothing := "usual") -> OptionButton:
	var button := OptionButton.new()
	button.theme_type_variation = &"Chip"
	button.fit_to_longest_item = true
	for choice: Variant in choices:
		button.add_item(str(choice))
		if str(choice) == str(now):
			button.select(button.item_count - 1)
	var known := button.selected >= 0 and str(choices[button.selected]) == str(now)
	if nothing == "none":
		button.add_item(nothing)
		if str(now) == "":
			button.select(button.item_count - 1)
			known = true
	if not known:
		button.add_item(str(now) + " (unknown)" if str(now) != "" else nothing)
		button.select(button.item_count - 1)
	button.item_selected.connect(func(index: int) -> void:
		if index < choices.size():
			put(path, choices[index])
		elif button.get_item_text(index) == "none" and str(now) != "":
			drop(path))
	return button

## A button with the thing's name, which picks another, and one that goes to it.
func _reference(row: Control, kind: String, now: String, then: Callable) -> Button:
	var name: String = host.names.call(now) if host.doc.has(now) else ""
	var text := "%s   %s" % [name, now] if not name.is_empty() else (now if host.doc.has(now) else "%s (not there)" % now)
	var button := Kit.chip("choose" if now.is_empty() else text, func() -> void: host.pick.call(kind, now, then), "Choose another")
	button.theme_type_variation = &"Field"
	button.alignment = HORIZONTAL_ALIGNMENT_LEFT
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	button.clip_text = true
	button.custom_minimum_size.x = 180
	if not host.doc.has(now):
		button.add_theme_color_override(&"font_color", UiTheme.WORSE)
	row.add_child(button)
	if host.doc.has(now):
		var go := Kit.chip("→", func() -> void: follow.emit(now), "Go to %s" % now)
		go.custom_minimum_size.x = 24
		row.add_child(go)
	return button

func _model(row: Control, now: String, path: Array) -> Button:
	var there := ResourceLoader.exists("res://models/" + now)
	var button := Kit.chip("choose" if now.is_empty() else (now if there else "%s (no such file)" % now), func() -> void:
		host.pick_model.call(now, func(chosen: String) -> void: put(path, chosen)), "Choose another")
	button.theme_type_variation = &"Field"
	button.alignment = HORIZONTAL_ALIGNMENT_LEFT
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	button.clip_text = true
	if not there:
		button.add_theme_color_override(&"font_color", UiTheme.WORSE)
	row.add_child(button)
	return button

func _helps(control: Control, name: String, of: Dictionary) -> void:
	var text: String = "%s: %s" % [pretty(name), of.about if not of.about.is_empty() else "no description"]
	control.mouse_entered.connect(func() -> void: help.emit(text))
	control.focus_entered.connect(func() -> void: help.emit(text))

static func pretty(name: String) -> String:
	return name if name.contains(".") else name.replace("_g", " (g)") if name.ends_with("_g") else name.replace("_", " ")

static func _one_of(name: String) -> String:
	return {"stock": "item", "always": "drop", "main": "drop", "inputs": "item", "says": "line", "log": "entry", "done": "ending",
		"stages": "stage", "steps": "step", "options": "option", "actions": "action", "rewards": "reward", "places": "place", "requires": "requirement"}.get(name, "one")

## Into the first text that still says TODO, ready to be typed over.
func focus_unwritten() -> void:
	for field: Node in find_children("*", "LineEdit", true, false):
		if field.text.begins_with("TODO") and field.is_visible_in_tree():
			field.grab_focus()
			field.select_all()
			return
