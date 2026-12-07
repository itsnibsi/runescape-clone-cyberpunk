extends Node
## Headless check of the dev world scene, run with `-- --quit-after-world-smoke --server=<path>`.
## Drives the real click path (screen position -> ray -> tile -> intent), the destination flag, the sky-click guard
## and entity views for a second player joining and leaving. Prints `WORLD_OK` or `WORLD_FAIL:<reason>`.

const TIMEOUT_MS := 10000

func run(_args: PackedStringArray) -> void:
	get_tree().root.size = Vector2i(1280, 720)  # headless starts at 64x64, smaller than the menu
	var world: Node3D = load("res://scripts/world_view.gd").new()
	world.db_path = ":memory:"
	world.player_name = "World Smoke"
	add_child(world)
	var conn: Node = world.conn
	if not await _until(func() -> bool: return conn.own_id() >= 0 and world.views.has(conn.own_id())):
		return _fail("no own entity view (%s)" % conn.last_error())

	# The world is built from the map data: the town's two squares, with their ground and props.
	var home: Array = [Vector2i(0, 0), Vector2i(1, 0)]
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

	world.hover_at(size / 2.0)
	if world.destination_marker.visible or world.target_marker.visible:
		return _fail("hovering marked the ground")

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
		await get_tree().process_frame
		if not world.destination_marker.visible or _tile_of(world.destination_marker.position) != target:
			return _fail("the clicked tile is not marked")
		if not await _until(func() -> bool: return _tile(conn.entity_position(own)) == target and not world.has_destination):
			return _fail("never arrived at %s (at %s, flag %s)" % [target, conn.entity_position(own), world.has_destination])
		await get_tree().process_frame
		if world.destination_marker.visible:
			return _fail("the destination stayed marked after arriving")
		# Let the camera settle on the player before the next click.
		world.rig.snap_to(world.views[own].position)
		await get_tree().process_frame

	# Compared this way so that a script error inside the check (which returns null) cannot pass.
	var problem: Variant = await _interaction(world, conn)
	if not (problem is String and problem.is_empty()):
		return _fail(str(problem))

	var wrong: Variant = await _minimap(world, conn)
	if not (wrong is String and wrong.is_empty()):
		return _fail(str(wrong))

	var peer: Node = ClassDB.instantiate("GameConnection")
	add_child(peer)
	if not peer.connect_to("127.0.0.1", conn.server_port(), "Peer Two"):
		return _fail("peer could not connect: " + peer.last_error())
	if not await _until(func() -> bool:
		peer.poll_events()
		return world.views.size() - world.npcs.size() == 2):
		return _fail("no view for the second player (views: %d)" % world.views.size())
	peer.shutdown()
	if not await _until(func() -> bool: return world.views.size() - world.npcs.size() == 1):
		return _fail("the second player's view was not removed")

	print("WORLD_OK")
	world.conn.shutdown()
	get_tree().quit(0)

## Mara's menu, examine, hover, talking, salvaging and running. Returns what went wrong, or an empty string.
func _interaction(world: Node3D, conn: Node) -> Variant:
	var own: int = conn.own_id()
	var mara := -1
	for id: int in world.npcs:
		if world.npcs[id].name == "Mara":
			mara = id
	if mara < 0 or not world.views.has(mara):
		return "Mara is not in the world"
	if not await _until(func() -> bool: return world.views[mara].clip() == "Idle" and world.views[own].clip() == "Idle"):
		return "standing people play %s and %s" % [world.views[mara].clip(), world.views[own].clip()]
	world.rig.snap_to(world.views[own].position)
	await get_tree().process_frame
	var on_mara: Vector2 = world.rig.camera.unproject_position(world.views[mara].position + Vector3(0.0, 1.0, 0.0))

	if not await _until(func() -> bool:
		world.hover_at(on_mara)
		return world.hover_text() == "Talk to Mara"):
		return "hovering Mara says '%s'" % world.hover_text()
	world.open_menu(on_mara)
	var texts: Array = world.menu.entry_texts()
	for wanted: String in ["Talk to Mara", "Walk here", "Examine Mara", "Cancel"]:
		if not texts.has(wanted):
			return "Mara's menu is %s" % [texts]
	var stood := _tile(conn.entity_position(own))
	world.menu.choose(texts.find("Examine Mara"))
	if world.menu.visible or not world.messages.lines().has("Counting something, and not pleased with the total."):
		return "examine showed %s" % [world.messages.lines()]
	if _tile(conn.entity_position(own)) != stood:
		return "examining moved the player"

	# A menu opened in a corner stays on screen.
	var screen: Rect2 = world.get_viewport().get_visible_rect()
	for corner: Vector2 in [Vector2.ZERO, screen.size - Vector2.ONE]:
		world.open_menu(corner)
		if not screen.encloses(world.menu.get_global_rect()):
			return "menu at %s covers %s of %s" % [corner, world.menu.get_global_rect(), screen]
		world.menu.close()

	# The same through real mouse events: right click opens the menu, a click on a row chooses it.
	_press(world, on_mara, MOUSE_BUTTON_RIGHT)
	if not world.menu.visible:
		return "right click opened no menu"
	await get_tree().process_frame
	var said: int = world.messages.lines().size()
	var row: Control = world.menu.row(world.menu.entry_texts().find("Examine Mara"))
	_press(world, row.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if world.menu.visible or world.messages.lines().size() != said + 1:
		return "clicking a menu row did not choose it"
	_press(world, on_mara, MOUSE_BUTTON_RIGHT)
	_press(world, Vector2(900.0, 100.0), MOUSE_BUTTON_LEFT)
	if world.menu.visible or world.has_destination:
		return "clicking beside the menu should only close it"

	if not world.click_at(on_mara):
		return "left click on Mara did nothing"
	await get_tree().process_frame
	if world.selected_name() != "Mara" or not world.target_marker.visible:
		return "Mara was not marked ('%s')" % world.selected_name()
	# Their line is in the message box with their name, and over their head.
	var line := "Forty-one. It was forty-one yesterday."
	if not await _until(func() -> bool: return world.messages.lines().has("Mara: " + line)):
		return "Mara never answered: %s" % [world.messages.lines()]
	if world.views[mara].speech() != line:
		return "over Mara's head: '%s'" % world.views[mara].speech()
	var beside := (_tile(conn.entity_position(mara)) - _tile(conn.entity_position(own))).abs()
	if beside.x + beside.y != 1:
		return "talked from %s" % [_tile(conn.entity_position(own))]

	if not await _until(func() -> bool: return world.selected_name() == "" and not world.target_marker.visible):
		return "Mara stayed marked after answering"

	var heaps: Array = world.map.targets().filter(func(t: Dictionary) -> bool: return t.name == "Slag heap")
	if heaps.is_empty() or heaps[0].options != PackedStringArray(["Salvage"]) or heaps[0].id <= 0:
		return "slag heaps are %s" % [heaps]
	world.run_enabled = true
	world.perform({"kind": "option", "option": 0, "target": heaps[0]})
	await get_tree().process_frame
	if world.selected_name() != "Slag heap" or not world.target_marker.visible:
		return "the heap was not marked"
	if not await _until(func() -> bool: return world.messages.lines().has("You have nothing to salvage with yet.")):
		return "salvaging got %s" % [world.messages.lines()]
	if world.energy >= 100.0:
		return "running cost no energy"
	world.run_enabled = false

	# W A S D turn and tilt the camera.
	world.rig.set_angles(0.0, deg_to_rad(52.0))
	for press: Array in [[KEY_A, Vector2(-1, 0)], [KEY_D, Vector2(1, 0)], [KEY_W, Vector2(0, 1)], [KEY_S, Vector2(0, -1)]]:
		var from_angles := Vector2(world.rig.yaw, world.rig.pitch)
		_hold(press[0], true)
		for i in 5:
			await get_tree().process_frame
		_hold(press[0], false)
		await get_tree().process_frame
		var turned: Vector2 = Vector2(world.rig.yaw, world.rig.pitch) - from_angles
		if turned.dot(press[1]) <= 0.0 or absf(turned.cross(press[1])) > 0.0001:
			return "%s moved the camera by %s" % [OS.get_keycode_string(press[0]), turned]
	world.rig.set_angles(0.0, deg_to_rad(52.0))

	# R pressed on the way somewhere takes effect without another click.
	var from := _tile(conn.entity_position(own))
	world.perform({"kind": "option", "option": 0, "target": heaps[0]})
	world.perform({"kind": "walk", "tile": from + Vector2i(-14, 0)})
	if world.selected_name() != "":
		return "walking away kept '%s' selected" % world.selected_name()
	if not await _until(func() -> bool: return _tile(conn.entity_position(own)) != from):
		return "never set off"
	if not await _until(func() -> bool: return world.views[own].clip() == "Walk"):
		return "walking plays %s" % world.views[own].clip()
	var before: float = world.energy
	var key := InputEventKey.new()
	key.keycode = KEY_R
	key.pressed = true
	world.get_viewport().push_input(key, true)
	if not await _until(func() -> bool: return world.energy < before):
		return "pressing R on the way did not start a run"
	if not await _until(func() -> bool: return world.views[own].clip() == "Run"):
		return "running plays %s" % world.views[own].clip()
	if not await _until(func() -> bool: return world.views[own].clip() == "Idle"):
		return "after arriving it still plays %s" % world.views[own].clip()
	# Back to where the rest of the checks expect the player.
	world.perform({"kind": "walk", "tile": from})
	if not await _until(func() -> bool: return _tile(conn.entity_position(own)) == from):
		return "never came back"
	return ""

## The minimap: its geometry, its picture, and what its clicks do. Returns what went wrong, or an empty string.
func _minimap(world: Node3D, conn: Node) -> Variant:
	var math: Script = load("res://scripts/minimap_math.gd")
	var painter: Script = load("res://scripts/minimap_painter.gd")
	var size := Vector2(200.0, 200.0)
	var here := Vector2(40.5, 30.5)
	var north := here + Vector2(0.0, 4.0)
	# Facing north, north is up; facing west (yaw +90), north is to the right.
	for wanted: Array in [[0.0, Vector2(100.0, 80.0)], [PI / 2.0, Vector2(120.0, 100.0)]]:
		var at: Vector2 = math.to_screen(north, here, wanted[0], 5.0, size)
		if at.distance_to(wanted[1]) > 0.01:
			return "at yaw %s north is drawn at %s" % [wanted[0], at]
	for yaw: float in [0.0, 1.0, -2.5, 7.0]:
		for scale: float in [3.0, 5.0, 9.0]:
			var point := Vector2(33.25, 41.75)
			var back: Vector2 = math.to_point(math.to_screen(point, here, yaw, scale, size), here, yaw, scale, size)
			if back.distance_to(point) > 0.001:
				return "yaw %s scale %s returns %s" % [yaw, scale, back]

	# The picture: water where the map has water, and a different colour from land.
	var library: RefCounted = world.map.library
	var data: Dictionary = library.square(Vector2i(0, 0))
	var image: Image = painter.paint(Vector2i(0, 0), data, library)
	if image.get_size() != Vector2i(256, 256):
		return "the square's picture is %s" % [image.get_size()]
	var water := 0
	for row in 64:
		for column in 64:
			if data.rows[row][column] == "w":
				var pixel := image.get_pixel(column * 4 + 2, row * 4 + 2)
				water += int(pixel.is_equal_approx(image.get_pixel(column * 4 + 1, row * 4 + 1)) and pixel.b > pixel.r)
	if water == 0:
		return "no water on the picture"

	var map: Control = world.minimap
	var screen: Rect2 = world.get_viewport().get_visible_rect()
	for window: Vector2i in [Vector2i(1600, 900), Vector2i(1280, 720)]:
		get_tree().root.size = window
		await get_tree().process_frame
		screen = world.get_viewport().get_visible_rect()
		var rect := map.get_global_rect()
		if not screen.encloses(rect) or screen.end.x - rect.end.x > 24.0 or rect.position.y > 24.0:
			return "at %s the minimap is at %s" % [window, rect]

	# With the camera turned, a click 3 tiles along the screen's "up" walks 3 tiles that way (west).
	var own: int = conn.own_id()
	var from := _tile(conn.entity_position(own))
	world.rig.set_angles(PI / 2.0, deg_to_rad(52.0))
	await get_tree().process_frame
	var centre: Vector2 = map.map_rect().get_center()
	var up: Vector2 = centre + Vector2(0.0, -3.0 * map.pixels_per_tile())
	_press(world, up, MOUSE_BUTTON_LEFT)
	var target := from + Vector2i(-3, 0)
	if not world.has_destination or world.destination != target:
		return "a map click from %s set %s, expected %s" % [from, world.destination, target]
	if not await _until(func() -> bool: return _tile(conn.entity_position(own)) == target):
		return "never walked to %s" % target
	world.perform({"kind": "walk", "tile": from})
	if not await _until(func() -> bool: return _tile(conn.entity_position(own)) == from and not world.has_destination):
		return "never came back from the map click"

	# Hover, right click and scroll stay on the map.
	var distance: float = world.rig.distance
	var zoom: float = map.pixels_per_tile()
	world.hover_at(null)
	_press(world, up, MOUSE_BUTTON_RIGHT)
	if world.menu.visible:
		return "right click on the map opened a world menu"
	_press(world, up, MOUSE_BUTTON_WHEEL_UP)
	if world.rig.distance != distance or map.pixels_per_tile() <= zoom:
		return "scrolling the map: camera %s, map %s" % [world.rig.distance, map.pixels_per_tile()]
	for i in 30:
		_press(world, up, MOUSE_BUTTON_WHEEL_DOWN)
	if map.pixels_per_tile() < 3.0:
		return "the map zooms out to %s" % map.pixels_per_tile()
	_press(world, up, MOUSE_BUTTON_WHEEL_UP)
	if not map.covers(up) or map.covers(screen.get_center()):
		return "the map does not know what it covers"

	world.open_menu(screen.get_center())
	_press(world, up, MOUSE_BUTTON_LEFT)
	if world.menu.visible or world.has_destination:
		return "a map click with a menu open should only close it"

	_press(world, map.compass_rect().get_center(), MOUSE_BUTTON_LEFT)
	if world.rig.yaw != 0.0 or world.has_destination:
		return "the compass left yaw at %s" % world.rig.yaw
	if absf(world.rig.pitch - deg_to_rad(52.0)) > 0.001 or world.rig.distance != distance:
		return "the compass changed tilt or zoom"

	var running: bool = world.run_enabled
	_press(world, map.orb_rect().get_center(), MOUSE_BUTTON_LEFT)
	if world.run_enabled == running or world.has_destination:
		return "the run orb did not toggle run"
	_press(world, map.orb_rect().get_center(), MOUSE_BUTTON_LEFT)
	if world.run_enabled != running:
		return "the run orb did not toggle back"
	var compass: Rect2 = map.compass_rect()
	var orb: Rect2 = map.orb_rect()
	var area: Rect2 = map.map_rect()
	if not compass.has_point(area.position) or not orb.has_point(Vector2(area.end.x, area.position.y)):
		return "compass %s and orb %s are not on the corners of %s" % [compass, orb, area]
	return ""

func _hold(key: Key, down: bool) -> void:
	var event := InputEventKey.new()
	event.physical_keycode = key
	event.pressed = down
	Input.parse_input_event(event)
	Input.flush_buffered_events()

func _press(world: Node3D, at: Vector2, button: MouseButton) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = button
		event.pressed = pressed
		event.position = at
		event.global_position = at
		world.get_viewport().push_input(event, true)

## The tile under a world position (north is -z).
func _tile_of(at: Vector3) -> Vector2i:
	return Vector2i(floori(at.x), floori(-at.z))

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
