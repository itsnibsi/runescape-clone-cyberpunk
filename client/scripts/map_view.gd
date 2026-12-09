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

## Squares each way from the player's that are drawn, and that are built ahead of time, a little each frame.
const VIEW := 1
const PRELOAD := 2
## Microseconds a frame may spend building ahead; one step may run over it.
const BUDGET_USEC := 3000

var _built := {}  # Vector3i (sx, sy, plane) -> Node3D, in the tree or waiting beside it
var _shown := {}  # Vector3i -> true, for those in the tree
var _jobs := {}  # Vector3i -> a half-built square: {input, root, step}
var _data := {}  # Vector3i -> the library's dictionary for it ({} where there is no map), read on the main thread
var _defs := {}  # object key -> its definition, with its loaded "scene"
var _ground: Material  # the blending ground material every square copies, or null without the textures
var _flat_ground: Material  # what is used then
var _targets := {}  # Vector3i -> Array of targets (see interaction.gd), for squares in the tree
var _centre: Variant = null  # Vector3i (sx, sy, plane)
var _plane := 0
var _noise_texture: Texture2D
## The longest single build step and the last square's attach, in microseconds, for the dev view and screenshots.
var worst_step_usec := 0
var last_attach_usec := 0

## Levels drawn when the player stands on `plane`.
static func planes_seen_from(plane: int) -> Array:
	return [plane] if plane < 0 else range(0, plane + 1)

## Show what surrounds `tile` on level `plane`, prepare what lies just beyond, and drop what is far. Call it every
## frame: that is when the building ahead happens.
func show_around(tile: Vector2i, plane := 0) -> void:
	if library == null:
		return
	var centre := Vector3i(floori(tile.x / float(SQUARE)), floori(tile.y / float(SQUARE)), plane)
	if centre == _centre:
		_build_ahead()
		return
	_centre = centre
	_plane = plane
	_prepare()
	var near := _around(centre, VIEW)
	var ahead := _around(centre, PRELOAD)
	for key: Vector3i in _shown.keys():
		if not near.has(key):
			remove_child(_built[key])
			_shown.erase(key)
			_targets.erase(key)
	for key: Vector3i in _built.keys():
		if not ahead.has(key) and not _shown.has(key):
			_built[key].free()
			_built.erase(key)
	for key: Vector3i in _jobs.keys():
		if not ahead.has(key):
			_drop(key)
	for key: Vector3i in near:
		if not _built.has(key) and not _square_data(key).is_empty():
			# Needed now: finish it at once.
			while not _step(key):
				pass
		if _built.has(key) and not _shown.has(key):
			var started := Time.get_ticks_usec()
			add_child(_built[key])
			_shown[key] = true
			_targets[key] = _targets_of(_built[key])
			last_attach_usec = Time.get_ticks_usec() - started
	for key: Vector3i in ahead:
		if not _built.has(key) and not _jobs.has(key) and not _square_data(key).is_empty():
			_jobs[key] = {}

## Keys of the squares within `reach` of `centre` on every level seen from its level.
func _around(centre: Vector3i, reach: int) -> Dictionary:
	var keys := {}
	for level: int in planes_seen_from(centre.z):
		for dx in range(-reach, reach + 1):
			for dy in range(-reach, reach + 1):
				keys[Vector3i(centre.x + dx, centre.y + dy, level)] = true
	return keys

## Spend this frame's budget on the squares waiting to be built.
func _build_ahead() -> void:
	var started := Time.get_ticks_usec()
	while not _jobs.is_empty() and Time.get_ticks_usec() - started < BUDGET_USEC:
		_step(_jobs.keys()[0])

## One piece of the work of building square `key` (its ground, its water, or some of what stands on it); true once it
## is built. Starts the job if there is none.
func _step(key: Vector3i) -> bool:
	if _built.has(key):
		return true
	var started := Time.get_ticks_usec()
	var job: Dictionary = _jobs.get(key, {})
	_jobs[key] = job
	if job.is_empty():
		job.input = _build_input(key)
		job.root = _new_root(job.input)
		job.step = 0
	elif job.step == 0:
		_add_land(job.root, job.input)
		job.step = 1
	elif job.step == 1:
		_add_water(job.root, job.input)
		job.step = 2
	else:
		var objects: Array = job.input.data.objects
		var first: int = job.step - 2
		for i in range(first, mini(first + 8, objects.size())):
			_add_object(job.root, job.input, objects[i])
		job.step += 8
		if first + 8 >= objects.size():
			_built[key] = job.root
			_jobs.erase(key)
	worst_step_usec = maxi(worst_step_usec, Time.get_ticks_usec() - started)
	return _built.has(key)

func _drop(key: Vector3i) -> void:
	var job: Dictionary = _jobs[key]
	if job.has("root"):
		job.root.free()
	_jobs.erase(key)

## Squares in the tree go with it; the ones beside it, built or half built, must be freed by hand.
func _exit_tree() -> void:
	for key: Vector3i in _jobs.keys():
		_drop(key)
	for key: Vector3i in _built.keys():
		if not _shown.has(key):
			_built[key].free()
			_built.erase(key)

## Whether every square that should be drawn or ready is; for tests.
func settled() -> bool:
	return _centre != null and _jobs.is_empty()

func _square_data(key: Vector3i) -> Dictionary:
	if not _data.has(key):
		_data[key] = library.square(Vector2i(key.x, key.y), key.z)
	return _data[key]

## Everything building square `key` needs: its data, the ground rows around it (for shores) and the definitions of
## what stands on it, with their models loaded. Empty when there is no such square.
func _build_input(key: Vector3i) -> Dictionary:
	var data := _square_data(key)
	if data.is_empty():
		return {}
	var rows := {}
	for dx in range(-1, 2):
		for dy in range(-1, 2):
			var near := _square_data(key + Vector3i(dx, dy, 0))
			rows[Vector2i(key.x + dx, key.y + dy)] = near.rows if not near.is_empty() else null
	for placed: Dictionary in data.objects:
		if not _defs.has(placed.key):
			var def: Dictionary = library.object(placed.key)
			def.scene = Models.scene(def.get("model", ""))
			_defs[placed.key] = def
	return {"square": Vector2i(key.x, key.y), "plane": key.z, "data": data, "rows": rows, "defs": _defs.duplicate()}

## Every named object in the shown squares of the player's own level.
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

## The shown squares of the player's own level, as Vector2i.
func loaded_squares() -> Array:
	var squares := []
	for key: Vector3i in _shown:
		if key.z == _plane:
			squares.append(Vector2i(key.x, key.y))
	squares.sort()
	return squares

func _new_root(input: Dictionary) -> Node3D:
	var root := Node3D.new()
	root.name = "Square %d %d L%d" % [input.square.x, input.square.y, input.plane]
	root.position.y = TileSpace.plane_y(input.plane)
	return root

func _add_land(root: Node3D, input: Dictionary) -> void:
	var land := _tiles(input.square, input.data.rows, "dgcm", 0.0)
	if land != null:
		land.material_override = _land_material(input.square, input.data.rows)
		root.add_child(land)

func _add_water(root: Node3D, input: Dictionary) -> void:
	var water := _water(input.square, input.rows)
	if water != null:
		root.add_child(water)

func _add_object(root: Node3D, input: Dictionary, placed: Dictionary) -> void:
	var def: Dictionary = input.defs[placed.key]
	var holder := Node3D.new()
	if not String(def.get("name", "")).is_empty():
		holder.set_meta("target", {"kind": "object", "name": def.name, "examine": def.examine,
			"options": def.options, "level": 0, "id": def.id, "x": placed.x, "y": placed.y, "plane": input.plane})
	holder.position = TileSpace.to_flat(Vector2(placed.x, placed.y))
	holder.rotation.y = placed.rot * PI / 2.0
	holder.add_child(Models.from_scene(def.scene, def.get("model", "")))
	root.add_child(holder)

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
func _water(square: Vector2i, known: Dictionary) -> MeshInstance3D:
	var rows: PackedStringArray = known[square]
	var size := SQUARE + 2 * SHORE_MARGIN
	var wet := PackedByteArray()
	wet.resize(size * size)
	var any := false
	for ry in size:
		for cx in size:
			var x := square.x * SQUARE + cx - SHORE_MARGIN
			var y := square.y * SQUARE + SQUARE - 1 - (ry - SHORE_MARGIN)
			if _is_water(known, square, x, y):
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

## Whether tile (x, y) is water. `known` holds the rows of this square and its eight neighbours (null where there is
## no map); where there is none, the nearest tile of this square decides, so the edge of the map is not a shore.
func _is_water(known: Dictionary, square: Vector2i, x: int, y: int) -> bool:
	var at := Vector2i(floori(x / float(SQUARE)), floori(y / float(SQUARE)))
	if known.get(at) == null:
		return _is_water(known, square, clampi(x, square.x * SQUARE, square.x * SQUARE + SQUARE - 1),
			clampi(y, square.y * SQUARE, square.y * SQUARE + SQUARE - 1))
	var rows: PackedStringArray = known[at]
	var row := SQUARE - 1 - posmod(y, SQUARE)
	var column := posmod(x, SQUARE)
	return row < rows.size() and column < rows[row].length() and rows[row][column] == Surfaces.ALL.water.letter

## Load what every square shares, once: the ground material and its textures, and the noise.
func _prepare() -> void:
	if _ground != null or _flat_ground != null:
		return
	var blended := ["dirt", "gravel", "concrete", "grass"]  # the weight map's R, G, B, A
	for surface: String in blended:
		if Surfaces.texture(surface, "color") == null:
			_flat_ground = Surfaces.material("dirt")
			_noise()
			return
	var material := ShaderMaterial.new()
	material.shader = GROUND_SHADER
	material.set_shader_parameter("noise", _noise())
	for surface: String in blended:
		material.set_shader_parameter(surface + "_color", Surfaces.texture(surface, "color"))
		material.set_shader_parameter(surface + "_normal", Surfaces.texture(surface, "normalgl"))
		material.set_shader_parameter(surface + "_tint", Surfaces.ALL[surface].tint)
	material.set_shader_parameter("repeat_metres", Surfaces.REPEAT)
	_ground = material

## The blending material for a square's land. Without the textures it falls back to flat dirt.
func _land_material(square: Vector2i, rows: PackedStringArray) -> Material:
	if _ground == null:
		return _flat_ground
	var blended := ["dirt", "gravel", "concrete", "grass"]
	var weights := Image.create_empty(SQUARE, SQUARE, false, Image.FORMAT_RGBA8)
	weights.fill(Color(0, 0, 0, 0))
	for row in rows.size():
		for column in rows[row].length():
			for channel in blended.size():
				if rows[row][column] == Surfaces.ALL[blended[channel]].letter:
					var one := Color(0, 0, 0, 0)
					one[channel] = 1.0
					weights.set_pixel(column, row, one)
	var material := _ground.duplicate() as ShaderMaterial
	material.set_shader_parameter("weights", ImageTexture.create_from_image(weights))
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
