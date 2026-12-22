extends "res://scripts/map_view.gd"
## The world as the editor's document has it. `map_view.gd` builds a square once; `apply(delta)` patches what a Delta
## says changed, without building the square again.

const Grid := preload("res://scripts/editor/grid_math.gd")
## Seconds between redraws of water and of batched things on reshaped ground, during a stroke.
const LAZY_SECONDS := 0.1
## Applying a Delta slower than this is reported, as `[hitch]` is.
const BUDGET_APPLY_MS := 8
const GHOSTED := 0.75

var doc: Object
## Set by the editor: the `EditorState`, for the stage being looked at.
var state: RefCounted
var lower_walls := false

var _nodes := {}  # uid -> Node3D, for what has a node of its own
var _info := {}  # uid -> {square: Vector3i, entry: Dictionary} of everything in a built square
var _water_due := {}  # Vector3i -> true
var _batches_due := {}  # Vector3i -> true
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

func _add_person(root: Node3D, plane: int, placed: Dictionary, kind: String) -> void:
	var id: int = library.id_of(placed.key)
	var def: Dictionary = library.npc(id) if kind == "npc" else library.item(id)
	var holder := Node3D.new()
	var size: int = def.get("size", 1)
	var at := Vector2(placed.x, placed.y) + Vector2.ONE * ((size - 1) / 2.0)
	var lift := TileSpace.ground(at + Vector2(0.5, 0.5)) if plane >= 0 else 0.0
	holder.position = TileSpace.to_flat(at, lift)
	var model := Models.instance(def.get("model", ""))
	# Models face south as they are.
	model.rotation.y = def.get("facing", 0) * PI / 2.0
	holder.add_child(model)
	root.add_child(holder)
	_adopt(holder, placed)

func _adopt(holder: Node3D, placed: Dictionary) -> void:
	if not placed.has("uid"):
		return
	holder.set_meta("uid", placed.uid)
	_nodes[placed.uid] = holder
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

func restage() -> void:
	for uid: int in _nodes.keys():
		var holder := _holder(uid)
		if holder != null and _info.has(uid):
			_ghost(holder, 0.0 if state.shown_at_stage(_info[uid].entry) else GHOSTED)

## Walls down to the floor, to see into rooms.
func set_lower_walls(on: bool) -> void:
	lower_walls = on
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
	_water_due.clear()
	_batches_due.clear()
	_centre = null

# ---- patching ----

func apply(delta: Dictionary) -> void:
	var started := Time.get_ticks_usec()
	for change: Dictionary in delta.squares:
		var key: Vector3i = change.square
		_data.erase(key)
		if _jobs.has(key):
			_drop(key)  # half built from what is no longer so
		_finish_attach(key)
	# Everything that goes first, so a thing that moved between squares is not taken away where it arrived.
	var emptied := {}  # [square, object key] of the batches that lost one
	for change: Dictionary in delta.squares:
		for uid: int in change.removed:
			_take_away(uid, emptied)
	var unbuilt := false
	for change: Dictionary in delta.squares:
		var key: Vector3i = change.square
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
			_water_around(key)
		_put_in(key, change.added)
	for batch: Array in emptied:
		_rebuild_batch(batch[0], batch[1])
	if unbuilt:
		_centre = null  # have `show_around` queue whatever is new
	last_apply_usec = Time.get_ticks_usec() - started
	if last_apply_usec > BUDGET_APPLY_MS * 1000 and OS.is_debug_build():
		print("[hitch] editor apply: %.1f ms (%d squares)" % [last_apply_usec / 1000.0, delta.squares.size()])

func _take_away(uid: int, emptied: Dictionary) -> void:
	var known: Dictionary = _info.get(uid, {})
	_info.erase(uid)
	var holder := _holder(uid)
	if holder != null:
		_nodes.erase(uid)
		holder.free()
	elif not known.is_empty() and _built.has(known.square) and _defs.has(known.entry.key):
		emptied[[known.square, known.entry.key]] = true  # made again without it, once all squares are read

## Make the things `added` to square `key`.
func _put_in(key: Vector3i, added: Array) -> void:
	var root: Node3D = _built[key]
	var batch_keys := {}
	for entry: Dictionary in added:
		var placed := entry.duplicate()
		placed.x = entry.tile.x
		placed.y = entry.tile.y
		_info[entry.uid] = {"square": key, "entry": placed}
		if entry.kind != "object":
			_add_person(root, key.z, placed, entry.kind)
			continue
		if not _defs.has(entry.key):
			_load_def(entry.key)
		if _batched(placed):
			batch_keys[entry.key] = true
		else:
			_add_object(root, {"defs": _defs, "plane": key.z}, placed)
			var made := _holder(entry.uid)
			if lower_walls and made != null and made.has_meta("edge"):
				made.scale.y = CUT_HEIGHT
	for model_key: String in batch_keys:
		_rebuild_batch(key, model_key)

func _rebuild_batch(key: Vector3i, model_key: String) -> void:
	if not _built.has(key):
		return
	var root: Node3D = _built[key]
	for child: Node in root.get_children():
		if child.has_meta("batch") and child.get_meta("batch") == model_key:
			child.free()
	var places: Array = _square_data(key).get("objects", []).filter(
		func(p: Dictionary) -> bool: return p.key == model_key and _batched(p))
	if not places.is_empty():
		_add_batch(root, {"defs": _defs, "plane": key.z}, model_key, places)

func _unbuild(key: Vector3i) -> void:
	var root: Node3D = _built[key]
	for child: Node in root.get_children():
		if child.has_meta("uid"):
			_nodes.erase(child.get_meta("uid"))
	if _shown.has(key):
		remove_child(root)
	root.free()
	for table: Dictionary in [_built, _shown, _targets, _walls]:
		table.erase(key)
	_waiting.erase(key)

func _remove_kind(root: Node3D, kind: String) -> bool:
	var found := false
	for child: Node in root.get_children():
		if child.get_meta("render_kind", "") == kind:
			child.free()
			found = true
	return found

func _ground_job(key: Vector3i) -> Dictionary:
	return {"input": _build_input(key), "root": _built[key], "scratch": {}}

func _redo_ground(key: Vector3i) -> void:
	if not _built.has(key) or _square_data(key).is_empty():
		return
	_prepare()
	_remove_kind(_built[key], "terrain")
	var job := _ground_job(key)
	if key.z >= 0 and _slopes(job.input.square):
		_hills_heights(job)
		_hills_vertices(job)
		_hills_finish(job)
	else:
		_flat_land(job)

## Redraw the water of `key` and of the neighbours whose shore it may be, soon.
func _water_around(key: Vector3i) -> void:
	var wet := false
	for dx in range(-1, 2):
		for dy in range(-1, 2):
			var near := key + Vector3i(dx, dy, 0)
			if _built.has(near) and _built[near].get_children().any(func(c: Node) -> bool: return c.get_meta("render_kind", "") == "water"):
				wet = true
	if not wet:
		var rows: PackedStringArray = _square_data(key).get("rows", PackedStringArray())
		wet = "".join(rows).contains(Surfaces.ALL.water.letter)
	if not wet:
		return
	for dx in range(-1, 2):
		for dy in range(-1, 2):
			_water_due[key + Vector3i(dx, dy, 0)] = true

func _redo_water(key: Vector3i) -> void:
	if not _built.has(key) or _square_data(key).is_empty():
		return
	_remove_kind(_built[key], "water")
	var job := _ground_job(key)
	_water_wet(job)
	_water_runs(job)
	_water_finish(job)

## Take the square's new corner heights, then redo the land of every square that shows them and re-lift what stands there.
func _reshape(key: Vector3i) -> void:
	var square := Vector2i(key.x, key.y)
	var before: PackedFloat32Array = TileSpace.heights.get(square, PackedFloat32Array())
	var after: PackedFloat32Array = doc.heights(square)
	var west := false
	var south := false
	var east := false
	var north := false
	for i in SQUARE * SQUARE:
		if (0.0 if before.is_empty() else before[i]) == (0.0 if after.is_empty() else after[i]):
			continue
		var x := i % SQUARE
		var y := i / SQUARE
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
		if step != Vector2i.ZERO:
			_redo_ground(other)
		_lift(other)
		_batches_due[other] = true
	_redo_ground(key)

func _lift(key: Vector3i) -> void:
	if key.z < 0:
		return
	for child: Node in _built[key].get_children():
		if child.has_meta("uid") and _info.has(child.get_meta("uid")):
			var placed: Dictionary = _info[child.get_meta("uid")].entry
			child.position.y = TileSpace.ground(Vector2(placed.x + 0.5, placed.y + 0.5))

func _process(delta: float) -> void:
	_lazy_wait -= delta
	if _lazy_wait > 0.0 or (_water_due.is_empty() and _batches_due.is_empty()):
		return
	flush()

## Do the redraws put off during a stroke.
func flush() -> void:
	_lazy_wait = LAZY_SECONDS
	for key: Vector3i in _water_due:
		_redo_water(key)
	_water_due.clear()
	for key: Vector3i in _batches_due:
		if not _built.has(key):
			continue
		var keys := {}
		for placed: Dictionary in _square_data(key).get("objects", []):
			if _batched(placed):
				keys[placed.key] = true
		for model_key: String in keys:
			_rebuild_batch(key, model_key)
	_batches_due.clear()

# ---- looking things up ----

## The box round the drawn thing of `uid`, or an empty one for what is batched or not built.
func box_of(uid: int) -> AABB:
	var box := AABB()
	var holder := _holder(uid)
	if holder == null or not holder.is_inside_tree():
		return box
	var first := true
	for part: Node in holder.find_children("*", "GeometryInstance3D", true, false) \
			+ ([holder] if holder is GeometryInstance3D else []):
		var drawn := part as GeometryInstance3D
		var of_part := drawn.global_transform * drawn.get_aabb()
		box = of_part if first else box.merge(of_part)
		first = false
	return box

## The nearest thing with a node of its own that the ray goes through, or 0.
func ray_pick(from: Vector3, along: Vector3, plane: int) -> int:
	var best := 0
	var nearest := INF
	for uid: int in _nodes.keys():
		if not _info.has(uid) or _info[uid].square.z != plane:
			continue
		var box := box_of(uid)
		if box.size == Vector3.ZERO:
			continue
		var hit: Variant = box.intersects_ray(from, along)
		if hit != null and from.distance_to(hit) < nearest:
			nearest = from.distance_to(hit)
			best = uid
	return best

## For tests: how many things on built squares have a node of their own, and whether `uid` does.
func node_count() -> int:
	return _nodes.keys().filter(func(uid: int) -> bool: return _holder(uid) != null).size()

func has_node_for(uid: int) -> bool:
	return _holder(uid) != null

func drawn_tile(uid: int) -> Variant:
	var holder := _holder(uid)
	return TileSpace.to_tile(holder.position) if holder != null else null
