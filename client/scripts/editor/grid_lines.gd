extends Node3D
## The tile grid under the editor, in chunks, so that moving the view or the ground redraws only what it must: the
## whole of it over hills costs some 50 ms.

const TileSpace := preload("res://scripts/tile_space.gd")

const CHUNK := 16
const LIFT := 0.02

var level := 0
var _color_of: Callable
var _chunks := {}  # Vector2i (chunk) -> MeshInstance3D
var _material := StandardMaterial3D.new()

## `color_of.call(line)` is the colour of the grid line at tile coordinate `line`.
func _init(color_of: Callable) -> void:
	_color_of = color_of
	_material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	_material.vertex_color_use_as_albedo = true
	_material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	_material.no_depth_test = true
	_material.render_priority = 2

## Have the chunks within `reach` tiles of `at`; those already drawn stay as they are.
func show_around(at: Vector2i, reach: int) -> void:
	var wanted := {}
	var low := _chunk_of(at - Vector2i.ONE * reach)
	var high := _chunk_of(at + Vector2i.ONE * (reach - 1))
	for y in range(low.y, high.y + 1):
		for x in range(low.x, high.x + 1):
			wanted[Vector2i(x, y)] = true
	for chunk: Vector2i in _chunks.keys():
		if not wanted.has(chunk):
			_chunks[chunk].free()
			_chunks.erase(chunk)
	for chunk: Vector2i in wanted:
		if not _chunks.has(chunk):
			var node := MeshInstance3D.new()
			node.mesh = ArrayMesh.new()
			node.material_override = _material
			node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
			add_child(node)
			_chunks[chunk] = node
			_draw_chunk(chunk)

## Draw again the lines through these corners.
func touch(corners: Array[Vector2i]) -> void:
	var due := {}
	for corner: Vector2i in corners:
		for step: Vector2i in [Vector2i.ZERO, Vector2i(1, 0), Vector2i(0, 1), Vector2i(1, 1)]:
			due[_chunk_of(corner - step)] = true
	for chunk: Vector2i in due:
		if _chunks.has(chunk):
			_draw_chunk(chunk)

## Draw everything again, as after a change of level.
func redraw() -> void:
	for chunk: Vector2i in _chunks:
		_draw_chunk(chunk)

static func _chunk_of(tile: Vector2i) -> Vector2i:
	return Vector2i(floori(tile.x / float(CHUNK)), floori(tile.y / float(CHUNK)))

func _draw_chunk(chunk: Vector2i) -> void:
	var origin := chunk * CHUNK
	var side := CHUNK + 1
	var bends := TileSpace.hilly and level >= 0
	var base := TileSpace.plane_y(level) + LIFT
	var corners := PackedVector3Array()
	corners.resize(side * side)
	for y in side:
		for x in side:
			var height := TileSpace.corner(origin.x + x, origin.y + y) if bends else 0.0
			corners[y * side + x] = Vector3(origin.x + x, base + height, -(origin.y + y))
	var points := PackedVector3Array()
	var colors := PackedColorArray()
	var step := 1 if bends else CHUNK
	for line in CHUNK:
		var upright: Color = _color_of.call(origin.x + line)
		var level_line: Color = _color_of.call(origin.y + line)
		for from in range(0, CHUNK, step):
			points.append(corners[from * side + line])
			points.append(corners[(from + step) * side + line])
			colors.append(upright)
			colors.append(upright)
			points.append(corners[line * side + from])
			points.append(corners[line * side + from + step])
			colors.append(level_line)
			colors.append(level_line)
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = points
	arrays[Mesh.ARRAY_COLOR] = colors
	var mesh: ArrayMesh = _chunks[chunk].mesh
	mesh.clear_surfaces()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_LINES, arrays)
