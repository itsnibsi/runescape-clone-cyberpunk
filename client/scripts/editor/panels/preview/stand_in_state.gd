extends RefCounted
## The shell's `EditorState` as `../../README.md` describes it, over the stand-in document. For previews and the smoke.

signal brush_changed(brush: Dictionary)
signal selection_changed(uids: PackedInt64Array)
signal document_changed(delta: Dictionary)
signal tool_changed(tool: String)
signal level_changed(level: int)
signal stamp_requested

const Catalogue := preload("res://scripts/editor/panels/catalogue.gd")
const StandInDoc := preload("res://scripts/editor/panels/preview/stand_in_doc.gd")

var doc := StandInDoc.new()
var library: RefCounted
var content_dir := Catalogue.content_dir()
var tool := "select"
var level := 0
var brush: Dictionary = {}
var selection := PackedInt64Array()
## What was said on the status bar and where the camera was sent, for the smoke.
var said: Array = []
var flown: Array = []

func _init() -> void:
	library = ClassDB.instantiate("ContentLibrary")
	library.load(content_dir)
	doc.open(content_dir)

func set_brush(value: Dictionary) -> void:
	brush = value
	brush_changed.emit(value)

func set_selection(uids: PackedInt64Array) -> void:
	selection = uids
	selection_changed.emit(uids)

func edit(label: String, work: Callable) -> bool:
	doc.begin(label)
	var delta: Dictionary = work.call()
	doc.commit()
	return apply(delta)

func apply(delta: Dictionary) -> bool:
	if not delta.get("ok", false):
		say(delta.get("error", "failed"), true)
		return false
	document_changed.emit(delta)
	return true

func selection_clip(name: String) -> Dictionary:
	if selection.is_empty():
		return {}
	var rect := Rect2i(doc.entry(selection[0]).tile, Vector2i.ONE)
	for uid: int in selection:
		var e := doc.entry(uid)
		for tile: Vector2i in doc.footprint(e.key, e.tile, e.get("rot", 0)):
			rect = rect.expand(tile).expand(tile + Vector2i.ONE)
	var clip := doc.copy(selection, rect, level, false)
	clip.name = name
	return clip

func say(text: String, bad := false) -> void:
	said.append([text, bad])

func fly_to(tile: Vector2i, to_level: int) -> void:
	flown.append([tile, to_level])
	if to_level != level:
		level = to_level
		level_changed.emit(level)
