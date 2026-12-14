@tool
extends Control
## The quest's stages as boxes in the order of the var's values, with an arrow for each `advance(from, to)` a script
## makes. Read-only: clicking a box selects that stage. Nothing here decides anything about the quest.

signal node_selected(index: int)

const Model := preload("res://addons/jig/quest_model.gd")
const BOX := Vector2(170, 46)
const GAP := Vector2(34, 26)

var _quest := {}
var _positions: Array = []
var _edges: Array = []
var _seen: Array = []  # moves a scenario run made, as [from index, to index]
var selected := -1
var _seen_pairs: Array = []

## `seen` is [from value, to value] pairs from recorded runs.
func set_quest(quest: Dictionary, seen: Array = []) -> void:
	_quest = quest
	selected = -1
	_seen_pairs = seen
	_relayout()

## Show more recorded moves without changing the selection.
func set_seen(seen: Array) -> void:
	_seen_pairs = seen
	_relayout()

func _relayout() -> void:
	if _quest.is_empty():
		_positions = []
		_edges = []
		_seen = []
		custom_minimum_size = Vector2.ZERO
		queue_redraw()
		return
	_positions = Model.layout(_quest.nodes.size(), BOX, GAP, maxf(size.x - 8.0, BOX.x))
	_edges = Model.edge_indices(_quest)
	_seen = Model.indices(_quest, _seen_pairs)
	var rows := 1
	for p: Vector2 in _positions:
		rows = maxi(rows, int(p.y / (BOX.y + GAP.y)) + 1)
	custom_minimum_size.y = rows * (BOX.y + GAP.y) + 8.0
	queue_redraw()

func _notification(what: int) -> void:
	if what == NOTIFICATION_RESIZED:
		_relayout()

func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		for i in _positions.size():
			if Rect2(_positions[i] + Vector2(4, 4), BOX).has_point(event.position):
				selected = i
				queue_redraw()
				node_selected.emit(i)
				return

func _draw() -> void:
	var font := get_theme_default_font()
	var line := Color(0.55, 0.65, 0.8)
	for kind in 2:
		for edge: Array in (_edges if kind == 0 else _seen):
			_draw_edge(edge, line if kind == 0 else Color(1, 0.8, 0.3), 2.0 if kind == 0 else 3.0)
	for i in _positions.size():
		_draw_node(i, font)

func _draw_edge(edge: Array, color: Color, width: float) -> void:
	var from := Rect2(_positions[edge[0]] + Vector2(4, 4), BOX).get_center()
	var to := Rect2(_positions[edge[1]] + Vector2(4, 4), BOX).get_center()
	draw_line(from, to, color, width)
	draw_circle(to.lerp(from, 0.28), 4.0, color)  # nearer the arrow's end

func _draw_node(i: int, font: Font) -> void:
	var node: Dictionary = _quest.nodes[i]
	var rect := Rect2(_positions[i] + Vector2(4, 4), BOX)
	var fill := Color(0.16, 0.2, 0.26)
	if node.get("ending") != null:
		fill = Color(0.14, 0.28, 0.2)
	elif node.written_by.is_empty() and int(node.value) != 0:
		fill = Color(0.3, 0.2, 0.16)  # nothing in any script ever moves the quest here
	draw_rect(rect, fill)
	draw_rect(rect, Color(1, 0.8, 0.3) if i == selected else Color(0.4, 0.5, 0.6), false, 2.0 if i == selected else 1.0)
	draw_string(font, rect.position + Vector2(8, 20), Model.node_label(node), HORIZONTAL_ALIGNMENT_LEFT, BOX.x - 16, 14)
	var sub := "writes %d  reads %d" % [node.written_by.size(), node.read_by.size()]
	draw_string(font, rect.position + Vector2(8, 38), sub, HORIZONTAL_ALIGNMENT_LEFT, BOX.x - 16, 11, Color(0.7, 0.75, 0.8))
