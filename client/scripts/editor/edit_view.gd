extends "res://scripts/map_view.gd"
## The world as the editor's document has it. `map_view.gd` builds a square once; `apply(delta)` patches what a Delta
## says changed, without building the square again.

const People := preload("res://scripts/editor/people.gd")
const Grid := preload("res://scripts/editor/grid_math.gd")
const WallLines := preload("res://scripts/editor/wall_lines.gd")
const Shapes := preload("res://scripts/editor/shapes.gd")
## Seconds between redraws of water and of batched things on reshaped ground, during a stroke.
const LAZY_SECONDS := 0.1
## Applying a Delta slower than this is reported, as `[hitch]` is.
const BUDGET_APPLY_MS := 8
const GHOSTED := 0.75
## How far outside a thing's box (metres) the pointer's own ray may pass and one beside it still meet the thing.
const NEAR_BOX := 0.4
const CELL := 8
const LAND := "dgcmap"

## Ground corners (in tiles) that moved, for what is drawn over the ground.
signal reshaped(corners: Array[Vector2i])

var doc: Object
## Set by the editor: the `EditorState`, for the stage being looked at.
var state: RefCounted
var lower_walls := false

var _nodes := {}  # uid -> Node3D, for what has a node of its own
var _info := {}  # uid -> {square: Vector3i, entry: Dictionary} of everything in a built square
var _shapes := {}  # uid -> `shapes.gd`, for the pointer; made when first asked for
var _cells := {}  # Vector3i -> [{box, uids}]: what stands on a square by blocks of `CELL` tiles, for the pointer
var _water_due := {}  # Vector3i -> true
var _batches_due := {}  # Vector3i -> {object key: true}
## The land of the squares edited so far, kept so that the next edit changes it rather than making it again:
## Vector3i -> {node, rows, vertices, normals, tangents, indices, weights: Image or null}.
var _land := {}
var _kept_heights := {}
var _wall_lines := {}  # Vector3i -> the strips of a built square's walls
var _wall_material: Material
var _lines_on := false
var _lines_level := 0
var _lazy_wait := 0.0
var last_apply_usec := 0

func _square_data(key: Vector3i) -> Dictionary:
	if not _data.has(key):
		_data[key] = doc.square(Vector2i(key.x, key.y), key.z)
		var data: Dictionary = _data[key]
		for kind: String in ["objects", "npcs", "items"]:
			for placed: Dictionary in data.get(kind, []):
				if placed.has("uid"):
					_info[placed.uid] = {"square": key, "entry": placed}
	return _data[key]

## Whether an entry is drawn as one of many in a `MultiMesh`. One with a condition has its own node, to be ghosted.
func _batched(placed: Dictionary) -> bool:
	return _defs.has(placed.key) and _defs[placed.key].get("parts") != null and not placed.has("var")

func _partition(job: Dictionary) -> void:
	var batches := {}
	var singles := []
	for placed: Dictionary in job.input.data.objects:
		if _batched(placed):
			if not batches.has(placed.key):
				batches[placed.key] = []
			batches[placed.key].append(placed)
		else:
			singles.append(placed)
	job.batches = batches
	job.singles = singles

func _plan(job: Dictionary) -> Array:
	var pieces := super(job)
	pieces.append(["people", _add_people.bind(job)])
	pieces.append(["walls", _draw_walls.bind(Vector3i(job.input.square.x, job.input.square.y, job.input.plane), job.root)])
	return pieces

func _add_people(job: Dictionary) -> void:
	for placed: Dictionary in job.input.data.get("npcs", []):
		_add_person(job.root, job.input.plane, placed, "npc")
	for placed: Dictionary in job.input.data.get("items", []):
		_add_person(job.root, job.input.plane, placed, "item")

func _add_object(root: Node3D, input: Dictionary, placed: Dictionary) -> void:
	super(root, input, placed)
	var holder: Node3D = root.get_child(root.get_child_count() - 1)
	_adopt(holder, placed)

func _add_batch(root: Node3D, input: Dictionary, key: String, places: Array) -> void:
	var before := root.get_child_count()
	super(root, input, key, places)
	for i in range(before, root.get_child_count()):
		root.get_child(i).set_meta("batch", key)
		root.get_child(i).visible = state == null or state.layers.shows(key)

func _add_person(root: Node3D, plane: int, placed: Dictionary, kind: String) -> void:
	var id: int = library.id_of(placed.key)
	var def: Dictionary = library.npc(id) if kind == "npc" else library.item(id)
	var holder := Node3D.new()
	holder.position = _person_at(kind, plane, placed)
	var model := People.make(def.get("model", ""))
	# Models face south as they are.
	model.rotation.y = def.get("facing", 0) * PI / 2.0
	holder.add_child(model)
	root.add_child(holder)
	_adopt(holder, placed)

## The editor shows everything, and pales what is not there at the stage being looked at.
func _follow_stage(_holder: Node3D) -> bool:
	return false

func _adopt(holder: Node3D, placed: Dictionary) -> void:
	if not placed.has("uid"):
		return
	holder.set_meta("uid", placed.uid)
	_nodes[placed.uid] = holder
	if state != null and not state.layers.shows(placed.key):
		holder.visible = false
	if state != null and not state.shown_at_stage(placed):
		_ghost(holder, GHOSTED)

func _ghost(node: Node, amount: float) -> void:
	if node is GeometryInstance3D:
		(node as GeometryInstance3D).transparency = amount
	for child in node.get_children():
		_ghost(child, amount)

## The node of `uid`, or null. The map view frees squares it has left behind without telling, so each is checked.
func _holder(uid: int) -> Node3D:
	var found: Variant = _nodes.get(uid)
	if is_instance_valid(found):
		return found
	_nodes.erase(uid)
	return null

## Draw what the layers say is shown.
func apply_layers() -> void:
	for uid: int in _nodes.keys():
		var holder := _holder(uid)
		if holder != null and _info.has(uid):
			holder.visible = state.layers.shows(_info[uid].entry.key)
	for key: Vector3i in _built:
		for child: Node in _built[key].get_children():
			if child.has_meta("batch"):
				child.visible = state.layers.shows(child.get_meta("batch"))
		_draw_walls(key, _built[key])

## Everything drawn on `level`.
func entries_on(level: int) -> Array:
	var out := []
	for uid: int in _info:
		if _info[uid].square.z == level:
			out.append(_info[uid].entry)
	return out

## The objects of a square, drawn or not.
func objects_on(key: Vector3i) -> Array:
	return _square_data(key).get("objects", [])

func restage() -> void:
	for uid: int in _nodes.keys():
		var holder := _holder(uid)
		if holder != null and _info.has(uid):
			_ghost(holder, 0.0 if state.shown_at_stage(_info[uid].entry) else GHOSTED)
	for key: Vector3i in _built:
		_draw_walls(key, _built[key])

## Walls down to the floor, to see into rooms.
func set_lower_walls(on: bool) -> void:
	lower_walls = on
	_cells.clear()
	for uid: int in _nodes.keys():
		var holder := _holder(uid)
		if holder != null and holder.has_meta("edge"):
			holder.scale.y = CUT_HEIGHT if on else 1.0

func _attach(key: Vector3i) -> void:
	super(key)
	if lower_walls:
		set_lower_walls(true)

## Free everything built, so the next `show_around` starts again from the document.
func forget() -> void:
	_defs.clear()
	for key: Vector3i in _jobs.keys():
		_drop(key)
	for key: Vector3i in _built.keys():
		if _shown.has(key):
			remove_child(_built[key])
		_finish_attach(key)
		_built[key].free()
	_built.clear()
	_shown.clear()
	_waiting.clear()
	_arriving.clear()
	_targets.clear()
	_walls.clear()
	_data.clear()
	_nodes.clear()
	_info.clear()
	_shapes.clear()
	_cells.clear()
	Shapes.forget_meshes()
	_water_due.clear()
	_batches_due.clear()
	_land.clear()
	_wall_lines.clear()
	_centre = null

# ---- the walls, from above ----

func _is_wall(key: String) -> bool:
	if not _defs.has(key):
		_load_def(key)
	return _defs[key].get("wall", false)

## Draw again the strips of the walls on square `key`, whose node is `root`.
func _draw_walls(key: Vector3i, root: Node3D) -> void:
	var walls := []
	for placed: Dictionary in _square_data(key).get("objects", []):
		if not _is_wall(placed.key) or (state != null and not state.layers.shows(placed.key)):
			continue
		var strength := 1.0 if state == null or state.shown_at_stage(placed) else 0.35
		walls.append([Vector2i(placed.x, placed.y), placed.rot, WallLines.style_of(placed.key, _defs[placed.key]), strength])
	var lines: Variant = _wall_lines.get(key)
	if not is_instance_valid(lines) or lines.get_parent() != root:
		if walls.is_empty():
			return
		if _wall_material == null:
			_wall_material = WallLines.material()
		lines = WallLines.new()
		lines.mesh = ArrayMesh.new()
		lines.material_override = _wall_material
		lines.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		lines.visible = _lines_on and key.z == _lines_level
		root.add_child(lines)
		_wall_lines[key] = lines
	lines.draw(walls, key.z)

## Show the walls of `level` as strips, or none of them.
func set_wall_lines(on: bool, level: int) -> void:
	if on == _lines_on and level == _lines_level:
		return
	_lines_on = on
	_lines_level = level
	for key: Vector3i in _wall_lines:
		if is_instance_valid(_wall_lines[key]):
			_wall_lines[key].visible = on and key.z == level

## For tests: how the wall on edge `rot` of `tile` is drawn from above, or "" where nothing is shown.
func wall_line(tile: Vector2i, rot: int) -> String:
	for key: Vector3i in _wall_lines:
		var lines: Variant = _wall_lines[key]
		if is_instance_valid(lines) and lines.visible and lines.edges.has(Vector3i(tile.x, tile.y, rot)):
			return lines.edges[Vector3i(tile.x, tile.y, rot)]
	return ""

# ---- patching ----

func apply(delta: Dictionary) -> void:
	var started := Time.get_ticks_usec()
	var old_rows := {}  # key -> the rows before, of squares whose ground changed
	for change: Dictionary in delta.squares:
		var key: Vector3i = change.square
		if _jobs.has(key):
			_drop(key)  # half built from what is no longer so
		_finish_attach(key)
		if change.ground:
			old_rows[key] = _data.get(key, {}).get("rows", PackedStringArray())
	# Everything that goes first, so a thing that moved between squares is not taken away where it arrived.
	var stale := {}  # square -> {object key: true} of the batches that lost or gained one
	var arriving := {}  # uid -> [square, entry] of everything that is somewhere after this
	for change: Dictionary in delta.squares:
		for entry: Dictionary in change.added:
			arriving[entry.uid] = [change.square, entry]
	var walls_due := {}  # squares whose walls came or went
	for change: Dictionary in delta.squares:
		if change.added.any(func(e: Dictionary) -> bool: return _is_wall(e.key)) \
				or Array(change.removed).any(func(u: int) -> bool: return _info.has(u) and _is_wall(_info[u].entry.key)):
			walls_due[change.square] = true
		for uid: int in change.removed:
			if not (arriving.has(uid) and _shift(uid, arriving[uid][0], arriving[uid][1])):
				_take_away(uid, stale)
	var unbuilt := false
	for change: Dictionary in delta.squares:
		var key: Vector3i = change.square
		_catch_up(key, change)
		var data := _square_data(key)
		if not _built.has(key):
			unbuilt = true
			continue
		if data.is_empty():
			_unbuild(key)
			continue
		if change.heights:
			_reshape(key)
		if change.ground:
			_redo_ground(key)
			_water_around(key, old_rows[key])
		_put_in(key, change.added, stale)
		if walls_due.has(key):
			_draw_walls(key, _built[key])
	for key: Vector3i in stale:
		_rebuild_batches(key, stale[key])
	if unbuilt:
		_centre = null  # have `show_around` queue whatever is new
	last_apply_usec = Time.get_ticks_usec() - started
	if last_apply_usec > BUDGET_APPLY_MS * 1000 and OS.is_debug_build():
		print("[hitch] editor apply: %.1f ms (%d squares)" % [last_apply_usec / 1000.0, delta.squares.size()])

## Bring the data kept of square `key` up to the document. Reading a whole square again costs milliseconds in a full
## one, so only new ground does that; things that came and went are changed in what is kept.
func _catch_up(key: Vector3i, change: Dictionary) -> void:
	_cells.erase(key)
	for entry: Dictionary in change.added:
		if _holder(entry.uid) == null:
			_shapes.erase(entry.uid)
	var data: Dictionary = _data.get(key, {})
	if data.is_empty() or change.ground:
		_data.erase(key)
		return
	if change.added.is_empty() and change.removed.is_empty():
		return
	var gone := {}
	for uid: int in change.removed:
		gone[uid] = true
	for entry: Dictionary in change.added:
		gone[entry.uid] = true
	for kind: String in ["objects", "npcs", "items"]:
		data[kind] = data[kind].filter(func(placed: Dictionary) -> bool: return not gone.has(placed.uid))
	for entry: Dictionary in change.added:
		# One that was moved has its entry already.
		var placed: Dictionary = _info[entry.uid].entry if _holder(entry.uid) != null else _placed(entry)
		data[entry.kind + "s"].append(placed)
		_info[entry.uid] = {"square": key, "entry": placed}

## A Delta's entry as `square()` gives it.
static func _placed(entry: Dictionary) -> Dictionary:
	var placed := entry.duplicate()
	placed.x = entry.tile.x
	placed.y = entry.tile.y
	return placed

## Something that only went elsewhere keeps its node: making a model anew costs far more than moving it. False if it has
## to be made again: it has no node of its own, is another thing now, or goes to a square that is not drawn.
func _shift(uid: int, key: Vector3i, entry: Dictionary) -> bool:
	var known: Dictionary = _info.get(uid, {})
	var holder := _holder(uid)
	if holder == null or known.is_empty() or known.square != key or not _built.has(key):
		return false
	for field: String in ["key", "var", "from", "until"]:
		if known.entry.get(field) != entry.get(field):
			return false
	var placed := _placed(entry)
	if entry.kind == "object":
		var lift := TileSpace.ground(Vector2(placed.x + 0.5, placed.y + 0.5)) if key.z >= 0 else 0.0
		holder.transform = standing(placed, lift)
		if holder.has_meta("edge"):
			holder.set_meta("edge", Cutaway.edge(placed.x, placed.y, placed.rot))
			if lower_walls:
				holder.scale.y = CUT_HEIGHT
		if holder.has_meta("target"):
			holder.get_meta("target").merge({"x": placed.x, "y": placed.y}, true)
	else:
		holder.position = _person_at(entry.kind, key.z, placed)
	_info[uid] = {"square": key, "entry": placed}
	var shape: Shapes = _shapes.get(uid)
	if shape != null and not (holder.is_inside_tree() and shape.follow(holder)):
		_shapes.erase(uid)
	return true

func _person_at(kind: String, plane: int, placed: Dictionary) -> Vector3:
	var id: int = library.id_of(placed.key)
	var def: Dictionary = library.npc(id) if kind == "npc" else library.item(id)
	var size: int = def.get("size", 1)
	var at := Vector2(placed.x, placed.y) + Vector2.ONE * ((size - 1) / 2.0)
	return TileSpace.to_flat(at, TileSpace.ground(at + Vector2(0.5, 0.5)) if plane >= 0 else 0.0)

func _take_away(uid: int, stale: Dictionary) -> void:
	var known: Dictionary = _info.get(uid, {})
	_info.erase(uid)
	_shapes.erase(uid)
	var holder := _holder(uid)
	if holder != null:
		_nodes.erase(uid)
		holder.free()
	elif not known.is_empty() and _built.has(known.square) and _defs.has(known.entry.key):
		_note_batch(stale, known.square, known.entry.key)  # made again without it, once all squares are read

## Make the things `added` to square `key`.
func _put_in(key: Vector3i, added: Array, stale: Dictionary) -> void:
	var root: Node3D = _built[key]
	for entry: Dictionary in added:
		if _holder(entry.uid) != null:
			continue  # it was moved, not made again
		var placed := _placed(entry)
		_info[entry.uid] = {"square": key, "entry": placed}
		if entry.kind != "object":
			_add_person(root, key.z, placed, entry.kind)
			continue
		if not _defs.has(entry.key):
			_load_def(entry.key)
		if _batched(placed):
			_note_batch(stale, key, entry.key)
		else:
			_add_object(root, {"defs": _defs, "plane": key.z}, placed)
			var made := _holder(entry.uid)
			if lower_walls and made != null and made.has_meta("edge"):
				made.scale.y = CUT_HEIGHT

static func _note_batch(stale: Dictionary, key: Vector3i, model_key: String) -> void:
	if not stale.has(key):
		stale[key] = {}
	stale[key][model_key] = true

func _rebuild_batches(key: Vector3i, model_keys: Dictionary) -> void:
	if not _built.has(key):
		return
	var root: Node3D = _built[key]
	for child: Node in root.get_children():
		if child.has_meta("batch") and model_keys.has(child.get_meta("batch")):
			child.free()
	var places := {}
	for placed: Dictionary in _square_data(key).get("objects", []):
		if model_keys.has(placed.key) and _batched(placed):
			places.get_or_add(placed.key, []).append(placed)
	for model_key: String in places:
		_add_batch(root, {"defs": _defs, "plane": key.z}, model_key, places[model_key])

func _unbuild(key: Vector3i) -> void:
	var root: Node3D = _built[key]
	for child: Node in root.get_children():
		if child.has_meta("uid"):
			_nodes.erase(child.get_meta("uid"))
	if _shown.has(key):
		remove_child(root)
	root.free()
	for table: Dictionary in [_built, _shown, _targets, _walls, _land, _wall_lines]:
		table.erase(key)
	_waiting.erase(key)

func _remove_kind(root: Node3D, kind: String) -> bool:
	var found := false
	for child: Node in root.get_children():
		if child.get_meta("render_kind", "") == kind:
			child.free()
			found = true
	return found

# ---- the land ----

## Bring the land of square `key` up to date: the `corners` that moved, and the ground where its rows differ.
func _redo_ground(key: Vector3i, corners: Array[Vector2i] = []) -> void:
	if not _built.has(key) or _square_data(key).is_empty():
		return
	_prepare()
	var land: Dictionary = _land.get(key, {})
	if land.is_empty() or not is_instance_valid(land.node) or land.node.get_parent() != _built[key]:
		_make_land(key)
		return
	var changed := _move_corners(key, land, corners)
	if _repaint(key, land) or changed:
		_mesh_land(land)

## The first edit of a square: its land anew, as a grid of corners whatever its shape, and kept.
func _make_land(key: Vector3i) -> void:
	var rows: PackedStringArray = _square_data(key).rows
	var square := Vector2i(key.x, key.y)
	var job := {"input": {"square": square}, "scratch": {}}
	_hills_heights(job)
	_hills_vertices(job)
	var vertices: PackedVector3Array = job.scratch.vertices
	var normals: PackedVector3Array = job.scratch.normals
	if key.z < 0:
		for i in vertices.size():
			vertices[i].y = 0.0
			normals[i] = Vector3.UP
	var tangents := PackedFloat32Array()
	tangents.resize(vertices.size() * 4)
	for i in vertices.size():
		tangents[i * 4] = 1.0
		tangents[i * 4 + 3] = 1.0
	var node := MeshInstance3D.new()
	node.mesh = ArrayMesh.new()
	node.material_override = _land_material(square, rows)
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	node.set_meta("render_kind", "terrain")
	var weights: Image = null
	var material := node.material_override as ShaderMaterial
	if material != null and not AreaLook.is_studio_square(square):
		weights = (material.get_shader_parameter("weights") as Texture2D).get_image()
	var land := {"node": node, "rows": rows, "vertices": vertices, "normals": normals, "tangents": tangents,
		"indices": _land_indices(rows), "weights": weights}
	_land[key] = land
	_mesh_land(land)
	_remove_kind(_built[key], "terrain")
	_built[key].add_child(node)

func _land_indices(rows: PackedStringArray) -> PackedInt32Array:
	var indices := PackedInt32Array()
	for row in rows.size():
		var line := rows[row]
		for column in line.length():
			if not LAND.contains(line[column]):
				continue
			var sw := (SQUARE - 1 - row) * SIDE + column
			var nw := sw + SIDE
			indices.append_array([nw, nw + 1, sw + 1, nw, sw + 1, sw])
	return indices

func _mesh_land(land: Dictionary) -> void:
	var mesh: ArrayMesh = land.node.mesh
	mesh.clear_surfaces()
	if land.indices.is_empty():
		return
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = land.vertices
	arrays[Mesh.ARRAY_NORMAL] = land.normals
	arrays[Mesh.ARRAY_TANGENT] = land.tangents
	arrays[Mesh.ARRAY_INDEX] = land.indices
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)

## Give the vertices at `corners` their height, and them and those beside them their slope. True if any is on `key`.
func _move_corners(key: Vector3i, land: Dictionary, corners: Array[Vector2i]) -> bool:
	if key.z < 0 or corners.is_empty():
		return false
	var origin := Vector2i(key.x, key.y) * SQUARE
	var vertices: PackedVector3Array = land.vertices
	var normals: PackedVector3Array = land.normals
	var any := false
	for corner: Vector2i in corners:
		for step: Vector2i in [Vector2i.ZERO, Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
			var at := corner + step
			var local := at - origin
			if local.x < 0 or local.y < 0 or local.x >= SIDE or local.y >= SIDE:
				continue
			var i := local.y * SIDE + local.x
			vertices[i].y = TileSpace.corner(at.x, at.y)
			normals[i] = Vector3(TileSpace.corner(at.x - 1, at.y) - TileSpace.corner(at.x + 1, at.y), 2.0,
				TileSpace.corner(at.x, at.y + 1) - TileSpace.corner(at.x, at.y - 1)).normalized()
			any = true
	land.vertices = vertices
	land.normals = normals
	return any

## Take the square's new rows into the weights of its material. True if tiles gained or lost ground, so that the mesh
## has to follow.
func _repaint(key: Vector3i, land: Dictionary) -> bool:
	var rows: PackedStringArray = _square_data(key).rows
	var before: PackedStringArray = land.rows
	if rows == before:
		return false
	land.rows = rows
	var remesh := false
	var repainted := false
	var weights: Image = land.weights
	var channels := {}
	for channel in 4:
		channels[Surfaces.ALL[["dirt", "gravel", "concrete", "grass"][channel]].letter] = channel
	for row in rows.size():
		if rows[row] == before[row]:
			continue
		for column in rows[row].length():
			var letter := rows[row][column]
			if letter == before[row][column]:
				continue
			remesh = remesh or LAND.contains(letter) != LAND.contains(before[row][column])
			if weights != null:
				var weight := Color(0, 0, 0, 0)
				if channels.has(letter):
					weight[channels[letter]] = 1.0
				weights.set_pixel(column, row, weight)
				repainted = true
	if repainted:
		((land.node.material_override as ShaderMaterial).get_shader_parameter("weights") as ImageTexture).update(weights)
	if remesh:
		land.indices = _land_indices(rows)
	return remesh

# ---- water, heights ----

## Redraw soon the water the change of rows from `before` touches: none unless a tile became or stopped being water,
## and a neighbour's only if that tile is near enough the edge for its shore.
func _water_around(key: Vector3i, before: PackedStringArray) -> void:
	var rows: PackedStringArray = _square_data(key).get("rows", PackedStringArray())
	var water: String = Surfaces.ALL.water.letter
	for row in rows.size():
		if row < before.size() and rows[row] == before[row]:
			continue
		for column in rows[row].length():
			var was := row < before.size() and before[row][column] == water
			if (rows[row][column] == water) == was:
				continue
			var east := -1 if column < SHORE_MARGIN else (1 if column >= SQUARE - SHORE_MARGIN else 0)
			var north := 1 if row < SHORE_MARGIN else (-1 if row >= SQUARE - SHORE_MARGIN else 0)
			for dx: int in [0, east]:
				for dy: int in [0, north]:
					_water_due[key + Vector3i(dx, dy, 0)] = true

func _redo_water(key: Vector3i) -> void:
	if not _built.has(key) or _square_data(key).is_empty():
		return
	_remove_kind(_built[key], "water")
	var job := {"input": _build_input(key), "root": _built[key], "scratch": {}}
	_water_wet(job)
	_water_runs(job)
	_water_finish(job)

## Take the square's new corner heights, then move the land of every square that shows them and re-lift what stands on
## the tiles that changed.
func _reshape(key: Vector3i) -> void:
	var square := Vector2i(key.x, key.y)
	var before: PackedFloat32Array = TileSpace.heights.get(square, PackedFloat32Array())
	var after: PackedFloat32Array = doc.heights(square)
	var corners: Array[Vector2i] = []
	var tiles := {}
	var west := false
	var south := false
	var east := false
	var north := false
	for i in SQUARE * SQUARE:
		if (0.0 if before.is_empty() else before[i]) == (0.0 if after.is_empty() else after[i]):
			continue
		var x := i % SQUARE
		var y := i / SQUARE
		var corner := square * SQUARE + Vector2i(x, y)
		corners.append(corner)
		for step: Vector2i in [Vector2i.ZERO, Vector2i(1, 0), Vector2i(0, 1), Vector2i(1, 1)]:
			tiles[corner - step] = true
		west = west or x <= 1
		east = east or x >= SQUARE - 1
		south = south or y <= 1
		north = north or y >= SQUARE - 1
	if after.is_empty():
		TileSpace.heights.erase(square)
	else:
		TileSpace.heights[square] = after
		for height: float in after:
			TileSpace.lowest = minf(TileSpace.lowest, height)
	TileSpace.hilly = not TileSpace.heights.is_empty()
	var shared: Array[Vector2i] = [Vector2i.ZERO]
	for side: Array in [[west, Vector2i(-1, 0)], [east, Vector2i(1, 0)], [south, Vector2i(0, -1)], [north, Vector2i(0, 1)]]:
		if side[0]:
			shared.append(side[1])
	if west and south:
		shared.append(Vector2i(-1, -1))
	for step: Vector2i in shared:
		var other := key + Vector3i(step.x, step.y, 0)
		if not _built.has(other):
			continue
		_redo_ground(other, corners)
		_lift(other, tiles)
		var lines: Variant = _wall_lines.get(other)
		if is_instance_valid(lines) and lines.forget(tiles):
			_draw_walls(other, _built[other])
		_cells.erase(other)
		for placed: Dictionary in _square_data(other).get("objects", []):
			if tiles.has(Vector2i(placed.x, placed.y)) and _batched(placed):
				_shapes.erase(placed.uid)
				_note_batch(_batches_due, other, placed.key)
	reshaped.emit(corners)

## The heights as edited, to be put back after the game has had `TileSpace` to itself.
func keep_heights() -> void:
	_kept_heights = TileSpace.heights.duplicate()

func restore_heights() -> void:
	TileSpace.heights = _kept_heights.duplicate()
	TileSpace.hilly = not TileSpace.heights.is_empty()

func _lift(key: Vector3i, tiles: Dictionary) -> void:
	if key.z < 0:
		return
	for child: Node in _built[key].get_children():
		if child.has_meta("uid") and _info.has(child.get_meta("uid")):
			var placed: Dictionary = _info[child.get_meta("uid")].entry
			if tiles.has(Vector2i(placed.x, placed.y)):
				child.position.y = TileSpace.ground(Vector2(placed.x + 0.5, placed.y + 0.5))

## One put-off redraw a frame, each round of them at most every `LAZY_SECONDS`.
func _process(delta: float) -> void:
	_lazy_wait -= delta
	if _lazy_wait > 0.0 or (_water_due.is_empty() and _batches_due.is_empty()):
		return
	if not _water_due.is_empty():
		var key: Vector3i = _water_due.keys()[0]
		_water_due.erase(key)
		_redo_water(key)
	else:
		var key: Vector3i = _batches_due.keys()[0]
		_rebatch(key)
	if _water_due.is_empty() and _batches_due.is_empty():
		_lazy_wait = LAZY_SECONDS

func _rebatch(key: Vector3i) -> void:
	_rebuild_batches(key, _batches_due[key])
	_batches_due.erase(key)

## Do all the redraws put off during a stroke.
func flush() -> void:
	_lazy_wait = LAZY_SECONDS
	for key: Vector3i in _water_due:
		_redo_water(key)
	_water_due.clear()
	for key: Vector3i in _batches_due.keys():
		_rebatch(key)

# ---- looking things up ----

## The shape of `uid` as it is drawn, or null for what is not.
func _shape(uid: int) -> Shapes:
	if not _info.has(uid):
		return null
	var placed: Dictionary = _info[uid].entry
	var key: Vector3i = _info[uid].square
	if not _shown.has(key):
		return null
	var holder := _holder(uid)
	var known: Shapes = _shapes.get(uid)
	if known != null and known.holds_for(holder):
		return known
	var made: Shapes = null
	if holder != null:
		if holder.is_inside_tree():
			made = Shapes.of_holder(holder)
	elif _defs.has(placed.key) and _batched(placed):
		var lift := TileSpace.ground(Vector2(placed.x + 0.5, placed.y + 0.5)) if key.z >= 0 else 0.0
		made = Shapes.of_parts(_defs[placed.key].parts, _built[key].global_transform * standing(placed, lift))
	_shapes[uid] = made
	return made

## What is kept of a drawn thing (`{key, x, y, rot, ...}`), without asking the document; empty if it is not drawn.
func entry_of(uid: int) -> Dictionary:
	return _info[uid].entry if _info.has(uid) else {}

## The box round the drawn thing of `uid`, or an empty one for what is not built.
func box_of(uid: int) -> AABB:
	var shape := _shape(uid)
	return shape.box if shape != null else AABB()

## The things of a shown square in blocks, each with the box round them all, so that a ray tries few of them.
func _cells_of(key: Vector3i) -> Array:
	if _cells.has(key):
		return _cells[key]
	var cells := {}
	var data := _square_data(key)
	for kind: String in ["objects", "npcs", "items"]:
		for placed: Dictionary in data.get(kind, []):
			var shape := _shape(placed.uid) if placed.has("uid") else null
			if shape == null or shape.box.size == Vector3.ZERO:
				continue
			var at := Vector2i(placed.x / CELL, placed.y / CELL)
			if cells.has(at):
				cells[at].box = cells[at].box.merge(shape.box)
				cells[at].uids.append(placed.uid)
			else:
				cells[at] = {"box": shape.box, "uids": [placed.uid]}
	if not _arriving.has(key):  # else more of it is still to come
		_cells[key] = cells.values()
	return cells.values()

## Everything on `plane` whose surface a ray meets, nearest first. `rays` is [[from, along], ...]: what the first meets
## comes before what only the others, a few pixels off, do.
func under_rays(rays: Array, plane: int) -> PackedInt64Array:
	var found := []  # [which ray, distance, uid]
	var from: Vector3 = rays[0][0]
	var along: Vector3 = rays[0][1]
	for key: Vector3i in _shown:
		if key.z != plane:
			continue
		for cell: Dictionary in _cells_of(key):
			if cell.box.grow(NEAR_BOX).intersects_ray(from, along) == null:
				continue
			for uid: int in cell.uids:
				var shape := _shape(uid)
				if shape == null or shape.box.grow(NEAR_BOX).intersects_ray(from, along) == null:
					continue
				for i in rays.size():
					var away := shape.distance(rays[i][0], rays[i][1])
					if away < INF:
						found.append([mini(i, 1), away, uid])
						break
	found.sort()
	return PackedInt64Array(found.map(func(f: Array) -> int: return f[2]))

## For tests: how many things on built squares have a node of their own, and whether `uid` does.
func node_count() -> int:
	return _nodes.keys().filter(func(uid: int) -> bool: return _holder(uid) != null).size()

func has_node_for(uid: int) -> bool:
	return _holder(uid) != null

func drawn_tile(uid: int) -> Variant:
	var holder := _holder(uid)
	return TileSpace.to_tile(holder.position) if holder != null else null
