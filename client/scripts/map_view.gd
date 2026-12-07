extends Node3D
## Draws the world from map data: the map square the player is in and its eight neighbours.

const TileSpace := preload("res://scripts/tile_space.gd")
const Surfaces := preload("res://scripts/surfaces.gd")
const Models := preload("res://scripts/models.gd")
const SQUARE := 64

## A loaded `ContentLibrary`.
var library: RefCounted

var _loaded := {}  # Vector2i square -> Node3D
var _centre: Variant = null

## Load what surrounds `tile` and drop the rest.
func show_around(tile: Vector2i) -> void:
	var centre := Vector2i(floori(tile.x / float(SQUARE)), floori(tile.y / float(SQUARE)))
	if library == null or centre == _centre:
		return
	_centre = centre
	var wanted := {}
	for dx in range(-1, 2):
		for dy in range(-1, 2):
			wanted[centre + Vector2i(dx, dy)] = true
	for square: Vector2i in _loaded.keys():
		if not wanted.has(square):
			_loaded[square].free()
			_loaded.erase(square)
	for square: Vector2i in wanted:
		if not _loaded.has(square):
			var data: Dictionary = library.square(square)
			if not data.is_empty():
				_loaded[square] = _build(square, data)
				add_child(_loaded[square])

func loaded_squares() -> Array:
	var squares := _loaded.keys()
	squares.sort()
	return squares

func _build(square: Vector2i, data: Dictionary) -> Node3D:
	var root := Node3D.new()
	root.name = "Square %d %d" % [square.x, square.y]
	for surface: String in Surfaces.ALL:
		var ground := _ground(square, data.rows, surface)
		if ground != null:
			root.add_child(ground)
	for placed: Dictionary in data.objects:
		var model := Models.instance(library.object(placed.key).get("model", ""))
		var holder := Node3D.new()
		holder.position = TileSpace.to_world(Vector2(placed.x, placed.y))
		holder.rotation.y = placed.rot * PI / 2.0
		holder.add_child(model)
		root.add_child(holder)
	return root

## One mesh holding every tile of `surface` in the square, or null if it has none.
func _ground(square: Vector2i, rows: PackedStringArray, surface: String) -> MeshInstance3D:
	var letter: String = Surfaces.ALL[surface].letter
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	var tiles := 0
	for row in rows.size():
		var y := square.y * SQUARE + SQUARE - 1 - row  # rows run north to south
		for column in rows[row].length():
			if rows[row][column] != letter:
				continue
			tiles += 1
			var x := square.x * SQUARE + column
			var north_west := Vector3(x, 0.0, -(y + 1))
			var south_east := Vector3(x + 1, 0.0, -y)
			var north_east := Vector3(south_east.x, 0.0, north_west.z)
			var south_west := Vector3(north_west.x, 0.0, south_east.z)
			for corner: Vector3 in [north_west, north_east, south_east, north_west, south_east, south_west]:
				tool.set_normal(Vector3.UP)
				tool.add_vertex(corner)
	if tiles == 0:
		return null
	var mesh := MeshInstance3D.new()
	mesh.mesh = tool.commit()
	mesh.material_override = Surfaces.material(surface)
	return mesh
