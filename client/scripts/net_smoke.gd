extends Node
## Headless end-to-end check, run with `-- --quit-after-net-smoke --server=<path to the server binary>`.
## Starts the local server, joins, walks 3 tiles east, waits for the interpolated position to arrive and prints
## `NET_OK:<player_id>:<x>:<y>`. Then it stops everything, starts a new server on the same database file, logs in
## as the same character and checks it stands where it stopped: `PERSIST_OK:<x>:<y>`. Any problem prints `NET_FAIL:<reason>` and exits with code 1.

const WorldView := preload("res://scripts/world_view.gd")
const TIMEOUT_S := 10.0

func run(args: PackedStringArray) -> void:
	var server_path := _arg_value(args, "--server=")
	if server_path.is_empty():
		return _fail("missing --server=<path>")
	var conn: Node = ClassDB.instantiate("GameConnection")
	if conn == null:
		return _fail("GameConnection class is not registered")
	add_child(conn)
	var db := OS.get_user_data_dir().path_join("net_smoke.db")
	_remove_db(db)
	if not conn.start_local(server_path, WorldView.content_path(), db, "Smoke Test"):
		return _fail("start_local failed: " + conn.last_error())

	var welcome := await _wait_for(conn, "welcomed", func(_e): return true)
	if welcome.is_empty():
		return _fail("no welcome within %ss" % TIMEOUT_S)
	var target := Vector2i(welcome.x + 3, welcome.y)
	conn.walk_to(target.x, target.y, false)

	var arrived := await _wait_until(conn, func():
		var p: Vector2 = conn.entity_position(conn.own_id())
		return conn.has_entity(conn.own_id()) and p.distance_to(Vector2(target)) < 0.01)
	if not arrived:
		return _fail("did not arrive at %s, last position %s" % [target, conn.entity_position(conn.own_id())])
	print("NET_OK:%d:%d:%d" % [welcome.player_id, target.x, target.y])
	conn.shutdown()

	var again: Node = ClassDB.instantiate("GameConnection")
	add_child(again)
	if not again.start_local(server_path, WorldView.content_path(), db, "smoke  test"):  # different spelling, same character
		return _fail("restart failed: " + again.last_error())
	var back := await _wait_for(again, "welcomed", func(_e): return true)
	if back.is_empty():
		return _fail("no welcome after the restart")
	if Vector2i(back.x, back.y) != target:
		return _fail("expected to resume at %s, welcomed at (%d, %d)" % [target, back.x, back.y])
	print("PERSIST_OK:%d:%d" % [back.x, back.y])
	again.shutdown()
	_remove_db(db)
	get_tree().quit(0)

func _remove_db(path: String) -> void:
	for suffix in ["", "-wal", "-shm"]:
		if FileAccess.file_exists(path + suffix):
			DirAccess.remove_absolute(path + suffix)

func _arg_value(args: PackedStringArray, prefix: String) -> String:
	for a in args:
		if a.begins_with(prefix):
			return a.substr(prefix.length())
	return ""

## Poll until an event of `type` satisfying `pred` shows up; returns it, or {} on timeout.
func _wait_for(conn: Node, type: String, pred: Callable) -> Dictionary:
	var deadline := Time.get_ticks_msec() + int(TIMEOUT_S * 1000)
	while Time.get_ticks_msec() < deadline:
		for e in conn.poll_events():
			if e.type == "disconnected":
				return {}
			if e.type == type and pred.call(e):
				return e
		await get_tree().process_frame
	return {}

func _wait_until(conn: Node, cond: Callable) -> bool:
	var deadline := Time.get_ticks_msec() + int(TIMEOUT_S * 1000)
	while Time.get_ticks_msec() < deadline:
		conn.poll_events()
		if cond.call():
			return true
		await get_tree().process_frame
	return false

func _fail(reason: String) -> void:
	print("NET_FAIL:", reason)
	get_tree().quit(1)
