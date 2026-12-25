extends Node
## The part of the world smoke that joins a real `server --online` on this machine the way a player does (`main.gd`):
## waits in line while it is full, plays, has its line cut, gets back in by itself, and leaves. The line goes through a
## small relay here, which is what gets cut. `--line-shots=<folder>` in a windowed run saves pictures of the queue text
## and the panel over the world.

const PASSWORD := "a long enough password"
const NAME := "Line Smoke"
const PATIENCE_MS := 20000
## Where the character goes before the cut: in front of Odile's counter, so that the bank can be open.
const COUNTER := Vector2i(54, 31)
## Open ground to walk to afterwards.
const AFTER := Vector2i(50, 31)

## Carries bytes both ways until it is cut. While `refusing`, whoever connects is hung up on at once.
class Relay extends Node:
	var listener := TCPServer.new()
	var server_port := 0
	var refusing := false
	var refused := 0
	var pairs: Array = []  # [client, server], both `StreamPeerTCP`

	func open(to_port: int) -> int:
		process_mode = Node.PROCESS_MODE_ALWAYS
		server_port = to_port
		return listener.get_local_port() if listener.listen(0, "127.0.0.1") == OK else 0

	func cut() -> void:
		for pair: Array in pairs:
			for end: StreamPeerTCP in pair:
				end.disconnect_from_host()
		pairs.clear()

	func _process(_delta: float) -> void:
		while listener.is_connection_available():
			var client := listener.take_connection()
			if refusing:
				refused += 1
				client.disconnect_from_host()
				continue
			var upstream := StreamPeerTCP.new()
			upstream.connect_to_host("127.0.0.1", server_port)
			pairs.append([client, upstream])
		for pair: Array in pairs.duplicate():
			for end: StreamPeerTCP in pair:
				end.poll()
			if pair[1].get_status() == StreamPeerTCP.STATUS_CONNECTING:
				continue
			_carry(pair[0], pair[1])
			_carry(pair[1], pair[0])
			if pair.any(func(end: StreamPeerTCP) -> bool: return end.get_status() != StreamPeerTCP.STATUS_CONNECTED):
				for end: StreamPeerTCP in pair:
					end.disconnect_from_host()
				pairs.erase(pair)

	func _carry(from: StreamPeerTCP, to: StreamPeerTCP) -> void:
		if from.get_status() != StreamPeerTCP.STATUS_CONNECTED or to.get_status() != StreamPeerTCP.STATUS_CONNECTED:
			return
		var waiting := from.get_available_bytes()
		if waiting > 0:
			var got := from.get_data(waiting)
			if got[0] == OK:
				to.put_data(got[1])

## Somebody else on the server, connected straight to it, keeping count of what it is told about us.
class Peer:
	var conn: Node
	var in_world := false
	var ids_of_us := {}  # every entity id that has come into view under our name
	var in_view := {}  # entity ids of ours in view now

	func pump() -> void:
		if not in_world:
			in_world = conn.sign_in_progress().state == "in"
		for event: Dictionary in conn.poll_events():
			if event.type == "entered" and event.kind != "npc" and event.name == NAME:
				ids_of_us[event.id] = true
				in_view[event.id] = true
			elif event.type == "left":
				in_view.erase(event.id)

var _server := {}
var _peers: Array[Peer] = []
var _shots := ""

## Returns "" if all of it worked. Run from a smoke that is a child of `main.gd`.
func check(args: PackedStringArray) -> String:
	var server_path := ""
	for arg in args:
		if arg.begins_with("--server="):
			server_path = arg.substr("--server=".length())
		elif arg.begins_with("--line-shots="):
			_shots = arg.substr("--line-shots=".length())
	var db := OS.get_temp_dir().path_join("line_smoke_%d.db" % OS.get_process_id())
	_forget(db)
	var port := await _start_server(server_path, db)
	var problem := "the server did not say where it listens" if port == 0 else await _play(port)
	for peer in _peers:
		peer.conn.shutdown()
		peer.conn.queue_free()
	var main := get_parent().get_parent()
	if main.world != null:
		main.world.conn.shutdown()
		main._leave_world()
	for screen in main.get_children().filter(func(c: Node) -> bool: return c.has_method("show_place")):
		screen.queue_free()
	if _server.has("pid"):
		OS.kill(_server.pid)  # our own child
		await _until(func() -> bool: return not OS.is_process_running(_server.pid))
	_forget(db)
	return problem

func _forget(db: String) -> void:
	for suffix: String in ["", "-wal", "-shm"]:
		DirAccess.remove_absolute(db + suffix)

## A server with accounts and room for two, on a port of its choosing. 0 if it did not start.
func _start_server(path: String, db: String) -> int:
	# A new character stands at the spawn, and the server's log stays short enough for the pipe nobody reads.
	OS.set_environment("SKIP_ARRIVAL", "1")
	OS.set_environment("RUST_LOG", "off")
	var content: String = load("res://scripts/content_folder.gd").path()
	_server = OS.execute_with_pipe(path, ["--online", "--port", "0", "--max-players", "2", "--db", db,
			"--content", content, "--exit-on-stdin-close"], false)
	OS.unset_environment("SKIP_ARRIVAL")
	OS.unset_environment("RUST_LOG")
	if _server.is_empty():
		return 0
	var said := [""]
	var listening := func() -> bool:
		said[0] += _server.stdio.get_buffer(256).get_string_from_utf8()
		return said[0].contains("LISTENING ") and said[0].ends_with("\n")
	if not await _until(listening):
		return 0
	return said[0].strip_edges().get_slice(":", said[0].get_slice_count(":") - 1).to_int()

func _join(port: int, name: String) -> Peer:
	var peer := Peer.new()
	peer.conn = ClassDB.instantiate("GameConnection")
	add_child(peer.conn)
	var content: String = load("res://scripts/content_folder.gd").path()
	peer.conn.begin_sign_in("127.0.0.1", port, name, PASSWORD, true, content, "")
	_peers.append(peer)
	await _until(func() -> bool:
		_pump()
		return peer.in_world)
	return peer

func _pump() -> void:
	for peer in _peers:
		peer.pump()

func _play(port: int) -> String:
	var main := get_parent().get_parent()
	var relay := Relay.new()
	add_child(relay)
	var through := relay.open(port)
	var watcher := await _join(port, "Onlooker")
	var other := await _join(port, "Filler")
	if not watcher.in_world or not other.in_world:
		return "the others could not get in"

	# The server is full: in line, then in without doing anything more.
	var screen: Control = main._show_login("", false)
	screen.online_box.button_pressed = true
	screen.server_field.text = "127.0.0.1:%d" % through
	screen.password_field.text = PASSWORD
	screen.create_box.button_pressed = true
	if not screen.submit_text(NAME):
		return "the login screen refused: " + screen.error_text()
	if not screen.password_field.text.is_empty():
		return "the password stayed in its field"
	if not await _until(func() -> bool:
			_pump()
			return screen.status.text == "The server is full. You are number 1 in line."):
		return "not told our place: '%s' '%s'" % [screen.status.text, screen.error_text()]
	await _shot("queue")
	other.conn.shutdown()
	if not await _until(func() -> bool:
			_pump()
			return main.world != null and _standing(main.world)):
		return "never got in from the queue: '%s'" % ["" if not is_instance_valid(screen) else screen.error_text()]

	var world: Node3D = main.world
	var conn: Node = world.conn
	var elsewhere := await _not_on_the_server(world, through)
	if not elsewhere.is_empty():
		return "after signing in, " + elsewhere
	var own: int = conn.own_id()
	conn.walk_to(COUNTER.x, COUNTER.y, true)
	watcher.conn.walk_to(COUNTER.x - 2, COUNTER.y, true)
	if not await _until(func() -> bool:
			_pump()
			return _tile(conn.entity_position(own)) == COUNTER, 2 * PATIENCE_MS):
		return "never reached the counter (at %s)" % [conn.entity_position(own)]
	var odile := -1
	for id: int in world.npcs:
		if world.npcs[id].name == "Odile":
			odile = id
	if odile < 0:
		return "Odile is nowhere to be seen"
	await get_tree().create_timer(0.4).timeout
	conn.interact_npc(odile, 0, false)
	if not await _until(func() -> bool:
			_pump()
			return world.bank.visible):
		return "the bank did not open before the cut"

	# Cut, and held shut long enough to see the panel count and a try fail.
	relay.refusing = true
	relay.cut()
	if not await _until(func() -> bool:
			_pump()
			return main.line_panel != null):
		return "the cut line was not noticed"
	var panel: CanvasLayer = main.line_panel
	if world.process_mode != Node.PROCESS_MODE_DISABLED:
		return "the world goes on under the panel"
	if not await _until(func() -> bool:
			_pump()
			return relay.refused >= 2 and panel.note.text == "117 seconds left", 10000):
		return "tries: %d, panel says '%s' '%s'" % [relay.refused, panel.heading.text, panel.note.text]
	if panel.heading.text != "The line has dropped. Trying again...":
		return "the panel says '%s'" % panel.heading.text
	await _shot("line_dropped")
	relay.refusing = false
	var before := world.get_instance_id()  # the world itself is about to be freed
	if not await _until(func() -> bool:
			_pump()
			return main.line_panel == null and main.world != null and main.world.get_instance_id() != before \
					and _standing(main.world)):
		return "did not get back in"
	await get_tree().create_timer(1.0).timeout
	_pump()
	world = main.world
	conn = world.conn
	elsewhere = await _not_on_the_server(world, through)
	if not elsewhere.is_empty():
		return "after coming back, " + elsewhere
	if conn.own_id() != own:
		return "came back as entity %d, was %d" % [conn.own_id(), own]
	if main.get_children().filter(func(c: Node) -> bool: return c.has_method("open_editor")).size() != 1:
		return "more than one world is left"
	if NAME in world.others.values() or world.others.size() != 1:
		return "others in view are %s" % [world.others]
	if world.views.size() - world.npcs.size() != 2:
		return "%d people shown, expected ourselves and the onlooker" % (world.views.size() - world.npcs.size())
	for window: Control in [world.bank, world.shop, world.trade, world.exchange, world.making, world.dialogue]:
		if window.visible:
			return "a window is open after coming back: %s" % window.get_script().resource_path
	if watcher.ids_of_us.keys() != [own]:
		return "the onlooker saw us as %s" % [watcher.ids_of_us.keys()]
	await _shot("back_in")

	# Walking by order, then by the keys: the server hears both, or the onlooker would not see us move.
	conn.walk_to(AFTER.x, AFTER.y, true)
	if not await _until(func() -> bool:
			_pump()
			return _tile(conn.entity_position(own)) == AFTER \
					and _tile(watcher.conn.entity_position(own)) == AFTER):
		return "walking does not work after coming back (we %s, seen %s)" % [conn.entity_position(own),
				watcher.conn.entity_position(own)]
	var from: Vector2 = conn.entity_position(own)
	world.rig.controls = world.rig.BEHIND  # the keys steer
	_hold(KEY_W, true)
	await get_tree().create_timer(0.8).timeout
	_hold(KEY_W, false)
	if not await _until(func() -> bool:
			_pump()
			var at: Vector2 = conn.entity_position(own)
			return at.distance_to(from) > 1.0 and at.distance_to(watcher.conn.entity_position(own)) < 0.2):
		return "steering does not work after coming back (from %s, we %s, seen %s)" % [from, conn.entity_position(own),
				watcher.conn.entity_position(own)]

	# Logging out is said, so the character goes at once, not after the half minute a dropped line gets.
	world._log_out()
	if main.world != null:
		return "Log out did not leave the world"
	if not await _until(func() -> bool:
			_pump()
			return watcher.in_view.is_empty(), 5000):
		return "the character stayed after logging out"
	return ""

## "" if `world` plays on the server behind port `through` and started none of its own. A server of its own would have
## another port, be a child process, and have no onlooker in it.
func _not_on_the_server(world: Node3D, through: int) -> String:
	var conn: Node = world.conn
	if conn.server_port() != through:
		return "the world is on port %d, not %d" % [conn.server_port(), through]
	if conn.process_stats().server_mb >= 0.0:
		return "a local server was started"
	if not await _until(func() -> bool:
			_pump()
			return "Onlooker" in world.others.values()):
		return "the onlooker is not there: %s" % [world.others]
	return ""

func _standing(world: Node3D) -> bool:
	return world.conn.own_id() >= 0 and world.views.has(world.conn.own_id())

func _shot(name: String) -> void:
	if _shots.is_empty():
		return
	for i in 30:
		await get_tree().process_frame
		_pump()
	await RenderingServer.frame_post_draw
	var path := _shots.path_join(name + ".png")
	get_viewport().get_texture().get_image().save_png(path)
	print("SHOT_SAVED:", path)

func _hold(key: Key, down: bool) -> void:
	var event := InputEventKey.new()
	event.physical_keycode = key
	event.pressed = down
	Input.parse_input_event(event)
	Input.flush_buffered_events()

func _tile(p: Vector2) -> Vector2i:
	return Vector2i(floori(p.x), floori(p.y))

func _until(cond: Callable, patience := PATIENCE_MS) -> bool:
	var deadline := Time.get_ticks_msec() + patience
	while Time.get_ticks_msec() < deadline:
		if cond.call():
			return true
		await get_tree().process_frame
	return false
