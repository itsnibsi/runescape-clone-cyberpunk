extends Node
## Dev tool, not a test: `studio godot route` (windowed). Walks Junction, Cokeworks, the Highway and Pleasant Acres on the
## real content, like `studio bench-route` does for the server, and writes the time of every frame to a JSON file:
## `--route-profile=<file.json>`, `--server=<path>`. Judging the numbers is the Rust side's job (`tools/studio/src/route_client.rs`).
## Per stop: `arrival_us` (the frames from the `::tele` until the world moves, which is where loading shows), `idle_us`
## (standing still) and `walk_us` (12 tiles east), each in microseconds per frame, plus draw calls, nodes and memory.
## `steps` is every map-building step of the stop as {kind, us} (data, model, input, land, water, objects, attach, free)
## and `squares` what the built squares cost the renderer (meshes, lights, shadow casters, nodes).

const STOPS: Array[String] = ["junction", "market", "cokeworks", "highway", "acres", "solar", "grainhold"]
const SETTLE_S := 2.0
const IDLE_FRAMES := 300
const WALK_TILES := 12
const LIMIT_S := 20.0
const JUMPS: Array[String] = ["junction", "cokeworks", "junction", "acres", "market", "cokeworks"]
const JUMP_TICKS := 15

var _draw_calls := 0
var _nodes := 0

func run(args: PackedStringArray) -> void:
	var out_path := ""
	for a in args:
		if a.begins_with("--route-profile="):
			out_path = a.substr("--route-profile=".length())
		elif a.begins_with("--seed="):
			OS.set_environment("JIG_SEED", a.substr("--seed=".length()))
	var world: Node3D = load("res://scripts/world_view.gd").new()
	world.db_path = ":memory:"
	world.player_name = "Route"
	add_child(world)
	var conn: Node = world.conn
	while conn.own_id() < 0 or not world.views.has(conn.own_id()):
		await get_tree().process_frame
	world.map.log_steps = true
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)  # the cost of a frame, not the screen's rhythm
	var stops: Array = []
	for stop in STOPS:
		_draw_calls = 0
		_nodes = 0
		world.map.step_log.clear()
		var from_here: Vector2 = conn.entity_position(conn.own_id())
		var began := Time.get_ticks_usec()
		conn.say("::tele " + stop)
		var arrival: Array = await _sample_until(func() -> bool:
			return Vector2(conn.entity_position(conn.own_id())).distance_to(from_here) >= 3.0, LIMIT_S)
		var arrival_ms := (Time.get_ticks_usec() - began) / 1000.0
		world.rig.snap_to(world.views[conn.own_id()].position)
		await get_tree().create_timer(SETTLE_S).timeout
		var arrival_calls := _draw_calls
		_draw_calls = 0
		var idle: Array = await _sample_frames(IDLE_FRAMES)
		var idle_draw_calls := _draw_calls
		var start: Vector2 = conn.entity_position(conn.own_id())
		conn.walk_to(floori(start.x) + WALK_TILES, floori(start.y), false)
		var walk: Array = await _sample_until(func() -> bool:
			return Vector2(conn.entity_position(conn.own_id())).distance_to(start) >= WALK_TILES - 0.5, LIMIT_S)
		stops.append({"name": stop, "arrival_ms": arrival_ms, "arrival_us": arrival, "idle_us": idle, "walk_us": walk,
			"idle_draw_calls": idle_draw_calls, "draw_calls_max": maxi(arrival_calls, _draw_calls), "nodes_max": _nodes,
			"steps": world.map.step_log.duplicate(), "squares": world.map.square_stats(),
			"memory_mb": Performance.get_monitor(Performance.MEMORY_STATIC) / 1048576.0})
	var jumps: Array = await _measure_jumps(world, conn)
	var report := {"resolution": [get_window().size.x, get_window().size.y], "stops": stops, "jumps": jumps}
	var file := FileAccess.open(out_path, FileAccess.WRITE)
	if file == null:
		print("ROUTE_PROFILE_FAIL:cannot write ", out_path)
		get_tree().quit(1)
		return
	file.store_string(JSON.stringify(report))
	file.close()
	print("ROUTE_PROFILE_OK:", out_path)
	conn.shutdown()
	get_tree().quit(0)

## Announced jumps (`::jump`), there and back and there again, because a later jump can cost what a first does not. Per jump:
## `heard_ms` until the notice reached us, the frames of the notice and of the second after landing, and the build steps.
func _measure_jumps(world: Node3D, conn: Node) -> Array:
	var out: Array = []
	for place in JUMPS:
		world.map.step_log.clear()
		var began := Time.get_ticks_usec()
		var from_here: Vector2 = conn.entity_position(conn.own_id())
		conn.say("::jump %s in=%d" % [place, JUMP_TICKS])
		var before: Array = await _sample_until(func() -> bool: return world.departure.active(), LIMIT_S)
		var heard_ms := (Time.get_ticks_usec() - began) / 1000.0
		var notice: Array = await _sample_until(func() -> bool:
			return Vector2(conn.entity_position(conn.own_id())).distance_to(from_here) >= 3.0, LIMIT_S)
		var notice_steps: Array = world.map.step_log.duplicate()
		world.map.step_log.clear()
		var arrival: Array = await _sample_frames(40)
		var entry := {"to": place, "heard_ms": heard_ms, "before_us": before, "notice_us": notice, "arrival_us": arrival,
			"notice_steps": notice_steps, "arrival_steps": world.map.step_log.duplicate()}
		print("JUMP %-9s heard %5.0f ms (worst %4d ms) | notice %3d frames, worst %4d ms | arrival worst %4d ms" % [place,
			heard_ms, _worst(before), notice.size(), _worst(notice), _worst(arrival)])
		out.append(entry)
		await get_tree().create_timer(SETTLE_S).timeout
	return out

func _worst(frames: Array) -> int:
	return (int(frames.max()) / 1000) if not frames.is_empty() else 0

## Frame times (µs) until `done` is true, or `limit_s` has passed.
func _sample_until(done: Callable, limit_s: float) -> Array:
	var frames: Array = []
	var give_up := Time.get_ticks_msec() + int(limit_s * 1000.0)
	while Time.get_ticks_msec() < give_up:
		frames.append(await _one_frame())
		if done.call():
			break
	return frames

func _sample_frames(count: int) -> Array:
	var frames: Array = []
	for i in count:
		frames.append(await _one_frame())
	return frames

func _one_frame() -> int:
	var before := Time.get_ticks_usec()
	await get_tree().process_frame
	_draw_calls = maxi(_draw_calls, int(Performance.get_monitor(Performance.RENDER_TOTAL_DRAW_CALLS_IN_FRAME)))
	_nodes = maxi(_nodes, int(Performance.get_monitor(Performance.OBJECT_NODE_COUNT)))
	return Time.get_ticks_usec() - before
