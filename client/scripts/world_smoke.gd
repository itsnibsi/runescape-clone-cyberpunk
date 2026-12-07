extends Node
## Headless check of the dev world scene, run with `-- --quit-after-world-smoke --server=<path>`.
## Drives the real click path (screen position -> ray -> tile -> intent), the destination flag, the sky-click guard
## and entity views for a second player joining and leaving. Prints `WORLD_OK` or `WORLD_FAIL:<reason>`.

const TIMEOUT_MS := 10000

func run(_args: PackedStringArray) -> void:
	var world: Node3D = load("res://scripts/world_view.gd").new()
	world.db_path = ":memory:"
	world.player_name = "World Smoke"
	add_child(world)
	var conn: Node = world.conn
	if not await _until(func() -> bool: return conn.own_id() >= 0 and world.views.has(conn.own_id())):
		return _fail("no own entity view (%s)" % conn.last_error())

	# The world is built from the map data: the yard's square, with its ground and props.
	var home: Array = [Vector2i(0, 0)]
	if not await _until(func() -> bool: return world.map.loaded_squares() == home):
		return _fail("loaded squares are %s" % [world.map.loaded_squares()])
	var meshes: int = world.map.find_children("*", "MeshInstance3D", true, false).size()
	if meshes < 100:
		return _fail("only %d meshes in the world" % meshes)
	world.map.show_around(Vector2i(700, 700))
	if not world.map.loaded_squares().is_empty():
		return _fail("far squares were not dropped")
	world.map.show_around(Vector2i(70, 32))
	if world.map.loaded_squares() != home:
		return _fail("a neighbouring square was not loaded")

	var own: int = conn.own_id()
	var size: Vector2 = world.get_viewport().get_visible_rect().size
	var own_tile := _tile(conn.entity_position(own))
	var centre = world.tile_at_screen(size / 2.0)
	if centre != own_tile:
		return _fail("screen centre is %s, player stands on %s" % [centre, own_tile])

	world.rig.set_angles(0.0, deg_to_rad(20.0))
	if world.tile_at_screen(Vector2(size.x / 2.0, 0.0)) != null:
		return _fail("a ray into the sky hit the ground")
	if world.click_at(Vector2(size.x / 2.0, 0.0)):
		return _fail("clicking the sky sent a walk intent")
	world.rig.set_angles(0.0, deg_to_rad(52.0))

	# At yaw 0 the camera looks north: 3 m to the right on screen is 3 tiles east, 3 m away from the camera
	# (towards -z) is 3 tiles north. Offsets are taken from the player's body so a mirrored world cannot pass.
	for leg: Array in [[Vector3(3.0, 0.0, 0.0), Vector2i(3, 0)], [Vector3(0.0, 0.0, -3.0), Vector2i(0, 3)]]:
		var target: Vector2i = _tile(conn.entity_position(own)) + leg[1]
		var point: Vector3 = world.views[own].position + leg[0]
		var screen: Vector2 = world.rig.camera.unproject_position(point)
		if leg[1].y > 0 and screen.y >= size.y / 2.0:
			return _fail("north is not up on screen")
		if not world.click_at(screen):
			return _fail("clicking tile %s did not send an intent" % target)
		if not world.has_destination or world.destination != target:
			return _fail("destination flag at %s, expected %s" % [world.destination, target])
		if not await _until(func() -> bool: return _tile(conn.entity_position(own)) == target and not world.has_destination):
			return _fail("never arrived at %s (at %s, flag %s)" % [target, conn.entity_position(own), world.has_destination])
		# Let the camera settle on the player before the next click.
		world.rig.snap_to(world.views[own].position)
		await get_tree().process_frame

	var peer: Node = ClassDB.instantiate("GameConnection")
	add_child(peer)
	if not peer.connect_to("127.0.0.1", conn.server_port(), "Peer Two"):
		return _fail("peer could not connect: " + peer.last_error())
	if not await _until(func() -> bool:
		peer.poll_events()
		return world.views.size() == 2):
		return _fail("no view for the second player (views: %d)" % world.views.size())
	peer.shutdown()
	if not await _until(func() -> bool: return world.views.size() == 1):
		return _fail("the second player's view was not removed")

	print("WORLD_OK")
	world.conn.shutdown()
	get_tree().quit(0)

func _tile(p: Vector2) -> Vector2i:
	return Vector2i(floori(p.x), floori(p.y))

func _until(cond: Callable) -> bool:
	var deadline := Time.get_ticks_msec() + TIMEOUT_MS
	while Time.get_ticks_msec() < deadline:
		if cond.call():
			return true
		await get_tree().process_frame
	return false

func _fail(reason: String) -> void:
	print("WORLD_FAIL:", reason)
	get_tree().quit(1)
