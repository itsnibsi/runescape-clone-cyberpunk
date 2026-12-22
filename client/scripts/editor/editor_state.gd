extends RefCounted
## What the shell, the tools and the panels share: the document, the tool, the level, the brush and the selection.
## The panels' half of this is described in `README.md`.

signal brush_changed(brush: Dictionary)
signal selection_changed(uids: PackedInt64Array)
signal document_changed(delta: Dictionary)
signal tool_changed(tool: String)
signal level_changed(level: int)
signal stage_changed(stage: Dictionary)
signal stamp_requested
const Layers := preload("res://scripts/editor/layers.gd")

signal said(text: String, bad: bool)
signal fly_requested(tile: Vector2i, level: int, uid: int)

## The MapDocument.
var doc: Object
var library: RefCounted
var content_dir := ""
var tool := "select"
var level := 0
var brush := {}
var selection := PackedInt64Array()
## `{var, value}`: show the world as it is at `value` of `var`; empty shows everything.
var stage := {}
## What is hidden or locked.
var layers := Layers.new()
## Set by the shell: `func(then: Callable)`, asks the server to reread the maps and calls `then(ok, message)`.
var reload_server := Callable()
## Set by the shell: `func(menu: String, label: String, action: Callable)` with menu "File", "Edit" or "View".
var add_menu_item := Callable()

func set_tool(to: String) -> void:
	if to != tool:
		tool = to
		tool_changed.emit(to)

func set_level(to: int) -> void:
	if to != level:
		level = to
		set_selection(PackedInt64Array())
		level_changed.emit(to)

func set_brush(to: Dictionary) -> void:
	brush = to
	brush_changed.emit(to)

func clear_brush() -> void:
	if not brush.is_empty():
		set_brush({})

func set_selection(uids: PackedInt64Array) -> void:
	if uids != selection:
		selection = uids
		selection_changed.emit(uids)

func set_stage(to: Dictionary) -> void:
	stage = to
	stage_changed.emit(to)

## Whether `entry` is there at the stage being looked at.
func shown_at_stage(entry: Dictionary) -> bool:
	if stage.is_empty() or String(entry.get("var", "")) != String(stage.get("var", "")):
		return true
	var value: int = stage.value
	return value >= int(entry.get("from", value)) and value < int(entry.get("until", value + 1))

## Run `work` (which returns a Delta) as one undo step named `label`, redraw, and report a refusal.
func edit(label: String, work: Callable) -> bool:
	doc.begin(label)
	var delta: Dictionary = work.call()
	doc.commit()
	return apply(delta)

func apply(delta: Dictionary) -> bool:
	if not delta.get("ok", false):
		say(delta.get("error", "that did not work"), true)
		return false
	var gone := {}
	var back := {}
	for square: Dictionary in delta.squares:
		for uid: int in square.removed:
			gone[uid] = true
		for entry: Dictionary in square.added:
			back[entry.uid] = true
	var kept := PackedInt64Array()
	for uid: int in selection:
		if back.has(uid) or not gone.has(uid):
			kept.append(uid)
	document_changed.emit(delta)
	if kept != selection:
		set_selection(kept)
	elif Array(selection).any(func(u: int) -> bool: return back.has(u)):
		selection_changed.emit(selection)  # what is selected changed under the inspector
	return true

func undo() -> bool:
	var label: String = doc.undo_label()
	if label.is_empty():
		say("Nothing to undo")
		return false
	var done := apply(doc.undo())
	if done:
		say("Undid: " + label)
	return done

func redo() -> bool:
	var label: String = doc.redo_label()
	if label.is_empty():
		say("Nothing to redo")
		return false
	var done := apply(doc.redo())
	if done:
		say("Redid: " + label)
	return done

## `doc.copy` of the selection, or an empty dictionary when nothing is selected.
func selection_clip(name: String) -> Dictionary:
	if selection.is_empty():
		return {}
	var clip: Dictionary = doc.copy(selection, Rect2i(), level, false)
	if clip.is_empty():
		say("There is nothing there to copy", true)
	else:
		clip.name = name
	return clip

func say(text: String, bad := false) -> void:
	said.emit(text, bad)

func fly_to(tile: Vector2i, to_level: int, uid := 0) -> void:
	fly_requested.emit(tile, to_level, uid)
