extends Node
## The editor's questions: saving (errors, files changed on disk), the guard on unsaved changes, the recovery offer,
## replace all and new region. One for each state: `Dialogs.for_state(state, host)`.

## The files were written; the shell tells the server to reload them.
signal saved(written: PackedStringArray)

const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const Modal := preload("res://scripts/editor/panels/modal.gd")
const Catalogue := preload("res://scripts/editor/panels/catalogue.gd")
const Stepper := preload("res://scripts/editor/panels/stepper.gd")
const META := &"editor_dialogs"
const RECOVERY_DIR := "user://editor_recovery"
const SURFACES := [["Grass", "m"], ["Dirt", "d"], ["Gravel", "g"], ["Concrete", "c"], ["Asphalt", "a"], ["Paving", "p"], ["Water", "w"]]

var state: Object
## The question that is up, if any, for the smoke.
var modal: CanvasLayer
var _catalogue: Catalogue

## The dialogs of `editor_state`, made under `host` the first time, which also offers any recovered work.
static func for_state(editor_state: Object, host: Node) -> Node:
	if editor_state.has_meta(META) and is_instance_valid(editor_state.get_meta(META)):
		return editor_state.get_meta(META)
	var made = (load("res://scripts/editor/panels/dialogs.gd") as GDScript).new()
	editor_state.set_meta(META, made)
	host.add_child(made)
	made.setup(editor_state)
	return made

func setup(editor_state: Object) -> void:
	state = editor_state
	if state.doc.has_method("set_recovery_dir"):
		var dir := ProjectSettings.globalize_path(RECOVERY_DIR)
		DirAccess.make_dir_recursive_absolute(dir)
		state.doc.set_recovery_dir(dir)
		offer_recovery.call_deferred()

# The window's close button asks too, for as long as there is an editor.
func _enter_tree() -> void:
	get_tree().auto_accept_quit = false

func _exit_tree() -> void:
	get_tree().auto_accept_quit = true

func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_CLOSE_REQUEST and state != null:
		guard(get_tree().quit)

## Do `then` (leave the editor, quit) once nothing unsaved would be lost, or the author says to lose it.
func guard(then: Callable) -> void:
	var dirty: Array = state.doc.dirty()
	var what := PackedStringArray()
	if not dirty.is_empty():
		what.append("%s (%s)" % [_count(dirty.size(), "square"), _names(dirty)])
	if state.doc.zones_dirty():
		what.append("the zones")
	if what.is_empty():
		then.call()
		return
	var asked := _ask("Unsaved changes", "Changed and not saved: %s." % " and ".join(what))
	asked.button("Save", func() -> void: save(then))
	asked.button("Discard", func() -> void:
		# Really given up, or the next start would offer it as lost work.
		if state.apply(state.doc.discard_changes()):
			then.call())
	asked.button("Cancel")

## `Ctrl+S`. `then` runs only if the files were written.
func save(then := Callable(), force := false) -> void:
	var result: Dictionary = state.doc.save(force)
	if result.ok:
		_written(result, then)
		return
	if not result.get("conflicts", PackedStringArray()).is_empty():
		disk_conflict(result, then)
		return
	var errors: Array = result.get("problems", []).filter(func(p: Dictionary) -> bool: return p.severity == "error")
	if force or errors.is_empty():
		state.say("Not saved: " + result.error, true)
		return
	var lines := PackedStringArray()
	for problem: Dictionary in errors.slice(0, 6):
		lines.append(problem.message)
	if errors.size() > 6:
		lines.append("and %d more" % (errors.size() - 6))
	var asked := _ask("Save with errors?", "The game will not start with this.\n\n" + "\n".join(lines))
	asked.button("Save anyway", func() -> void: save(then, true))
	asked.button("Cancel")

## Files have changed on disk since they were read: take theirs, or write over them (a copy is kept either way).
func disk_conflict(result: Dictionary, then := Callable()) -> void:
	var files: PackedStringArray = result.get("conflicts", PackedStringArray())
	var asked := _ask("Changed on disk", "Not saved. Changed by something else since the editor read them:\n%s\n\nReload takes the disk's version and drops your changes to those files (and the undo history). Overwrite writes yours. Both keep a copy of what they replace." % "\n".join(files))
	asked.button("Reload from disk", func() -> void:
		var delta: Dictionary = state.doc.reload_from_disk(state.doc.changed_on_disk())
		if state.apply(delta):
			_show_backup("Reloaded", delta.get("backup", "")))
	asked.button("Overwrite", func() -> void:
		var over: Dictionary = state.doc.save_over()
		if over.ok:
			_written(over, then)
			_show_backup("Saved over", over.get("backup", ""))
		else:
			state.say("Not saved: " + over.error, true))
	asked.button("Cancel")

func offer_recovery() -> void:
	var found: Dictionary = state.doc.recovery()
	if found.is_empty():
		return
	# No squares: only the zones were changed.
	var squares: Array = found.get("squares", [])
	var what := "the zones" if squares.is_empty() else _names(squares)
	var message := "Work that was not saved, from %s: %s." % [found.get("when", "?"), what]
	if found.get("stale", false):
		message += "\n\nThe files on disk have changed since. Recovering brings back the older work."
	var asked := _ask("Recover unsaved work?", message)
	asked.button("Recover", func() -> void:
		if state.apply(state.doc.recover()):
			state.say("Recovered. Nothing is written until you save."))
	asked.button("Throw it away", func() -> void: state.doc.discard_recovery())

## Swap every `from` in the maps, or only those among `uids`, for another key of the same kind.
func replace_all(from: String, uids := PackedInt64Array()) -> void:
	if _catalogue == null:
		_catalogue = Catalogue.new()
		_catalogue.load_content(state.get("content_dir") if state.get("content_dir") else Catalogue.content_dir())
	var kind: String = _catalogue.find(from).get("kind", from.get_slice(".", 0))
	var asked := _ask("Replace all", "Every %s becomes:" % from)
	var search := LineEdit.new()
	search.placeholder_text = "search"
	asked.add(search)
	var list := ItemList.new()
	list.custom_minimum_size.y = 220
	list.focus_mode = Control.FOCUS_NONE
	asked.add(list)
	var only := CheckBox.new()
	only.text = "Only among the %d selected" % uids.size()
	only.focus_mode = Control.FOCUS_NONE
	only.visible = not uids.is_empty()
	asked.add(only)
	var fill := func(query: String) -> void:
		list.clear()
		# What is nearest to the old one first: its own category.
		var category: String = _catalogue.find(from).get("category", "")
		var found := _catalogue.search(query, kind)
		var near := found.filter(func(e: Dictionary) -> bool: return e.category == category)
		for entry: Dictionary in near + found.filter(func(e: Dictionary) -> bool: return e.category != category):
			if entry.key != from:
				var row := list.add_item("%s   (%s)" % [entry.name, entry.key])
				list.set_item_metadata(row, entry.key)
		if list.item_count > 0:
			list.select(0)
	var apply := func() -> void:
		var chosen := list.get_selected_items()
		if chosen.is_empty():
			return
		var to: String = list.get_item_metadata(chosen[0])
		var scope := uids if only.button_pressed else PackedInt64Array()
		asked.close()
		var changed := [0]
		if state.edit("Replace all %s" % from, func() -> Dictionary:
				var delta: Dictionary = state.doc.replace_key(from, to, scope)
				for part: Dictionary in delta.squares:
					changed[0] += part.added.size()
				return delta):
			state.say("%s replaced with %s." % [_count(changed[0], from), to])
	search.text_changed.connect(fill)
	search.text_submitted.connect(func(_text: String) -> void: apply.call())
	list.item_activated.connect(func(_row: int) -> void: apply.call())
	fill.call("")
	var go := Kit.chip("Replace", apply)
	asked.buttons.add_child(go)
	asked.button("Cancel")
	search.grab_focus()

## A block of new squares, `squares` in square coordinates.
func new_region(squares := Rect2i(0, 0, 1, 1), level := 0) -> void:
	var asked := _ask("New region", "Squares are 64 x 64 tiles. Those that exist are left as they are.")
	var values := {"East": squares.position.x, "North": squares.position.y, "Wide": squares.size.x,
		"Tall": squares.size.y, "Level": level}
	for name: String in values.keys():
		var least := 1 if name in ["Wide", "Tall"] else -1000
		var most := 16 if name in ["Wide", "Tall"] else 1000
		asked.add(Stepper.make(name, values[name], func(to: int) -> void: values[name] = to, 1, least, most))
	var surface := OptionButton.new()
	surface.theme_type_variation = &"Chip"
	surface.focus_mode = Control.FOCUS_NONE
	for choice: Array in SURFACES:
		surface.add_item(choice[0])
	asked.add(surface)
	asked.button("Create", func() -> void:
		var rect := Rect2i(values.East, values.North, values.Wide, values.Tall)
		if state.edit("New region", func() -> Dictionary:
				return state.doc.create_region(rect, values.Level, SURFACES[surface.selected][1])):
			state.fly_to(rect.position * 64 + rect.size * 32, values.Level))
	asked.button("Cancel")

# ---------------------------------------------------------------------------

func _written(result: Dictionary, then: Callable) -> void:
	var written: PackedStringArray = result.get("written", PackedStringArray())
	state.say("Saved %s." % _count(written.size(), "file"))
	saved.emit(written)
	if then.is_valid():
		then.call()

func _show_backup(done: String, path: String) -> void:
	if path.is_empty():
		return
	var asked := _ask(done, "A copy of what was replaced is in:")
	var line := LineEdit.new()
	line.text = ProjectSettings.globalize_path(path)
	line.editable = false
	asked.add(line)
	asked.button("Open folder", func() -> void: OS.shell_show_in_file_manager(ProjectSettings.globalize_path(path)))
	asked.button("OK")

## A new question replaces one that is still up.
func _ask(title: String, message := "") -> CanvasLayer:
	if is_instance_valid(modal):
		modal.close()
	modal = Modal.make(title, message)
	add_child(modal)
	return modal

static func _count(n: int, what: String) -> String:
	return "%d %s%s" % [n, what, "" if n == 1 else "s"]

static func _names(squares: Array) -> String:
	var out := PackedStringArray()
	for square: Variant in squares.slice(0, 8):
		out.append("%d,%d level %d" % [square.x, square.y, square.z] if square is Vector3i else str(square))
	if squares.size() > 8:
		out.append("and %d more" % (squares.size() - 8))
	return "; ".join(out)
