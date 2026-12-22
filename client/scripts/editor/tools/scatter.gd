extends "res://scripts/editor/tools/tool.gd"
## Strew small things over the ground as a hand would: drag, and what is in the mix lands here and there, turned, pushed
## and scaled at random within what each may do. Only where it fits and nothing stands yet. `X` clears the mix away.

## The kinds strewn, all as likely.
var mix := PackedStringArray()
## Of a hundred tiles gone over, how many get something.
var density := 15
var loose := true
var _rng := RandomNumberGenerator.new()
var _down := false
var _erasing := false
var _done := {}  # tiles already decided in this stroke
var _last := Vector2i.ZERO
var _landed := 0
var _mix_row: HBoxContainer

## The mix, or what is in hand while there is none.
func kinds() -> PackedStringArray:
	if not mix.is_empty():
		return mix
	var brush: Dictionary = state.brush
	if brush.get("type", "") == "entry" and brush.kind == "object" and not mode.definition(brush.key).get("wall", false):
		return PackedStringArray([brush.key])
	return PackedStringArray()

func add_held() -> void:
	var brush: Dictionary = state.brush
	if brush.get("type", "") != "entry" or brush.kind != "object" or mode.definition(brush.key).get("wall", false):
		state.say("Pick an object from the palette first: walls, people and items are not strewn", true)
	elif not mix.has(brush.key):
		mix.append(brush.key)
		_show_mix()

func drop(key: String) -> void:
	mix.remove_at(mix.find(key))
	_show_mix()

func press(_event: InputEventMouseButton) -> void:
	_erasing = mode.erasing()
	if kinds().is_empty():
		state.say("Pick something to strew first (/ or Ctrl+P)", true)
		return
	_down = true
	_done.clear()
	_landed = 0
	_last = mode.cursor
	doc.begin("Clear strewn" if _erasing else "Strew")
	_go_over([mode.cursor])

func motion() -> void:
	if _down and mode.cursor != _last:
		_go_over(Grid.line(_last, mode.cursor))
		_last = mode.cursor

func release() -> void:
	if not _down:
		return
	_down = false
	doc.commit()
	mode.view.flush()
	if not _erasing:
		state.say("Strewn %d" % _landed if _landed > 0 else "Nothing landed: raise the density or go over more ground")

func _go_over(path: Array) -> void:
	var fresh: Array[Vector2i] = []
	for at: Vector2i in path:
		for tile: Vector2i in Grid.brush(at, mode.size):
			if not _done.has(tile):
				_done[tile] = true
				fresh.append(tile)
	if _erasing:
		_clear(fresh)
	else:
		_strew(fresh)

func _clear(tiles: Array[Vector2i]) -> void:
	var gone := PackedInt64Array()
	var wanted := kinds()
	for tile in tiles:
		for uid: int in doc.pick(tile, state.level):
			if wanted.has(doc.entry(uid).key) and not gone.has(uid):
				gone.append(uid)
	if not gone.is_empty():
		state.apply(doc.erase(gone))

func _strew(tiles: Array[Vector2i]) -> void:
	var from := kinds()
	for tile in tiles:
		if _rng.randi_range(1, 100) > density or not doc.pick(tile, state.level).is_empty():
			continue
		var entry := _one(from[_rng.randi_range(0, from.size() - 1)], tile)
		# One at a time, so that each sees those before it.
		if doc.check_place([entry])[0] == "":
			state.apply(doc.place([entry]))
			_landed += 1

func _one(key: String, tile: Vector2i) -> Dictionary:
	var entry := {"kind": "object", "key": key, "level": state.level, "tile": tile, "rot": _rng.randi_range(0, 3)}
	entry.merge(condition())
	if loose:
		var limits: Dictionary = doc.loose_limits(key)
		var push: int = mini(limits.nudge, 40)
		entry.nudge = Vector2i(_rng.randi_range(-push, push), _rng.randi_range(-push, push))
		entry.yaw = _rng.randi_range(-limits.yaw, limits.yaw)
		entry.scale = _rng.randi_range(maxi(limits.scale_min, 85), mini(limits.scale_max, 115))
	return entry

func draw(g: Gizmos, _ghosts: Array) -> void:
	if mode.cursor_ok:
		var color := Gizmos.BAD if mode.erasing() else Gizmos.GOOD
		g.region(Grid.brush(mode.cursor, mode.size), color, Color(color, 0.12))

func hint() -> String:
	var from := kinds()
	if from.is_empty():
		return "Pick something small from the palette (/), then drag to strew it."
	return "Drag: strew %s, %d in a hundred tiles (size %d, [ ]).  X: clear them away." % [
		mode.definition(from[0]).name if from.size() == 1 else "%d kinds" % from.size(), density, mode.size]

func options() -> Control:
	var row := HBoxContainer.new()
	row.add_child(Kit.label("Density"))
	row.add_child(Kit.spin(1, 100, 1, density, func(v: float) -> void: density = int(v)))
	row.add_child(Kit.check("Loose", "Turn, push and scale each a little, as far as it may go", loose, func(on: bool) -> void: loose = on))
	row.add_child(VSeparator.new())
	row.add_child(Kit.button("Add what is held", "Strew several kinds at once", add_held))
	_mix_row = HBoxContainer.new()
	row.add_child(_mix_row)
	_show_mix()
	return row

func _show_mix() -> void:
	if _mix_row == null:
		return
	for child in _mix_row.get_children():
		_mix_row.remove_child(child)
		child.queue_free()
	for key in mix:
		_mix_row.add_child(Kit.button(mode.definition(key).name + "  x", "Take it out of the mix", drop.bind(key)))

func cancel() -> bool:
	if not _down:
		return false
	_down = false
	state.apply(doc.cancel())
	return true
