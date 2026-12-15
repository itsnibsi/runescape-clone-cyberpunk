extends Node3D
## Our own recovery cache, as the server last described it: a locker standing where we fell, with a beacon, offered as
## a target. The server's clock is the real one; this only counts down what it was told, for the tooltip.

const TileSpace := preload("res://scripts/tile_space.gd")
const ItemCounts := preload("res://scripts/item_counts.gd")
const OverheadLabel := preload("res://scripts/overhead_label.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

const NAME := "Recovery cache"
const EXAMINE := "Everything you had on you, sealed and counting down."
const NAMED_LINES := 4
const FONT_SIZE := 23
const STEEL := Color(0.24, 0.27, 0.29)
const RUST := Color(0.45, 0.26, 0.15)
const SIGNAL := Color(0.30, 0.92, 0.86)

## A loaded `ContentLibrary`.
var library: RefCounted

var _there := false
var _tile := Vector2i.ZERO
var _level := 0
var _left := 0.0  # seconds
var _items: Array = []
var _model := Node3D.new()

func _init() -> void:
	visible = false
	add_child(_model)
	_box(Vector3(0.62, 0.36, 0.44), Vector3(0.0, 0.18, 0.0), STEEL, false)
	_box(Vector3(0.66, 0.06, 0.48), Vector3(0.0, 0.39, 0.0), RUST, false)
	_box(Vector3(0.40, 0.04, 0.02), Vector3(0.0, 0.24, 0.231), SIGNAL, true)
	_box(Vector3(0.04, 0.34, 0.04), Vector3(-0.24, 0.58, -0.14), STEEL, false)
	_box(Vector3(0.09, 0.09, 0.09), Vector3(-0.24, 0.78, -0.14), SIGNAL, true)
	var name_tag := OverheadLabel.new()
	name_tag.text = NAME
	name_tag.font_size = FONT_SIZE
	name_tag.modulate = UiTheme.NAME_OBJECT
	name_tag.position = Vector3(0.0, 1.05, 0.0)
	add_child(name_tag)

func _box(size: Vector3, at: Vector3, color: Color, lit: bool) -> void:
	var mesh := BoxMesh.new()
	mesh.size = size
	var material := StandardMaterial3D.new()
	material.albedo_color = color
	if lit:
		material.emission_enabled = true
		material.emission = color
		material.emission_energy_multiplier = 1.4
	mesh.material = material
	var part := MeshInstance3D.new()
	part.mesh = mesh
	part.position = at
	_model.add_child(part)

## The server's word: `present`, and if so `x`, `y`, `plane`, `seconds` and `items`.
func apply(event: Dictionary) -> void:
	_there = event.present
	if not _there:
		visible = false
		return
	_tile = Vector2i(event.x, event.y)
	_level = event.plane
	_left = event.seconds
	_items = event.items

## Run the clock, and stand in the world while we are on its level.
func update(delta: float, level: int) -> void:
	if not _there:
		return
	_left = maxf(_left - delta, 0.0)
	visible = level == _level
	if visible:
		position = TileSpace.to_world(Vector2(_tile))

func there() -> bool:
	return _there

## The tile it stands on, whatever the level.
func tile() -> Vector2i:
	return _tile

func targets() -> Array:
	if not _there or not visible:
		return []
	var centre := TileSpace.to_world(Vector2(_tile))
	return [{"kind": "cache", "name": NAME, "examine": "%s %s left." % [EXAMINE, time_text()], "options": ["Recover"],
		"level": 0, "id": 0, "node": _model, "tile": _tile,
		"bounds": AABB(centre - Vector3(0.35, 0.0, 0.3), Vector3(0.7, 0.85, 0.6))}]

func time_text() -> String:
	var seconds := ceili(_left)
	return "%d:%02d" % [seconds / 60, seconds % 60]

## The time left and what is inside, for the tooltip.
func note() -> String:
	var named := _items.map(func(entry: Dictionary) -> String:
		var def: Dictionary = library.item(entry.item) if library != null else {}
		var called: String = def.get("name", "Unknown item")
		return called if entry.count <= 1 else "%s ×%s" % [called, ItemCounts.short(entry.count)])
	if named.size() > NAMED_LINES:
		var more := named.size() - NAMED_LINES
		named.resize(NAMED_LINES)
		named.append("+ %d more" % more)
	return "%s left: %s" % [time_text(), ", ".join(named)]
