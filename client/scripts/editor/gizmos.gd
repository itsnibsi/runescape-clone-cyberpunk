extends Node3D
## What the editor draws over the world: lines, filled tiles, labels and see-through models. `clear()` then draw again
## each time anything changes; labels and ghosts are kept and reused.

const TileSpace := preload("res://scripts/tile_space.gd")
const Grid := preload("res://scripts/editor/grid_math.gd")
const Models := preload("res://scripts/models.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

const CURSOR := Color("ede5d6")
const SELECTED := Color("ffbe6a")
const TWIN := Color("ffbe6a", 0.45)
const GOOD := Color("86c878")
const BAD := Color("e0644c")
const MIRROR := Color("5af0d0")
const ROUTE := Color("ffe060")
const ZONE := Color("6ad8e0")
const WALL := Color("ffa04a")
## Above the ground, so lines do not sink into it.
const LIFT := 0.05

var level := 0
var _lines := ImmediateMesh.new()
var _fills := ImmediateMesh.new()
var _line_points: Array = []
var _fill_points: Array = []
var _labels: Array[Label3D] = []
var _used := 0
var _ghosts := Node3D.new()
var _ghost_signature := 0
var _ghost_materials := {}  # bool -> StandardMaterial3D

func _ready() -> void:
	for pair: Array in [[_lines, 2], [_fills, 1]]:
		var instance := MeshInstance3D.new()
		instance.mesh = pair[0]
		var material := StandardMaterial3D.new()
		material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		material.vertex_color_use_as_albedo = true
		material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		material.cull_mode = BaseMaterial3D.CULL_DISABLED
		material.no_depth_test = true
		material.render_priority = pair[1]
		instance.material_override = material
		instance.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(instance)
	add_child(_ghosts)

func clear() -> void:
	_line_points.clear()
	_fill_points.clear()
	_used = 0

## Turn what was drawn since `clear` into meshes.
func commit() -> void:
	for pair: Array in [[_lines, _line_points, Mesh.PRIMITIVE_LINES], [_fills, _fill_points, Mesh.PRIMITIVE_TRIANGLES]]:
		var mesh: ImmediateMesh = pair[0]
		var points: Array = pair[1]
		mesh.clear_surfaces()
		if points.is_empty():
			continue
		mesh.surface_begin(pair[2])
		for i in range(0, points.size(), 2):
			mesh.surface_set_color(points[i + 1])
			mesh.surface_add_vertex(points[i])
		mesh.surface_end()
	for i in range(_used, _labels.size()):
		_labels[i].visible = false

## The world position of a point in tiles east and north (a whole number is a corner).
func at(point: Vector2, lift := LIFT) -> Vector3:
	var ground := 0.0 if level < 0 else TileSpace.ground(point)
	return Vector3(point.x, TileSpace.plane_y(level) + ground + lift, -point.y)

func line(a: Vector3, b: Vector3, color: Color) -> void:
	_line_points.append_array([a, color, b, color])

## A line over the ground between two points in tiles, bending with the hills.
func ground_line(a: Vector2, b: Vector2, color: Color, lift := LIFT) -> void:
	var steps := maxi(1, ceili(a.distance_to(b))) if TileSpace.hilly and level >= 0 else 1
	var last := at(a, lift)
	for i in range(1, steps + 1):
		var next := at(a.lerp(b, float(i) / steps), lift)
		line(last, next, color)
		last = next

## The outline of a rectangle of tiles.
func outline(rect: Rect2i, color: Color, lift := LIFT) -> void:
	var a := Vector2(rect.position)
	var b := Vector2(rect.end)
	ground_line(a, Vector2(b.x, a.y), color, lift)
	ground_line(Vector2(b.x, a.y), b, color, lift)
	ground_line(b, Vector2(a.x, b.y), color, lift)
	ground_line(Vector2(a.x, b.y), a, color, lift)

## The outline round a set of tiles: only the edges no two of them share.
func region(tiles: Array, color: Color, fill := Color.TRANSPARENT, lift := LIFT) -> void:
	var have := {}
	for tile: Vector2i in tiles:
		have[tile] = true
	for tile: Vector2i in have:
		for rot in 4:
			if not have.has(tile + Grid.EDGE_STEP[rot]):
				var edge := _edge(tile, rot)
				ground_line(edge[0], edge[1], color, lift)
		if fill.a > 0.0:
			fill_tile(tile, fill, lift * 0.5)

func _edge(tile: Vector2i, rot: int) -> Array:
	var sw := Vector2(tile)
	match rot:
		0: return [sw + Vector2(0, 1), sw + Vector2(1, 1)]
		1: return [sw, sw + Vector2(0, 1)]
		2: return [sw, sw + Vector2(1, 0)]
	return [sw + Vector2(1, 0), sw + Vector2(1, 1)]

func fill_tile(tile: Vector2i, color: Color, lift := LIFT) -> void:
	var sw := at(Vector2(tile), lift)
	var se := at(Vector2(tile) + Vector2(1, 0), lift)
	var nw := at(Vector2(tile) + Vector2(0, 1), lift)
	var ne := at(Vector2(tile) + Vector2(1, 1), lift)
	for corner: Vector3 in [nw, ne, se, nw, se, sw]:
		_fill_points.append_array([corner, color])

## A standing panel on one edge of a tile: where a wall is or would be.
func wall_edge(tile: Vector2i, rot: int, color: Color, height := 1.0) -> void:
	var edge := _edge(tile, rot)
	var a := at(edge[0])
	var b := at(edge[1])
	var up := Vector3.UP * height
	line(a, b, color)
	line(a, a + up, color)
	line(b, b + up, color)
	line(a + up, b + up, color)
	var face := Color(color, color.a * 0.22)
	for corner: Vector3 in [a, b, b + up, a, b + up, a + up]:
		_fill_points.append_array([corner, face])

const BOX_EDGES := [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]]

func box(of: AABB, color: Color) -> void:
	for edge: Array in BOX_EDGES:
		line(of.get_endpoint(edge[0]), of.get_endpoint(edge[1]), color)

func circle(centre: Vector2, radius: float, color: Color) -> void:
	var last := at(centre + Vector2(radius, 0))
	for i in range(1, 49):
		var next := at(centre + Vector2.from_angle(TAU * i / 48.0) * radius)
		line(last, next, color)
		last = next

## A small diamond standing on a point: a route stop, a handle, a problem.
func pin(point: Vector2, color: Color, size := 0.25, height := 0.0) -> void:
	var base := at(point, LIFT + height)
	var points := [base + Vector3(size, 0, 0), base + Vector3(0, 0, -size), base + Vector3(-size, 0, 0), base + Vector3(0, 0, size)]
	for i in 4:
		line(points[i], points[(i + 1) % 4], color)
		line(points[i], base + Vector3.UP * size * 2.0, color)
	for i: int in [0, 2]:
		for corner: Vector3 in [points[i], points[1], points[3]]:
			_fill_points.append_array([corner, Color(color, 0.5)])

func label(where: Vector3, text: String, color := CURSOR) -> void:
	if _used == _labels.size():
		var made := Label3D.new()
		made.billboard = BaseMaterial3D.BILLBOARD_ENABLED
		made.no_depth_test = true
		made.fixed_size = true
		made.pixel_size = 0.0009
		made.font = UiTheme.FONT_BODY
		made.font_size = 28
		made.outline_size = 10
		made.outline_modulate = Color(0, 0, 0, 0.85)
		made.render_priority = 5
		add_child(made)
		_labels.append(made)
	var shown := _labels[_used]
	_used += 1
	shown.visible = true
	shown.position = where
	shown.text = text
	shown.modulate = color

## Show see-through models: each `{model, transform, ok}`. Nothing is rebuilt while the list stays the same.
func ghosts(wanted: Array) -> void:
	var signature := hash(wanted)
	if signature == _ghost_signature:
		return
	_ghost_signature = signature
	for child in _ghosts.get_children():
		_ghosts.remove_child(child)
		child.queue_free()
	for ghost: Dictionary in wanted.slice(0, 300):
		var model := Models.instance(ghost.model)
		if ghost.get("flipped", false):
			Models.flip(model, ghost.width)
		var holder := Node3D.new()
		holder.transform = ghost.transform
		holder.add_child(model)
		_ghosts.add_child(holder)
		_tint(holder, _ghost_material(ghost.ok))

func ghost_count() -> int:
	return _ghosts.get_child_count()

func _tint(node: Node, material: Material) -> void:
	if node is GeometryInstance3D:
		(node as GeometryInstance3D).material_override = material
		(node as GeometryInstance3D).cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	for child in node.get_children():
		_tint(child, material)

func _ghost_material(ok: bool) -> StandardMaterial3D:
	if not _ghost_materials.has(ok):
		var material := StandardMaterial3D.new()
		material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA_DEPTH_PRE_PASS
		material.albedo_color = Color(GOOD if ok else BAD, 0.55)
		material.emission_enabled = true
		material.emission = GOOD if ok else BAD
		material.emission_energy_multiplier = 0.25
		_ghost_materials[ok] = material
	return _ghost_materials[ok]
