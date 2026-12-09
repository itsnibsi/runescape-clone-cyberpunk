extends Node3D
## Draws the world from map data: the map square the player is in and its eight neighbours, on the player's level
## (`plane`). Above ground the levels under it are drawn too, so an upper floor looks down on the street; below ground
## only the player's own level is.

const TileSpace := preload("res://scripts/tile_space.gd")
const Surfaces := preload("res://scripts/surfaces.gd")
const Models := preload("res://scripts/models.gd")
const SQUARE := 64
const GROUND_SHADER := preload("res://scripts/ground.gdshader")
const WATER_SHADER := preload("res://scripts/water.gdshader")
## Tiles of the shore mask beyond a square on each side; the water shader looks two tiles out.
const SHORE_MARGIN := 3

## A loaded `ContentLibrary`.
var library: RefCounted

var _loaded := {}  # Vector3i (sx, sy, plane) -> Node3D
var _targets := {}  # Vector3i (sx, sy, plane) -> Array of targets (see interaction.gd)
var _centre: Variant = null  # Vector3i (sx, sy, plane)
var _plane := 0
var _noise_texture: Texture2D

## Levels drawn when the player stands on `plane`.
static func planes_seen_from(plane: int) -> Array:
	return [plane] if plane < 0 else range(0, plane + 1)

## Load what surrounds `tile` on level `plane` and drop the rest.
func show_around(tile: Vector2i, plane := 0) -> void:
	var centre := Vector3i(floori(tile.x / float(SQUARE)), floori(tile.y / float(SQUARE)), plane)
	if library == null or centre == _centre:
		return
	_centre = centre
	_plane = plane
	var wanted := {}
	for level: int in planes_seen_from(plane):
		for dx in range(-1, 2):
			for dy in range(-1, 2):
				wanted[Vector3i(centre.x + dx, centre.y + dy, level)] = true
	for key: Vector3i in _loaded.keys():
		if not wanted.has(key):
			_loaded[key].free()
			_loaded.erase(key)
			_targets.erase(key)
	for key: Vector3i in wanted:
		if not _loaded.has(key):
			var data: Dictionary = library.square(Vector2i(key.x, key.y), key.z)
			if not data.is_empty():
				_loaded[key] = _build(Vector2i(key.x, key.y), key.z, data)
				add_child(_loaded[key])
				_targets[key] = _targets_of(_loaded[key])

## Every named object in the loaded squares of the player's own level.
func targets() -> Array:
	var all := []
	for key: Vector3i in _targets:
		if key.z == _plane:
			all.append_array(_targets[key])
	return all

## Boxes are measured from the models, so call this once the square is in the tree.
func _targets_of(root: Node3D) -> Array:
	var found := []
	for holder: Node in root.get_children():
		if not holder.has_meta("target"):
			continue
		var bounds := AABB()
		var first := true
		for part: GeometryInstance3D in holder.find_children("*", "GeometryInstance3D", true, false):
			var box := part.global_transform * part.get_aabb()
			bounds = box if first else bounds.merge(box)
			first = false
		if not first:
			var target: Dictionary = holder.get_meta("target")
			target.bounds = bounds
			target.node = holder
			found.append(target)
	return found

## The loaded squares of the player's own level, as Vector2i.
func loaded_squares() -> Array:
	var squares := []
	for key: Vector3i in _loaded:
		if key.z == _plane:
			squares.append(Vector2i(key.x, key.y))
	squares.sort()
	return squares

func _build(square: Vector2i, plane: int, data: Dictionary) -> Node3D:
	var root := Node3D.new()
	root.name = "Square %d %d L%d" % [square.x, square.y, plane]
	root.position.y = TileSpace.plane_y(plane)
	var land := _tiles(square, data.rows, "dgcm", 0.0)
	if land != null:
		land.material_override = _land_material(square, data.rows)
		root.add_child(land)
	var water := _water(square, plane, data.rows)
	if water != null:
		root.add_child(water)
	for placed: Dictionary in data.objects:
		var def: Dictionary = library.object(placed.key)
		var model := Models.instance(def.get("model", ""))
		var holder := Node3D.new()
		if not String(def.get("name", "")).is_empty():
			holder.set_meta("target", {"kind": "object", "name": def.name, "examine": def.examine,
				"options": def.options, "level": 0, "id": def.id, "x": placed.x, "y": placed.y, "plane": plane})
		holder.position = TileSpace.to_flat(Vector2(placed.x, placed.y))
		holder.rotation.y = placed.rot * PI / 2.0
		holder.add_child(model)
		root.add_child(holder)
	return root

## One flat mesh over every tile whose letter is in `letters`, or null if there are none.
func _tiles(square: Vector2i, rows: PackedStringArray, letters: String, height: float) -> MeshInstance3D:
	var tiles := []
	for row in rows.size():
		for column in rows[row].length():
			if letters.contains(rows[row][column]):
				tiles.append(Vector2i(column, row))
	return _mesh(square, tiles, height)

## One flat mesh over these tiles of a square, given as (column, row) with rows running north to south, or null for none.
func _mesh(square: Vector2i, tiles: Array, height: float) -> MeshInstance3D:
	if tiles.is_empty():
		return null
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	for tile: Vector2i in tiles:
		var x := square.x * SQUARE + tile.x
		var y := square.y * SQUARE + SQUARE - 1 - tile.y
		var north_west := Vector3(x, height, -(y + 1))
		var south_east := Vector3(x + 1, height, -y)
		var north_east := Vector3(south_east.x, height, north_west.z)
		var south_west := Vector3(north_west.x, height, south_east.z)
		for corner: Vector3 in [north_west, north_east, south_east, north_west, south_east, south_west]:
			tool.set_normal(Vector3.UP)
			tool.set_tangent(Plane(1, 0, 0, 1))
			tool.add_vertex(corner)
	var mesh := MeshInstance3D.new()
	mesh.mesh = tool.commit()
	return mesh

## The water of a square, with the land tiles touching it (where the shore is drawn), and what the water shader needs to
## measure its distance from the shore: one texel a tile, `SHORE_MARGIN` tiles beyond the square on every side, read from
## the neighbouring squares so a join has no seam. Null when the square has no water.
func _water(square: Vector2i, plane: int, rows: PackedStringArray) -> MeshInstance3D:
	var known := {square: rows}
	var size := SQUARE + 2 * SHORE_MARGIN
	var wet := PackedByteArray()
	wet.resize(size * size)
	var any := false
	for ry in size:
		for cx in size:
			var x := square.x * SQUARE + cx - SHORE_MARGIN
			var y := square.y * SQUARE + SQUARE - 1 - (ry - SHORE_MARGIN)
			if _is_water(known, square, plane, x, y):
				wet[ry * size + cx] = 255
				if cx >= SHORE_MARGIN and cx < size - SHORE_MARGIN and ry >= SHORE_MARGIN and ry < size - SHORE_MARGIN:
					any = true
	if not any:
		return null
	var tiles := []
	for row in SQUARE:
		for column in SQUARE:
			var near := false
			for dy in range(-1, 2):
				for dx in range(-1, 2):
					near = near or wet[(row + SHORE_MARGIN + dy) * size + column + SHORE_MARGIN + dx] != 0
			if near:
				tiles.append(Vector2i(column, row))
	var water := _mesh(square, tiles, 0.004)
	var material := ShaderMaterial.new()
	material.shader = WATER_SHADER
	material.render_priority = -10  # behind other transparent things: labels, rings, fishing spots
	material.set_shader_parameter("noise", _noise())
	material.set_shader_parameter("shore", ImageTexture.create_from_image(Image.create_from_data(size, size, false, Image.FORMAT_R8, wet)))
	# World x and z of the mask's north-west corner.
	material.set_shader_parameter("shore_origin", Vector2(square.x * SQUARE - SHORE_MARGIN, -(square.y + 1) * SQUARE - SHORE_MARGIN))
	water.material_override = material
	return water

## Whether tile (x, y) is water. Where there is no map, or the square is not built that far, the nearest tile of this
## square decides, so the edge of the map is not a shore.
func _is_water(known: Dictionary, square: Vector2i, plane: int, x: int, y: int) -> bool:
	var at := Vector2i(floori(x / float(SQUARE)), floori(y / float(SQUARE)))
	if not known.has(at):
		var data: Dictionary = library.square(at, plane)
		known[at] = data.rows if not data.is_empty() else null
	if known[at] == null:
		return _is_water(known, square, plane, clampi(x, square.x * SQUARE, square.x * SQUARE + SQUARE - 1),
			clampi(y, square.y * SQUARE, square.y * SQUARE + SQUARE - 1))
	var rows: PackedStringArray = known[at]
	var row := SQUARE - 1 - posmod(y, SQUARE)
	var column := posmod(x, SQUARE)
	return row < rows.size() and column < rows[row].length() and rows[row][column] == Surfaces.ALL.water.letter

## The blending material for a square's land. Without the textures it falls back to flat dirt.
func _land_material(square: Vector2i, rows: PackedStringArray) -> Material:
	var blended := ["dirt", "gravel", "concrete", "grass"]  # the weight map's R, G, B, A
	for surface: String in blended:
		if Surfaces.texture(surface, "color") == null:
			return Surfaces.material("dirt")
	var weights := Image.create_empty(SQUARE, SQUARE, false, Image.FORMAT_RGBA8)
	weights.fill(Color(0, 0, 0, 0))
	for row in rows.size():
		for column in rows[row].length():
			for channel in blended.size():
				if rows[row][column] == Surfaces.ALL[blended[channel]].letter:
					var one := Color(0, 0, 0, 0)
					one[channel] = 1.0
					weights.set_pixel(column, row, one)
	var material := ShaderMaterial.new()
	material.shader = GROUND_SHADER
	material.set_shader_parameter("weights", ImageTexture.create_from_image(weights))
	material.set_shader_parameter("noise", _noise())
	for surface: String in blended:
		material.set_shader_parameter(surface + "_color", Surfaces.texture(surface, "color"))
		material.set_shader_parameter(surface + "_normal", Surfaces.texture(surface, "normalgl"))
		material.set_shader_parameter(surface + "_tint", Surfaces.ALL[surface].tint)
	material.set_shader_parameter("repeat_metres", Surfaces.REPEAT)
	material.set_shader_parameter("origin", Vector2(square.x * SQUARE, -(square.y + 1) * SQUARE))
	return material

func _noise() -> Texture2D:
	if _noise_texture == null:
		var noise := FastNoiseLite.new()
		noise.seed = 7
		noise.frequency = 0.03
		var image := noise.get_seamless_image(256, 256)
		image.generate_mipmaps()
		_noise_texture = ImageTexture.create_from_image(image)
	return _noise_texture
