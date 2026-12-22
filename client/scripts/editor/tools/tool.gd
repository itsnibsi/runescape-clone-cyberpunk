extends RefCounted
## One of the editor's tools. `mode` is the editor (`editor_mode.gd`): its document, view, cursor and gizmos.

const Grid := preload("res://scripts/editor/grid_math.gd")
const Gizmos := preload("res://scripts/editor/gizmos.gd")
const Kit := preload("res://scripts/editor/ui_kit.gd")
const MapView := preload("res://scripts/map_view.gd")
const TileSpace := preload("res://scripts/tile_space.gd")

var mode: Node3D
var state: RefCounted
var doc: Object

func _init(editor: Node3D) -> void:
	mode = editor
	state = editor.state
	doc = state.doc

## The left button went down, moved while down, came up. The cursor is in `mode`.
func press(_event: InputEventMouseButton) -> void:
	pass

func motion() -> void:
	pass

func release() -> void:
	pass

## Every frame the button is down.
func hold(_delta: float) -> void:
	pass

## A key of the tool's own; true if it was used.
func key(_event: InputEventKey) -> bool:
	return false

## Draw the tool's preview; `ghosts` collects see-through models.
func draw(_g: Gizmos, _ghosts: Array) -> void:
	pass

## What the next click does.
func hint() -> String:
	return ""

## The tool's strip under the toolbar, made once.
func options() -> Control:
	return HBoxContainer.new()

## Drop what is half done (`Esc`); true if there was something.
func cancel() -> bool:
	return false

# ---- shared ----

## The stage condition the brush carries, for what is about to be placed.
func condition() -> Dictionary:
	var out := {}
	for field: String in ["var", "from", "until"]:
		if state.brush.has(field):
			out[field] = state.brush[field]
	return out

## Place `entries` as one step. Says so if the document would not keep the brush's stage condition on them.
func place_entries(entries: Array) -> bool:
	var delta: Dictionary = doc.place(entries)
	if not state.apply(delta):
		return false
	if entries.any(func(e: Dictionary) -> bool: return e.has("var")):
		for square: Dictionary in delta.squares:
			if square.added.any(func(e: Dictionary) -> bool: return e.kind != "item" and not e.has("var")):
				state.say("Placed without the stage condition: the document does not keep conditions yet", true)
				break
	return true

## The see-through model of an entry as it would stand.
func ghost(entry: Dictionary, ok: bool) -> Dictionary:
	var def: Dictionary = mode.definition(entry.key)
	var tile: Vector2i = entry.tile
	var lift := TileSpace.plane_y(entry.level)
	if entry.kind == "object":
		var placed := entry.duplicate()
		placed.x = tile.x
		placed.y = tile.y
		if entry.level >= 0:
			lift += TileSpace.ground(Vector2(tile) + Vector2(0.5, 0.5))
		var transform := MapView.standing(placed, 0.0)
		transform.origin.y += lift
		return {"model": def.get("model", ""), "transform": transform, "ok": ok, "flipped": def.get("flipped", false),
			"width": def.get("width", 1)}
	var size: int = def.get("size", 1)
	var at := Vector2(tile) + Vector2.ONE * ((size - 1) / 2.0)
	if entry.level >= 0:
		lift += TileSpace.ground(at + Vector2(0.5, 0.5))
	return {"model": def.get("model", ""), "transform": Transform3D(Basis(), TileSpace.to_flat(at, lift)), "ok": ok}

## The "24 x 8" readout at a drag, with each side's distance to the mirror axis.
func readout(g: Gizmos, rect: Rect2i) -> void:
	var text := "%d x %d" % [rect.size.x, rect.size.y]
	if mode.mirror_axes & 1 != 0:
		text += "\nwest %.1f  east %.1f from axis" % [rect.position.x - mode.axis2.x / 2.0, rect.end.x - mode.axis2.x / 2.0]
	if mode.mirror_axes & 2 != 0:
		text += "\nsouth %.1f  north %.1f from axis" % [rect.position.y - mode.axis2.y / 2.0, rect.end.y - mode.axis2.y / 2.0]
	g.label(g.at(Vector2(rect.end), 1.2), text)
