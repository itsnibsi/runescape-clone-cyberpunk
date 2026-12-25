extends Node3D
## Draws the world from map data: the map square the player is in and its eight neighbours, on the player's level
## (`plane`). Above ground the levels under it are drawn too, so an upper floor looks down on the street; below ground
## only the player's own level is.

const TileSpace := preload("res://scripts/tile_space.gd")
const Surfaces := preload("res://scripts/surfaces.gd")
const AreaLook := preload("res://scripts/area_look.gd")
const Models := preload("res://scripts/models.gd")
const Cutaway := preload("res://scripts/cutaway.gd")
## How much of a wall stays standing when it is cut away.
const CUT_HEIGHT := 0.12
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
## The same while squares in view are still missing (after arriving somewhere new).
const OWED_BUDGET_USEC := 8000
## A frame's share for loading models nothing is waiting for yet, and how many files may be read at once.
const WARM_BUDGET_USEC := 1500
const WARM_AT_ONCE := 4
## Children of a square left behind that are freed in one frame; a whole square at once took up to 18 ms.
const FREE_CHUNK := 100
## Frames left alone after a square is put in the tree. The renderer pays for a new square over more than one frame, and
## squares attached back to back after a jump stacked into 40 to 50 ms frames.
const ATTACH_GAP := 2
## Children of a square put in the tree in one frame. A whole town square at once took 15 ms and more.
const ATTACH_CHUNK := 120

var _built := {}  # Vector3i (sx, sy, plane) -> Node3D, in the tree or waiting beside it
var _shown := {}  # Vector3i -> true, for those in the tree
var _waiting: Array[Vector3i] = []  # built squares to put in the tree, one at a time, `ATTACH_GAP` frames apart
var _attach_wait := 0
## Vector3i -> Array of a shown square's children that are not in it yet: a square goes into the tree a slice at a time.
var _arriving := {}
var _stale: Array[Node3D] = []  # squares left far behind, to free one a frame
var _jobs := {}  # Vector3i -> a half-built square: {input, root, step}
var _data := {}  # Vector3i -> the library's dictionary for it ({} where there is no map), read on the main thread
var _defs := {}  # object key -> its definition, with its loaded "scene"
var _ground: Material  # the blending ground material every square copies, or null without the textures
var _flat_ground: Material  # what is used then
var _targets := {}  # Vector3i -> Array of targets (see interaction.gd), for squares in the tree
var _centre: Variant = null  # Vector3i (sx, sy, plane)
var _solids := {}  # Vector3i square key -> the footprints (Rect2, in tiles) of wide things as solid as a wall, below ground
var _walls := {}  # Vector3i square key -> {edge (see cutaway.gd) -> holder node}, for squares in the tree
var _cut_for: Array = []  # what the walls were last lowered for
var _plane := 0
var _warm: Array = []  # object keys whose models are still to be loaded ahead of need
var _warm_listed := false
var _warming := {}  # model file -> the object keys waiting for it to be read, off the main thread
var _warm_ready: Array = []  # [object key, scene] read and not yet planned
var _prepared: Variant = null  # Vector3i (sx, sy, plane): a place being built before the player is moved there
var _prepared_keys := {}  # Vector3i -> true, its squares in view; kept from the cleanup below until then
var _near := {}  # Vector3i -> true, the squares in view around the centre
var _noise_texture: Texture2D
## The longest single build step and the last square's attach, in microseconds, for the dev view and screenshots.
var worst_step_usec := 0
var last_attach_usec := 0
## Set by the route profile: every build step as {kind, us}, for finding what makes a frame long.
var step_log: Array = []
var log_steps := false

func _note(kind: String, started: int) -> void:
	if log_steps:
		step_log.append({"kind": kind, "us": Time.get_ticks_usec() - started})

## What a built square costs the renderer: meshes, lights, shadow casters and nodes.
func square_stats() -> Dictionary:
	var stats := {"meshes": 0, "lights": 0, "casters": 0, "nodes": 0, "batches": 0, "batched": 0, "models": {}}
	for root: Node3D in _built.values():
		_count(root, stats)
		for holder: Node in root.get_children():
			for model: Node in holder.get_children():
				var found := {"meshes": 0, "lights": 0, "casters": 0, "nodes": 0, "batches": 0, "batched": 0}
				_count(model, found)
				var entry: Dictionary = stats.models.get(model.scene_file_path, {"placed": 0, "meshes": 0, "casters": 0})
				entry.placed += 1
				entry.meshes += found.meshes
				entry.casters += found.casters
				stats.models[model.scene_file_path] = entry
	return stats

func _count(node: Node, stats: Dictionary) -> void:
	stats.nodes += 1
	if node is MeshInstance3D:
		stats.meshes += 1
		if (node as MeshInstance3D).cast_shadow != GeometryInstance3D.SHADOW_CASTING_SETTING_OFF:
			stats.casters += 1
	elif node is MultiMeshInstance3D:
		stats.batches += 1
		stats.batched += (node as MultiMeshInstance3D).multimesh.instance_count
		if (node as MultiMeshInstance3D).cast_shadow != GeometryInstance3D.SHADOW_CASTING_SETTING_OFF:
			stats.casters += 1
	elif node is Light3D:
		stats.lights += 1
	for child in node.get_children():
		_count(child, stats)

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
		for key: Vector3i in _near:
			if _built.has(key) and not _shown.has(key) and not _waiting.has(key):
				_waiting.append(key)
		_attach_wait -= 1
		if not _arriving.is_empty():
			_attach_more()
		elif not _waiting.is_empty() and _attach_wait < 0:
			_attach(_waiting.pop_front())
			_attach_wait = ATTACH_GAP
		elif not _stale.is_empty() and _waiting.is_empty():
			_free_some()
		else:
			_build_ahead()
		return
	# Walking into the next square, what comes into view is a square away, in the haze: it can arrive over a few frames.
	# Arriving anywhere else, only the square you stand on has to be there at once; the rest of what is in view is
	# built over the next frames, nearest first, and comes in as it is done.
	var walked: bool = _centre != null and centre.z == _centre.z and absi(centre.x - _centre.x) <= 1 and absi(centre.y - _centre.y) <= 1
	# Moved somewhere other than the place announced: what was built for it is no use.
	if _prepared != null and not walked and centre != _prepared:
		cancel_prepare()
	_centre = centre
	_plane = plane
	_prepare()
	var near := _around(centre, VIEW)
	_near = near
	var ahead := _around(centre, PRELOAD)
	var keep := ahead.duplicate()
	keep.merge(_prepared_keys)
	if _prepared != null and centre.z == _prepared.z and absi(centre.x - _prepared.x) <= 1 and absi(centre.y - _prepared.y) <= 1:
		_prepared = null  # arrived: it is the place in view now
		_prepared_keys = {}
	for key: Vector3i in _shown.keys():
		if not near.has(key):
			remove_child(_built[key])
			_finish_attach(key)
			_shown.erase(key)
			_targets.erase(key)
			_walls.erase(key)
			_solids.erase(key)
	for key: Vector3i in _built.keys():
		if not keep.has(key) and not _shown.has(key):
			_stale.append(_built[key])
			_built.erase(key)
	for key: Vector3i in _jobs.keys():
		if not keep.has(key):
			_drop(key)
	_waiting.clear()
	for key: Vector3i in near:
		if not _built.has(key) and not _square_data(key).is_empty():
			if walked or key == centre:
				# Needed now: finish it at once.
				while not _step(key):
					pass
			elif not _jobs.has(key):
				_jobs[key] = {}
		if _built.has(key) and not _shown.has(key):
			if walked or key != centre:
				_waiting.append(key)
			else:
				_attach(key)
				_finish_attach(key)  # the square we stand on is wanted whole
	for key: Vector3i in ahead:
		if not _built.has(key) and not _jobs.has(key) and not _square_data(key).is_empty():
			_jobs[key] = {}

func _attach(key: Vector3i) -> void:
	var started := Time.get_ticks_usec()
	var root: Node3D = _built[key]
	var walls := {}
	var children := root.get_children()
	for holder: Node in children:
		if holder.has_meta("edge"):
			walls[holder.get_meta("edge")] = holder
			holder.scale.y = 1.0
	_walls[key] = walls
	_solids[key] = root.get_meta("solids", [])
	if children.size() > ATTACH_CHUNK:
		var later := children.slice(ATTACH_CHUNK)
		for i in range(later.size() - 1, -1, -1):
			root.remove_child(later[i])
		_arriving[key] = later
	add_child(root)
	_shown[key] = true
	# What can be clicked is read from where things stand in the tree, so a sliced square offers it once it is whole.
	_targets[key] = [] if _arriving.has(key) else _targets_of(root)
	_cut_for = []
	last_attach_usec = Time.get_ticks_usec() - started
	_note("attach", started)

## Put the next slice of an arriving square into it.
func _attach_more() -> void:
	var started := Time.get_ticks_usec()
	var key: Vector3i = _arriving.keys()[0]
	var later: Array = _arriving[key]
	var root: Node3D = _built[key]
	for child: Node in later.slice(0, ATTACH_CHUNK):
		root.add_child(child)
	if later.size() > ATTACH_CHUNK:
		_arriving[key] = later.slice(ATTACH_CHUNK)
	else:
		_arriving.erase(key)
		_targets[key] = _targets_of(root)
	_note("attach", started)

## Put all that is left of square `key` into it at once.
func _finish_attach(key: Vector3i) -> void:
	if not _arriving.has(key):
		return
	for child: Node in _arriving[key]:
		_built[key].add_child(child)
	_arriving.erase(key)
	if _shown.has(key) and _built[key].is_inside_tree():
		_targets[key] = _targets_of(_built[key])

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
	var budget := OWED_BUDGET_USEC if _owes_view() or _prepared_left() > 0 else BUDGET_USEC
	while not _jobs.is_empty() and Time.get_ticks_usec() - started < budget:
		_step(_next_job())
	if _jobs.is_empty():
		_warm_models(started, budget)

## Load the models of every kind of object, a few a frame while no square is waiting, so that a first sight of one (after
## arriving somewhere new) costs nothing. Each is 3 to 12 ms, which would otherwise land in the arrival frame.
func _warm_models(started: int, budget: int) -> void:
	if not _warm_listed:
		_warm_listed = true
		_warm = Array(library.object_keys())
	# Nothing waits for these, so they get a small share of the frame: the file is read on a loading thread, and only
	# planning how to draw it is done here.
	budget = mini(budget, WARM_BUDGET_USEC)
	for path: String in _warming.keys():
		if ResourceLoader.load_threaded_get_status(path) == ResourceLoader.THREAD_LOAD_IN_PROGRESS:
			continue
		var scene := ResourceLoader.load_threaded_get(path)
		for object_key: String in _warming[path]:
			_warm_ready.append([object_key, scene])  # holds the scene until its definitions have it
		_warming.erase(path)
	while not _warm_ready.is_empty() and Time.get_ticks_usec() - started < budget:
		var next: Array = _warm_ready.pop_back()
		if not _defs.has(next[0]):
			var began := Time.get_ticks_usec()
			_load_def(next[0])
			_note("warm", began)
	while not _warm.is_empty() and _warming.size() < WARM_AT_ONCE and Time.get_ticks_usec() - started < budget:
		var object_key: String = _warm.pop_back()
		if _defs.has(object_key):
			continue
		var model := String(library.object(object_key).get("model", ""))
		var path := Models.DIR + model
		if _warming.has(path):
			_warming[path].append(object_key)
		elif model.is_empty() or ResourceLoader.has_cached(path) or not ResourceLoader.exists(path) \
				or ResourceLoader.load_threaded_request(path) != OK:
			var began := Time.get_ticks_usec()
			_load_def(object_key)
			_note("warm", began)
		else:
			_warming[path] = [object_key]

## How many kinds of object are still to be loaded ahead of time; for tests.
func warm_left() -> int:
	return _warm.size() + _warming.size() + _warm_ready.size() if _warm_listed else -1

## Start building what will be in view around `tile` on `plane`, ahead of the player being moved there (the server's
## departure notice), a few ms a frame like any square, so that arriving costs little. Call `show_around` as usual meanwhile:
## that is when the building happens.
func prepare(tile: Vector2i, plane := 0) -> void:
	if library == null:
		return
	cancel_prepare()
	var centre := Vector3i(floori(tile.x / float(SQUARE)), floori(tile.y / float(SQUARE)), plane)
	if _centre != null and centre == _centre:
		return
	_prepared = centre
	_prepared_keys = _around(centre, VIEW)
	for key: Vector3i in _prepared_keys:
		if not _built.has(key) and not _jobs.has(key) and not _square_data(key).is_empty():
			_jobs[key] = {}

## The jump is off: let go of what was built for it (it is freed with the other squares left behind).
func cancel_prepare() -> void:
	var keys := _prepared_keys
	_prepared = null
	_prepared_keys = {}
	if _centre == null:
		return
	var ahead := _around(_centre, PRELOAD)
	for key: Vector3i in keys:
		if ahead.has(key):
			continue
		if _jobs.has(key):
			_drop(key)
		if _built.has(key) and not _shown.has(key):
			_stale.append(_built[key])
			_built.erase(key)

## How many squares of the prepared place are not built yet; 0 when none is being prepared. For tests and the route profile.
func prepared_left() -> int:
	return _prepared_left()

func _prepared_left() -> int:
	var left := 0
	for key: Vector3i in _prepared_keys:
		if not _built.has(key) and _jobs.has(key):
			left += 1
	return left

## True while a square in view is not built yet.
func _owes_view() -> bool:
	for key: Vector3i in _near:
		if not _built.has(key) and _jobs.has(key):
			return true
	return false

## The job to work on: one in view before one only being prepared.
func _next_job() -> Vector3i:
	for key: Vector3i in _jobs:
		if _near.has(key):
			return key
	for key: Vector3i in _jobs:
		if _prepared_keys.has(key):
			return key
	return _jobs.keys()[0]

## Free a square left behind a piece at a time, so no frame pays for all of its nodes.
func _free_some() -> void:
	var began := Time.get_ticks_usec()
	var square: Node3D = _stale.back()
	var count := square.get_child_count()
	if count > FREE_CHUNK:
		for i in FREE_CHUNK:
			square.get_child(count - 1 - i).free()
	else:
		_stale.pop_back().free()
	_note("free", began)

## One piece of the work of building square `key` (reading a neighbour, loading one model, its ground, its water, or
## some of what stands on it); true once it is built. Starts the job if there is none.
func _step(key: Vector3i) -> bool:
	if _built.has(key):
		return true
	var started := Time.get_ticks_usec()
	var job: Dictionary = _jobs.get(key, {})
	_jobs[key] = job
	var kind := "gather"
	if job.is_empty() and _gather_one(key):
		pass
	elif job.is_empty():
		kind = "input"
		job.input = _build_input(key)
		job.root = _new_root(job.input)
		_partition(job)
		job.scratch = {}
		job.queue = _plan(job)
	else:
		# The pieces run one a step, each short enough for a frame's budget.
		kind = "done"
		if not job.queue.is_empty():
			var piece: Array = job.queue.pop_front()
			kind = piece[0]
			(piece[1] as Callable).call()
		if job.queue.is_empty():
			job.erase("scratch")
			_built[key] = job.root
			_jobs.erase(key)
			# The stage may have changed since the first of it was built.
			for holder: Node in job.root.get_children():
				if holder.has_meta("when"):
					_follow_stage(holder)
	worst_step_usec = maxi(worst_step_usec, Time.get_ticks_usec() - started)
	if kind != "gather":
		_note(kind, started)
	return _built.has(key)

func _drop(key: Vector3i) -> void:
	var job: Dictionary = _jobs[key]
	if job.has("queue"):
		job.queue.clear()  # its callables hold the job
	if job.has("root"):
		job.root.free()
	_jobs.erase(key)

## Squares in the tree go with it; the ones beside it, built or half built, must be freed by hand.
func _exit_tree() -> void:
	for square in _stale:
		square.free()
	_stale.clear()
	for key: Vector3i in _jobs.keys():
		_drop(key)
	for key: Vector3i in _built.keys():
		if not _shown.has(key):
			_built[key].free()
			_built.erase(key)

## Whether every square that should be drawn or ready is; for tests.
func settled() -> bool:
	return _centre != null and _jobs.is_empty() and _waiting.is_empty()

func _square_data(key: Vector3i) -> Dictionary:
	if not _data.has(key):
		_data[key] = library.square(Vector2i(key.x, key.y), key.z)
	return _data[key]

## Do one piece of the reading square `key` still needs (a square's data, or a model not met before); false once there
## is nothing left. Both can take milliseconds the first time.
func _gather_one(key: Vector3i) -> bool:
	for dx in range(-1, 2):
		for dy in range(-1, 2):
			var near := key + Vector3i(dx, dy, 0)
			if not _data.has(near):
				var began := Time.get_ticks_usec()
				_square_data(near)
				_note("data", began)
				return true
	for placed: Dictionary in _data[key].get("objects", []):
		if not _defs.has(placed.key):
			var began := Time.get_ticks_usec()
			_load_def(placed.key)
			_note("model", began)
			return true
	return false

## The letter of the ground on a tile (`surfaces.gd`), "" where the map has none.
func ground_letter(tile: Vector2i, level: int) -> String:
	var data: Dictionary = _data.get(Vector3i(floori(tile.x / float(SQUARE)), floori(tile.y / float(SQUARE)), level), {})
	var rows: PackedStringArray = data.get("rows", PackedStringArray())
	var row := SQUARE - 1 - posmod(tile.y, SQUARE)
	var column := posmod(tile.x, SQUARE)
	return rows[row][column] if row < rows.size() and column < rows[row].length() else ""

func _load_def(object_key: String) -> void:
	var def: Dictionary = library.object(object_key)
	def.scene = Models.scene(def.get("model", ""))
	_plan_drawing(def)
	_defs[object_key] = def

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
			_load_def(placed.key)
	return {"square": Vector2i(key.x, key.y), "plane": key.z, "data": data, "rows": rows, "defs": _defs.duplicate()}

## How much of the way between two points is clear of walls that stand (not those cut down for the room we are in): 1 for
## all of it.
func clear_share(from: Vector3, to: Vector3) -> float:
	var a := Vector2(from.x, -from.z)
	var b := Vector2(to.x, -to.z)
	var clear := 1.0
	for axis in 2:
		var span := b[axis] - a[axis]
		if absf(span) < 0.001:
			continue
		for line in range(ceili(minf(a[axis], b[axis])), floori(maxf(a[axis], b[axis])) + 1):
			var share := (line - a[axis]) / span
			var height := lerpf(from.y, to.y, share) - TileSpace.floor_y
			if share <= 0.0 or share >= clear or height > TileSpace.STOREY:
				continue
			var at := a.lerp(b, share)
			var edge := Vector3i(line, floori(at.y), 1) if axis == 0 else Vector3i(floori(at.x), line, 0)
			if _stands(edge):
				clear = share
	for key: Vector3i in _solids:
		if key.z != _plane:
			continue
		for solid: Rect2 in _solids[key]:
			clear = minf(clear, _share_before(solid, a, b))
	return clear

## How much of the way from `a` to `b` is outside `solid`: all of it from inside.
static func _share_before(solid: Rect2, a: Vector2, b: Vector2) -> float:
	var enter := 0.0
	var leave := 1.0
	for axis in 2:
		var span := b[axis] - a[axis]
		var near: float = solid.position[axis] - a[axis]
		var far: float = solid.end[axis] - a[axis]
		if absf(span) < 0.001:
			if near > 0.0 or far < 0.0:
				return 1.0
			continue
		enter = maxf(enter, minf(near / span, far / span))
		leave = minf(leave, maxf(near / span, far / span))
	return enter if enter > 0.0 and enter < leave else 1.0

func _stands(edge: Vector3i) -> bool:
	var square := Vector2i(floori(edge.x / 64.0), floori(edge.y / 64.0))
	# A wall on the edge of a square is kept with the tile it was placed on, which may be the neighbour's.
	for key: Vector3i in [Vector3i(square.x, square.y, _plane), Vector3i(square.x - 1, square.y, _plane), Vector3i(square.x, square.y - 1, _plane)]:
		var holder: Node3D = _walls.get(key, {}).get(edge)
		if holder != null and is_instance_valid(holder) and holder.scale.y > 0.9 and holder.visible:
			return true
	return false

## Lower the walls between the camera and a player indoors on `tile`; `to_camera` is x east, y north.
func cut_walls(tile: Vector2i, to_camera: Vector2) -> void:
	# The camera's side only matters in coarse steps, so turning it does not redo this every frame.
	var wanted := [tile, _plane, Vector2i((to_camera.normalized() / Cutaway.LEAN).round())]
	if wanted == _cut_for:
		return
	_cut_for = wanted
	var holders := {}
	for key: Vector3i in _walls:
		if key.z == _plane:
			holders.merge(_walls[key])
	var down := Cutaway.lowered(holders, tile, to_camera)
	for edge: Vector3i in holders:
		var holder: Node3D = holders[edge]
		var height := CUT_HEIGHT if down.has(edge) else 1.0
		if holder.scale.y == height:
			continue
		holder.scale.y = height
		# A lowered wall must not still catch the pointer at full height.
		if holder.has_meta("target"):
			var target: Dictionary = holder.get_meta("target")
			if target.has("bounds"):
				var full: AABB = target.get("full", target.bounds)
				target.full = full
				target.bounds = AABB(full.position, Vector3(full.size.x, full.size.y * height, full.size.z))

## The named objects in the shown squares of the player's own level: all of them, or, given a ray, those in the blocks of
## the map it passes through (a town has thousands, and the pointer asks every frame).
func targets(from: Variant = null, along := Vector3.ZERO) -> Array:
	var all := []
	for key: Vector3i in _targets:
		if key.z != _plane:
			continue
		if from == null:
			all.append_array(_targets[key])
			continue
		for block: Array in _blocks_of(key):
			if (block[0] as AABB).intersects_ray(from, along) != null or (block[0] as AABB).has_point(from):
				all.append_array(block[1])
	return all

## The things within `reach` of `at`, level with it or not.
func targets_near(at: Vector3, reach: float) -> Array:
	var room := AABB(at - Vector3(reach, 3.0, reach), Vector3(reach * 2.0, 6.0, reach * 2.0))
	var all := []
	for key: Vector3i in _targets:
		if key.z != _plane:
			continue
		for block: Array in _blocks_of(key):
			if not (block[0] as AABB).intersects(room):
				continue
			for target: Dictionary in block[1]:
				if (target.bounds as AABB).intersects(room):
					all.append(target)
	return all

const BLOCK := 8.0
## Square -> [[the box round a block's things, the things]].
var _blocks := {}

func _blocks_of(key: Vector3i) -> Array:
	if _blocks.has(key) and is_same(_blocks[key][0], _targets[key]):
		return _blocks[key][1]
	var by_block := {}
	for target: Dictionary in _targets[key]:
		var middle := (target.bounds as AABB).get_center()
		var at := Vector2i(floori(middle.x / BLOCK), floori(middle.z / BLOCK))
		if by_block.has(at):
			by_block[at][0] = (by_block[at][0] as AABB).merge(target.bounds)
			by_block[at][1].append(target)
		else:
			by_block[at] = [target.bounds, [target]]
	_blocks[key] = [_targets[key], by_block.values()]
	return _blocks[key][1]

## Boxes are measured from the models, so call this once the square is in the tree.
func _targets_of(root: Node3D) -> Array:
	var found := []
	for holder: Node in root.get_children():
		if not holder.has_meta("target") or holder.has_meta("gone"):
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

## Where every square within preload range of the player's own is: `Vector2i -> "shown" | "built" | "building" |
## "waiting" | "none"` (no map data), for the chunk overlay.
func square_states() -> Dictionary:
	var states := {}
	if _centre == null:
		return states
	for dx in range(-PRELOAD, PRELOAD + 1):
		for dy in range(-PRELOAD, PRELOAD + 1):
			var key := Vector3i(_centre.x + dx, _centre.y + dy, _plane)
			var state := "waiting"
			if _shown.has(key):
				state = "shown"
			elif _built.has(key):
				state = "built"
			elif _jobs.has(key):
				state = "building"
			elif _square_data(key).is_empty():
				state = "none"
			states[Vector2i(key.x, key.y)] = state
	return states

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

## Split what stands on a square into what can be drawn as one batch a model (no name, nothing to click, no behaviour:
## a tuft of grass, a rail) and what is placed one by one.
func _partition(job: Dictionary) -> void:
	var batches := {}
	var singles := []
	for placed: Dictionary in job.input.data.objects:
		# What comes and goes with the player's progress has to be hidden by itself.
		if job.input.defs[placed.key].get("parts") != null and not placed.has("var"):
			if not batches.has(placed.key):
				batches[placed.key] = []
			batches[placed.key].append(placed)
		else:
			singles.append(placed)
	job.batches = batches
	job.singles = singles

## The pieces of building a square, in order: `[kind, Callable]`, the ground and water in slices, then the props.
func _plan(job: Dictionary) -> Array:
	var pieces := []
	job.root.set_meta("solids", _solid_footprints(job.input))
	if job.input.plane >= 0 and _slopes(job.input.square):
		pieces.append(["land", _hills_heights.bind(job)])
		pieces.append(["land", _hills_vertices.bind(job)])
		pieces.append(["land", _hills_finish.bind(job)])
	else:
		pieces.append(["land", _flat_land.bind(job)])
	pieces.append(["water", _water_wet.bind(job)])
	pieces.append(["water", _water_runs.bind(job)])
	pieces.append(["water", _water_finish.bind(job)])
	for model_key: String in job.batches:
		pieces.append(["batch", _add_batch.bind(job.root, job.input, model_key, job.batches[model_key])])
	for first in range(0, job.singles.size(), 8):
		pieces.append(["objects", _add_objects.bind(job, first)])
	return pieces

## Where, on a square below ground, stands what the camera takes for a wall. Not what comes and goes.
func _solid_footprints(input: Dictionary) -> Array[Rect2]:
	var found: Array[Rect2] = []
	if input.plane >= 0:
		return found
	for placed: Dictionary in input.data.objects:
		var def: Dictionary = input.defs[placed.key]
		if def.get("wall", false) or not def.get("blocks_projectiles", false) or maxi(def.width, def.length) < SOLID_WIDE or placed.has("var"):
			continue
		var size := Vector2(def.width, def.length)
		found.append(Rect2(Vector2(placed.x, placed.y), Vector2(size.y, size.x) if placed.rot % 2 == 1 else size))
	return found

## Where a placed model is drawn: on its tile, give or take what the map says about nudge, turn and size.
static func standing(placed: Dictionary, lift: float) -> Transform3D:
	var nudge: Vector2i = placed.get("nudge", Vector2i.ZERO)
	var turn: float = placed.rot * PI / 2.0 + deg_to_rad(placed.get("yaw", 0))
	var size: float = placed.get("scale", 100) / 100.0
	return Transform3D(Basis(Vector3.UP, turn).scaled(Vector3.ONE * size),
		TileSpace.to_flat(Vector2(placed.x, placed.y) + Vector2(nudge) / 100.0, lift))

func _add_objects(job: Dictionary, first: int) -> void:
	for i in range(first, mini(first + 8, job.singles.size())):
		_add_object(job.root, job.input, job.singles[i])

## What the wheat is drawn with, so that it moves in the wind.
var _wheat: ShaderMaterial

## One `MultiMesh` for every mesh of a model, with an instance for each place it stands on this square.
func _add_batch(root: Node3D, input: Dictionary, key: String, places: Array) -> void:
	var def: Dictionary = input.defs[key]
	var placements: Array[Transform3D] = []
	for placed: Dictionary in places:
		var lift := TileSpace.ground(Vector2(placed.x + 0.5, placed.y + 0.5)) if input.plane >= 0 else 0.0
		placements.append(standing(placed, lift))
	for part: Dictionary in def.parts:
		var multi := MultiMesh.new()
		multi.transform_format = MultiMesh.TRANSFORM_3D
		multi.mesh = part.mesh
		multi.instance_count = placements.size()
		for i in placements.size():
			multi.set_instance_transform(i, placements[i] * part.transform)
		var node := MultiMeshInstance3D.new()
		node.multimesh = multi
		if part.material != null:
			node.material_override = part.material
		if def.small:
			node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		if key == "object.wheat":
			if _wheat == null:
				_wheat = ShaderMaterial.new()
				_wheat.shader = preload("res://scripts/wheat.gdshader")
			node.material_override = _wheat
			node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		root.add_child(node)

## What a model is made of when it is nothing but meshes: each with its mesh, material and place in the model; null when
## it must be placed as it is (it moves, shines or has a script).
func _model_parts(def: Dictionary) -> Variant:
	if def.scene == null or not is_inside_tree() or def.get("flipped", false):
		return null
	var model := (def.scene as PackedScene).instantiate() as Node3D
	if model == null:
		return null
	var parts := []
	var plain := true
	if model.get_script() != null:
		# A mesh that builds itself when it enters the tree (a grass tuft) is let to, once.
		plain = model is MeshInstance3D and model.get_child_count() == 0
		if plain:
			model.visible = false
			add_child(model)
	if plain:
		plain = _collect_parts(model, model.transform, parts, true)
	model.free()
	return parts if plain and not parts.is_empty() else null

## Work out once per kind how to draw it cheaply: `parts` (to batch every one on a square into a `MultiMesh`) for what
## has nothing to click, otherwise `merged` (one mesh a model, a surface a material) when it has several parts.
func _plan_drawing(def: Dictionary) -> void:
	var parts: Variant = _model_parts(def)
	if parts == null:
		return
	var box := AABB()
	for i in parts.size():
		var part_box: AABB = parts[i].transform * parts[i].mesh.get_aabb()
		box = part_box if i == 0 else box.merge(part_box)
	def.small = box.get_longest_axis_size() < SMALL_SHADOWLESS
	var merged := _merge_parts(parts)
	var plain: bool = String(def.get("name", "")).is_empty() and not def.get("wall", false)
	if plain:
		def.parts = [{"mesh": merged, "material": null, "transform": Transform3D.IDENTITY}] if merged != null else parts
	elif merged != null:
		def.merged = merged

## Models with more vertices than this are left as they are: merging costs more than it saves.
const MERGE_MAX_VERTICES := 6000

## One mesh with a surface for each material, made of all the parts of a model, or null when it is one part already,
## too heavy, or not made of triangles.
func _merge_parts(parts: Array) -> Mesh:
	if parts.size() < 2:
		return null
	var vertices := 0
	for part: Dictionary in parts:
		var source: Mesh = part.mesh
		for surface in source.get_surface_count():
			if source is ArrayMesh and (source as ArrayMesh).surface_get_primitive_type(surface) != Mesh.PRIMITIVE_TRIANGLES:
				return null
			vertices += (source.surface_get_arrays(surface)[Mesh.ARRAY_VERTEX] as PackedVector3Array).size()
	if vertices > MERGE_MAX_VERTICES:
		return null
	var tools := {}  # Material or null -> SurfaceTool
	var order := []
	for part: Dictionary in parts:
		var source: Mesh = part.mesh
		for surface in source.get_surface_count():
			var material: Material = part.material if part.material != null else source.surface_get_material(surface)
			if not tools.has(material):
				var tool := SurfaceTool.new()
				tool.begin(Mesh.PRIMITIVE_TRIANGLES)
				tools[material] = tool
				order.append(material)
			(tools[material] as SurfaceTool).append_from(source, surface, part.transform)
	var merged := ArrayMesh.new()
	for material: Material in order:
		(tools[material] as SurfaceTool).commit(merged)
		if material != null:
			merged.surface_set_material(merged.get_surface_count() - 1, material)
	return merged

func _collect_parts(node: Node3D, to_holder: Transform3D, parts: Array, is_root: bool) -> bool:
	if not is_root and node.get_script() != null:
		return false
	if node is MeshInstance3D:
		var mesh_node := node as MeshInstance3D
		if mesh_node.skin != null:
			return false
		if mesh_node.mesh != null:
			for surface in mesh_node.mesh.get_surface_count():
				if mesh_node.get_surface_override_material(surface) != null:
					return false
			parts.append({"mesh": mesh_node.mesh, "material": mesh_node.material_override, "transform": to_holder})
	elif node.get_class() != "Node3D":
		return false
	for child: Node in node.get_children():
		if not child is Node3D:
			return false
		var inner := child as Node3D
		if not _collect_parts(inner, to_holder * inner.transform, parts, false):
			return false
	return true

func _add_object(root: Node3D, input: Dictionary, placed: Dictionary) -> void:
	var def: Dictionary = input.defs[placed.key]
	var holder := Node3D.new()
	if not String(def.get("name", "")).is_empty():
		holder.set_meta("target", {"kind": "object", "key": placed.key, "name": def.name, "examine": def.examine,
			"options": def.options, "level": 0, "id": def.id, "x": placed.x, "y": placed.y, "plane": input.plane,
			"spent": _spent_model(def.get("model", "")) if not def.options.is_empty() else ""})
	if def.get("wall", false):
		holder.set_meta("edge", Cutaway.edge(placed.x, placed.y, placed.rot))
	var lift := TileSpace.ground(Vector2(placed.x + 0.5, placed.y + 0.5)) if input.plane >= 0 else 0.0
	holder.transform = standing(placed, lift)
	var model: Node3D
	if def.get("merged") != null:
		var merged := MeshInstance3D.new()
		merged.mesh = def.merged
		model = merged
	else:
		model = Models.from_scene(def.scene, def.get("model", ""))
		if def.get("flipped", false):
			Models.flip(model, def.width)
	holder.add_child(model)
	# Shadows of small things (tufts, pebbles) cost a draw each and are too small to read: once per kind, measure it.
	if not def.has("small"):
		def.small = _extent(model, Transform3D.IDENTITY).get_longest_axis_size() < SMALL_SHADOWLESS
	if def.small:
		var casters := model.find_children("*", "GeometryInstance3D", true, false)
		if model is GeometryInstance3D:
			casters.append(model)
		for part: GeometryInstance3D in casters:
			part.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	root.add_child(holder)
	if _exhausted.has(Vector4i(def.id, placed.x, placed.y, input.plane)) and holder.has_meta("target"):
		_show_spent(holder, holder.get_meta("target").spent, true)
	if placed.has("var"):
		holder.set_meta("when", placed)
		_follow_stage(holder)

## Models whose longest side is under this (metres) cast no shadow.
const SMALL_SHADOWLESS := 0.7

## The box round every mesh of `node` and what is under it, in the space `to_root` takes the node to (a model that is
## not in the tree has no global transform).
func _extent(node: Node3D, to_root: Transform3D) -> AABB:
	var box := AABB()
	var first := true
	if node is MeshInstance3D:
		box = to_root * (node as MeshInstance3D).get_aabb()
		first = false
	for child: Node in node.get_children():
		if child is Node3D:
			var inner := _extent(child, to_root * (child as Node3D).transform)
			if inner.size != Vector3.ZERO or inner.position != Vector3.ZERO:
				box = inner if first else box.merge(inner)
				first = false
	return box

## The player has reached another stage (the library has been told of their vars): show what is there now and hide the
## rest, in every square that is built, shown or not.
func apply_stage() -> void:
	for key: Vector3i in _built:
		var changed := false
		var holders: Array = _built[key].get_children()
		holders.append_array(_arriving.get(key, []))
		for holder: Node in holders:
			if holder.has_meta("when"):
				changed = _follow_stage(holder) or changed
		if changed and _targets.has(key) and not _arriving.has(key):
			_targets[key] = _targets_of(_built[key])

## Show or hide something that is only there at some stages. Whether that changed it.
func _follow_stage(holder: Node3D) -> bool:
	var there: bool = library.is_there(holder.get_meta("when"))
	if there == not holder.has_meta("gone"):
		return false
	holder.visible = there
	if there:
		holder.remove_meta("gone")
	else:
		holder.set_meta("gone", true)
		_aside.erase(holder)
	return true

## Below ground, the camera stops short of what is as solid as a wall and this many tiles across; it goes round a pillar.
const SOLID_WIDE := 4
## Things this tall (metres) can fill the screen when they stand between the camera and the player; thin ones never do,
## unless they are boards at least `BOARD` across.
const TALL := 5.0
const TALL_WIDE := 1.5
const BOARD := 4.0
## Seconds for one to fade out of the way, and how far from the player one is looked at.
const ASIDE_TIME := 0.35
const ASIDE_WITHIN := 45.0
var _aside := {}  # holder -> how far gone, 0 to 1
var _tall: Array[Node3D] = []
var _tall_wait := 0.0

## Tall placed things that hide any of `seen` (the player, and who they fight) fade, each as a whole, to `share`.
## The City's own old buildings are lowered instead (whole_cutaway.gd).
func step_aside(delta: float, eye: Vector3, seen: Array, on: bool, share := 1.0) -> void:
	_tall_wait -= delta
	if not on:
		_tall.clear()
		_tall_wait = 0.0
	elif _tall_wait <= 0.0:
		_tall_wait = 0.5
		_tall = _tall_near(seen[0])
	var hiding := {}
	for holder: Node3D in _tall:
		if not is_instance_valid(holder) or not holder.is_inside_tree():
			continue
		var box: AABB = holder.global_transform * (holder.get_meta("tall") as AABB)
		var edge := minf(0.9, minf(box.size.x, box.size.z) * 0.2)
		# A front three times as long as it is deep ends in walls, not awnings: its ends are not shaved off.
		var shave := Vector3(edge if box.size.x < box.size.z * 3.0 else 0.0, 0.0, edge if box.size.z < box.size.x * 3.0 else 0.0)
		var body := AABB(box.position + shave, box.size - shave * 2.0)
		if body.has_point(eye) or seen.any(func(at: Vector3) -> bool: return body.intersects_segment(at, eye) != null):
			hiding[holder] = true
			if not _aside.has(holder):
				_aside[holder] = 0.0
	for holder: Variant in _aside.keys():
		if not is_instance_valid(holder):
			_aside.erase(holder)
			continue
		var gone := move_toward(_aside[holder], share if hiding.has(holder) else 0.0, delta / ASIDE_TIME)
		_aside[holder] = gone
		(holder as Node3D).visible = gone < 1.0
		for part: GeometryInstance3D in (holder as Node3D).find_children("*", "GeometryInstance3D", true, false):
			part.transparency = gone
		if gone == 0.0:
			_aside.erase(holder)

func _tall_near(chest: Vector3) -> Array[Node3D]:
	var found: Array[Node3D] = []
	for key: Vector3i in _targets:
		for target: Dictionary in _targets[key]:
			var holder := target.get("node") as Node3D
			if target.kind != "object" or holder == null or holder.global_position.distance_to(chest) > ASIDE_WITHIN:
				continue
			if not holder.has_meta("tall"):
				holder.set_meta("tall", _extent(holder, Transform3D.IDENTITY))
			var box: AABB = holder.get_meta("tall")
			if box.end.y > TALL and (minf(box.size.x, box.size.z) > TALL_WIDE or maxf(box.size.x, box.size.z) > BOARD):
				found.append(holder)
	return found

## What the server says is picked clean: `(object id, x, y, level)` -> true.
var _exhausted := {}

func exhausted() -> Dictionary:
	return _exhausted

## The thing has nothing left to give for now (or has again): it is drawn as its `<model>_spent` until it does.
func set_exhausted(thing: Vector4i, empty: bool) -> void:
	if empty:
		_exhausted[thing] = true
	else:
		_exhausted.erase(thing)
	for key: Vector3i in _targets:
		for target: Dictionary in _targets[key]:
			if target.kind == "object" and Vector4i(target.id, target.x, target.y, target.plane) == thing:
				_show_spent(target.node, target.spent, empty)

func _show_spent(holder: Node3D, spent: String, empty: bool) -> void:
	if spent.is_empty() or not is_instance_valid(holder):
		return
	var remains: Node3D = holder.get_node_or_null("Spent")
	if empty and remains == null:
		remains = (load(spent) as PackedScene).instantiate()
		remains.name = "Spent"
		holder.add_child(remains)
	for child: Node in holder.get_children():
		if child is Node3D:
			(child as Node3D).visible = (child == remains) == empty

## The model of a thing picked clean, beside its own, or "" if it has none.
static func _spent_model(model: String) -> String:
	var path := "res://models/%s_spent.glb" % model.get_basename()
	return path if ResourceLoader.exists(path) else ""

## Whether any corner of this square's tiles is off the level; the far edges belong to the neighbours.
func _slopes(square: Vector2i) -> bool:
	for dx in 2:
		for dy in 2:
			if TileSpace.heights.has(square + Vector2i(dx, dy)):
				return true
	return false

## Flat ground, in one piece.
func _flat_land(job: Dictionary) -> void:
	_add_ground(job, _tiles(job.input.square, job.input.data.rows, Surfaces.LAND, 0.0))

func _add_ground(job: Dictionary, land: MeshInstance3D) -> void:
	if land != null:
		land.material_override = _land_material(job.input.square, job.input.data.rows)
		land.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		land.set_meta("render_kind", "terrain")
		job.root.add_child(land)

## Ground with hills: the same as `_tiles`, two triangles a tile with its corners at their heights, split as
## `TileSpace.ground` reads them. One vertex a corner, shared by the tiles round it. Built in three steps, for the
## frame's sake: every corner's height (with one more all round for the slopes at the edges), the vertices and normals
## from them, then the triangles.
const WIDE := SQUARE + 3
const SIDE := SQUARE + 1

func _hills_heights(job: Dictionary) -> void:
	var west: int = job.input.square.x * SQUARE
	var south: int = job.input.square.y * SQUARE
	var heights := PackedFloat32Array()
	heights.resize(WIDE * WIDE)
	for y in WIDE:
		for x in WIDE:
			heights[y * WIDE + x] = TileSpace.corner(west + x - 1, south + y - 1)
	job.scratch.heights = heights

func _hills_vertices(job: Dictionary) -> void:
	var west: int = job.input.square.x * SQUARE
	var south: int = job.input.square.y * SQUARE
	var heights: PackedFloat32Array = job.scratch.heights
	var vertices := PackedVector3Array()
	var normals := PackedVector3Array()
	vertices.resize(SIDE * SIDE)
	normals.resize(SIDE * SIDE)
	for y in SIDE:
		for x in SIDE:
			var at := (y + 1) * WIDE + x + 1
			vertices[y * SIDE + x] = Vector3(west + x, heights[at], -(south + y))
			# From the slope either side of the corner, so the light runs smoothly over the tiles.
			normals[y * SIDE + x] = Vector3(heights[at - 1] - heights[at + 1], 2.0,
				heights[at + WIDE] - heights[at - WIDE]).normalized()
	job.scratch.erase("heights")
	job.scratch.vertices = vertices
	job.scratch.normals = normals

func _hills_finish(job: Dictionary) -> void:
	var rows: PackedStringArray = job.input.data.rows
	var indices := PackedInt32Array()
	for row in rows.size():
		var line := rows[row]
		for column in line.length():
			if not Surfaces.LAND.contains(line[column]):
				continue
			var sw := (SQUARE - 1 - row) * SIDE + column
			var nw := sw + SIDE
			indices.append_array([nw, nw + 1, sw + 1, nw, sw + 1, sw])
	_add_ground(job, _mesh_of(job.scratch.vertices, job.scratch.normals, indices))
	job.scratch.erase("vertices")
	job.scratch.erase("normals")

## One flat mesh over every tile whose letter is in `letters`, or null if there are none. A run of such tiles along a
## row is one quad: the textures are mapped from world position, so the shape of the mesh does not show.
func _tiles(square: Vector2i, rows: PackedStringArray, letters: String, height: float) -> MeshInstance3D:
	var runs := []
	for row in rows.size():
		var line := rows[row]
		var from := -1
		for column in line.length() + 1:
			var wanted := column < line.length() and letters.contains(line[column])
			if wanted and from < 0:
				from = column
			elif not wanted and from >= 0:
				runs.append(Vector3i(from, row, column - from))
				from = -1
	return _mesh(square, runs, height)

## One flat mesh of these runs of a square, each (column, row, length) with rows running north to south, or null for
## none.
func _mesh(square: Vector2i, runs: Array, height: float) -> MeshInstance3D:
	if runs.is_empty():
		return null
	var vertices := PackedVector3Array()
	vertices.resize(runs.size() * 6)
	var n := 0
	for run: Vector3i in runs:
		var x := square.x * SQUARE + run.x
		var y := square.y * SQUARE + SQUARE - 1 - run.y
		var north_west := Vector3(x, height, -(y + 1))
		var south_east := Vector3(x + run.z, height, -y)
		var north_east := Vector3(south_east.x, height, north_west.z)
		var south_west := Vector3(north_west.x, height, south_east.z)
		for corner: Vector3 in [north_west, north_east, south_east, north_west, south_east, south_west]:
			vertices[n] = corner
			n += 1
	var normals := PackedVector3Array()
	normals.resize(vertices.size())
	normals.fill(Vector3.UP)
	return _mesh_of(vertices, normals)

## A mesh of these triangles, or null for none.
func _mesh_of(vertices: PackedVector3Array, normals: PackedVector3Array, indices := PackedInt32Array()) -> MeshInstance3D:
	if vertices.is_empty():
		return null
	var tangents := PackedFloat32Array()
	tangents.resize(vertices.size() * 4)
	for i in vertices.size():
		tangents[i * 4] = 1.0
		tangents[i * 4 + 3] = 1.0
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = vertices
	arrays[Mesh.ARRAY_NORMAL] = normals
	arrays[Mesh.ARRAY_TANGENT] = tangents
	if not indices.is_empty():
		arrays[Mesh.ARRAY_INDEX] = indices
	var built := ArrayMesh.new()
	built.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	var mesh := MeshInstance3D.new()
	mesh.mesh = built
	return mesh

## The water of a square, with the land tiles touching it (where the shore is drawn), and what the water shader needs to
## measure its distance from the shore: one texel a tile, `SHORE_MARGIN` tiles beyond the square on every side, read from
## the neighbouring squares so a join has no seam. Built in three steps, for the frame's sake: the mask of wet tiles,
## the runs of water and shore along each row, then the mesh and its material. Nothing is built where the square has no water.
func _water_wet(job: Dictionary) -> void:
	var square: Vector2i = job.input.square
	var known: Dictionary = job.input.rows
	# Most squares are dry: find that out without measuring every tile.
	var wet_near := false
	for other: Variant in known.values():
		if other != null and "".join(other).contains(Surfaces.ALL.water.letter):
			wet_near = true
			break
	if not wet_near:
		job.scratch.dry = true
		return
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
		job.scratch.dry = true
		return
	job.scratch.wet = wet

func _water_runs(job: Dictionary) -> void:
	if job.scratch.has("dry"):
		return
	var wet: PackedByteArray = job.scratch.wet
	var size := SQUARE + 2 * SHORE_MARGIN
	var runs := []
	for row in SQUARE:
		var from := -1
		for column in SQUARE + 1:
			var near := false
			if column < SQUARE:
				var middle := (row + SHORE_MARGIN) * size + column + SHORE_MARGIN
				for at: int in [middle - size - 1, middle - size, middle - size + 1, middle - 1, middle, middle + 1,
						middle + size - 1, middle + size, middle + size + 1]:
					if wet[at] != 0:
						near = true
						break
			if near and from < 0:
				from = column
			elif not near and from >= 0:
				runs.append(Vector3i(from, row, column - from))
				from = -1
	job.scratch.runs = runs

func _water_finish(job: Dictionary) -> void:
	if job.scratch.has("dry"):
		return
	var square: Vector2i = job.input.square
	var size := SQUARE + 2 * SHORE_MARGIN
	var water := _mesh(square, job.scratch.runs, 0.004)
	if water == null:
		return
	var material := ShaderMaterial.new()
	material.shader = WATER_SHADER
	material.render_priority = -10  # behind other transparent things: labels, rings, fishing spots
	material.set_shader_parameter("noise", _noise())
	material.set_shader_parameter("detail", load("res://models/neon/materials/detail.png"))
	material.set_shader_parameter("shore", ImageTexture.create_from_image(
		Image.create_from_data(size, size, false, Image.FORMAT_R8, job.scratch.wet)))
	# World x and z of the mask's north-west corner.
	material.set_shader_parameter("shore_origin", Vector2(square.x * SQUARE - SHORE_MARGIN, -(square.y + 1) * SQUARE - SHORE_MARGIN))
	water.material_override = material
	water.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	water.set_meta("render_kind", "water")
	job.root.add_child(water)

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
	material.set_shader_parameter("detail", load("res://models/neon/materials/detail.png"))
	for surface: String in blended:
		material.set_shader_parameter(surface + "_color", Surfaces.texture(surface, "color"))
		material.set_shader_parameter(surface + "_normal", Surfaces.texture(surface, "normalgl"))
		material.set_shader_parameter(surface + "_tint", Surfaces.ALL[surface].tint)
	material.set_shader_parameter("repeat_metres", Surfaces.REPEAT)
	_ground = material

## The blending material for a square's land. Without the textures it falls back to flat dirt.
func _land_material(square: Vector2i, rows: PackedStringArray) -> Material:
	if AreaLook.is_studio_square(square):
		return AreaLook.floor_material()
	if _ground == null:
		return _flat_ground
	var blended := ["dirt", "gravel", "concrete", "grass"]
	var channels := {}
	for channel in blended.size():
		channels[Surfaces.ALL[blended[channel]].letter] = channel
	var bytes := PackedByteArray()
	bytes.resize(SQUARE * SQUARE * 4)
	var laid := PackedByteArray()  # what people laid on top: asphalt, paving
	laid.resize(SQUARE * SQUARE * 2)
	for row in rows.size():
		var line := rows[row]
		for column in line.length():
			var channel: int = channels.get(line[column], -1)
			if channel >= 0:
				bytes[(row * SQUARE + column) * 4 + channel] = 255
			elif line[column] == Surfaces.ALL.asphalt.letter:
				laid[(row * SQUARE + column) * 2] = 255
			elif line[column] == Surfaces.ALL.paving.letter:
				laid[(row * SQUARE + column) * 2 + 1] = 255
	var weights := Image.create_from_data(SQUARE, SQUARE, false, Image.FORMAT_RGBA8, bytes)
	var material := _ground.duplicate() as ShaderMaterial
	material.set_shader_parameter("weights", ImageTexture.create_from_image(weights))
	material.set_shader_parameter("streets", ImageTexture.create_from_image(
		Image.create_from_data(SQUARE, SQUARE, false, Image.FORMAT_RG8, laid)))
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
