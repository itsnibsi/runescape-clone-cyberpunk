extends Node3D
## Draws the world from map data: the map square the player is in and its eight neighbours.

const TileSpace := preload("res://scripts/tile_space.gd")
const Surfaces := preload("res://scripts/surfaces.gd")
const Models := preload("res://scripts/models.gd")
const SQUARE := 64
const GROUND_SHADER := preload("res://scripts/ground.gdshader")
const WATER_SHADER := preload("res://scripts/water.gdshader")

## A loaded `ContentLibrary`.
var library: RefCounted

var _loaded := {}  # Vector2i square -> Node3D
var _targets := {}  # Vector2i square -> Array of targets (see interaction.gd)
var _centre: Variant = null
var _noise_texture: Texture2D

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
			_targets.erase(square)
	for square: Vector2i in wanted:
		if not _loaded.has(square):
			var data: Dictionary = library.square(square)
			if not data.is_empty():
				_loaded[square] = _build(square, data)
				add_child(_loaded[square])
				_targets[square] = _targets_of(_loaded[square])

## Every named object in the loaded squares.
func targets() -> Array:
	var all := []
	for square: Vector2i in _targets:
		all.append_array(_targets[square])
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

func loaded_squares() -> Array:
	var squares := _loaded.keys()
	squares.sort()
	return squares

func _build(square: Vector2i, data: Dictionary) -> Node3D:
	var root := Node3D.new()
	root.name = "Square %d %d" % [square.x, square.y]
	var land := _tiles(square, data.rows, "dgcm", 0.0)
	if land != null:
		land.material_override = _land_material(square, data.rows)
		root.add_child(land)
	var water := _tiles(square, data.rows, Surfaces.ALL.water.letter, 0.004)
	if water != null:
		var ripples := ShaderMaterial.new()
		ripples.shader = WATER_SHADER
		ripples.set_shader_parameter("noise", _noise())
		water.material_override = ripples
		root.add_child(water)
	for placed: Dictionary in data.objects:
		var def: Dictionary = library.object(placed.key)
		var model := Models.instance(def.get("model", ""))
		var holder := Node3D.new()
		if not String(def.get("name", "")).is_empty():
			holder.set_meta("target", {"kind": "object", "name": def.name, "examine": def.examine,
				"options": def.options, "level": 0, "id": def.id, "x": placed.x, "y": placed.y})
		holder.position = TileSpace.to_world(Vector2(placed.x, placed.y))
		holder.rotation.y = placed.rot * PI / 2.0
		holder.add_child(model)
		root.add_child(holder)
	return root

## One flat mesh over every tile whose letter is in `letters`, or null if there are none.
func _tiles(square: Vector2i, rows: PackedStringArray, letters: String, height: float) -> MeshInstance3D:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	var tiles := 0
	for row in rows.size():
		var y := square.y * SQUARE + SQUARE - 1 - row  # rows run north to south
		for column in rows[row].length():
			if not letters.contains(rows[row][column]):
				continue
			tiles += 1
			var x := square.x * SQUARE + column
			var north_west := Vector3(x, height, -(y + 1))
			var south_east := Vector3(x + 1, height, -y)
			var north_east := Vector3(south_east.x, height, north_west.z)
			var south_west := Vector3(north_west.x, height, south_east.z)
			for corner: Vector3 in [north_west, north_east, south_east, north_west, south_east, south_west]:
				tool.set_normal(Vector3.UP)
				tool.set_tangent(Plane(1, 0, 0, 1))
				tool.add_vertex(corner)
	if tiles == 0:
		return null
	var mesh := MeshInstance3D.new()
	mesh.mesh = tool.commit()
	return mesh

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
