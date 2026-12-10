extends Node3D
## Where the quest in hand wants you next: an amber marker over the spot, with a few words. It works out the step from
## the quest's data (`content/data/quests.toml`), the vars the server sends and what is carried; the minimap shows the
## same place. When the goal is on another level, the data names the ladder or stairs on the way.

const TileSpace := preload("res://scripts/tile_space.gd")
const OverheadLabel := preload("res://scripts/overhead_label.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

const HEIGHT := 2.9
const BOB := 0.12
const FONT_SIZE := 20

## As `ContentLibrary.quests()` gives them.
var quests: Array = []

var _vars := {}  # var id -> value
var _carried := {}  # item id -> true
var _gem := MeshInstance3D.new()
var _label := OverheadLabel.new()
var _time := 0.0

func _init() -> void:
	var shape := SphereMesh.new()  # four sides and one ring make an octahedron
	shape.radius = 0.16
	shape.height = 0.46
	shape.radial_segments = 4
	shape.rings = 1
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.albedo_color = UiTheme.AMBER
	material.no_depth_test = true
	material.render_priority = 8
	_gem.mesh = shape
	_gem.material_override = material
	add_child(_gem)
	_label.modulate = UiTheme.AMBER
	_label.font_size = FONT_SIZE
	_label.offset = Vector2(0.0, 26.0)
	add_child(_label)
	visible = false

func set_vars(values: Dictionary) -> void:
	_vars.merge(values, true)

func set_carried(items: Array) -> void:
	_carried.clear()
	for entry: Dictionary in items:
		_carried[entry.item] = true

## `{tile, level, text}` for someone standing on `plane`, or an empty dictionary with nothing to do.
func objective(plane: int) -> Dictionary:
	for quest: Dictionary in quests:
		var value: int = _vars.get(quest.var, 0)
		for step: Dictionary in quest.steps:
			if not step.at.has(value) or (step.having != 0 and not _carried.has(step.having)):
				continue
			var place: Vector3i = step.places[0]
			for other: Vector3i in step.places:
				if other.z == plane:
					place = other
					break
			return {"tile": Vector2i(place.x, place.y), "level": place.z, "text": step.text}
	return {}

## Every quest as `{name, giver, state: "new" | "active" | "done", log, text}`, those under way first. A quest with nothing left to
## say once begun is done.
func journal() -> Array:
	var entries := {"active": [], "new": [], "done": []}
	for quest: Dictionary in quests:
		var value: int = _vars.get(quest.var, 0)
		var state := "new" if value == 0 else "done"
		var text: String = quest.start if value == 0 else "Complete"
		for step: Dictionary in quest.steps:
			if step.at.has(value) and (step.having == 0 or _carried.has(step.having)):
				state = "active"
				text = step.text
				break
		var log := PackedStringArray()
		for line: Dictionary in quest.get("log", []):
			if line.at.has(value):
				log.append(line.text)
		entries[state].append({"name": quest.name, "giver": quest.get("giver", ""), "state": state, "log": log,
			"text": text})
	return entries.active + entries["new"] + entries.done

## Stand the marker where `found` (from `objective`) says.
func show_objective(found: Dictionary, delta: float) -> void:
	visible = not found.is_empty()
	if not visible:
		return
	_time += delta
	position = TileSpace.to_flat(Vector2(found.tile), TileSpace.plane_y(found.level) + (0.0 if found.level < 0 else TileSpace.ground(Vector2(found.tile) + Vector2(0.5, 0.5))) + HEIGHT + sin(_time * 3.0) * BOB)
	_label.text = found.text
