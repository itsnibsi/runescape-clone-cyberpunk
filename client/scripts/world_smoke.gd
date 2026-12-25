extends Node
## Headless check of the dev world scene, run with `-- --quit-after-world-smoke --server=<path>`.
## Drives the real click path (screen position -> ray -> tile -> intent), the destination flag, the sky-click guard
## and entity views for a second player joining and leaving. Prints `WORLD_OK` or `WORLD_FAIL:<reason>`.

const TIMEOUT_MS := 10000
const FELLED := "the sweeper went before "
const UiThemeOf := preload("res://scripts/ui/ui_theme.gd")
const GroundItemsOf := preload("res://scripts/ground_items.gd")
const TileSpaceOf := preload("res://scripts/tile_space.gd")
const Accessibility := preload("res://scripts/ui/accessibility.gd")
## Every check, in the order they run. A part may lean on what an earlier part of its own group left behind (`banking`
## needs the gear `dressing` puts on), never on another group: `studio godot world` runs the groups side by side.
const GROUPS := [
	["interaction", "minimap", "windows", "chat", "panels", "dev_tools", "skyline", "wildlife", "life", "clicking", "steering"],
	["carrying", "dressing", "banking", "shopping", "cutaway", "second_player", "trading", "exchange", "overhead"],
	["gathering", "click_through", "abilities", "dying", "guarded", "dodging", "shooting", "jumping", "instance", "logging_out",
			"dropped_line"],
]

func run(args: PackedStringArray) -> void:
	get_tree().root.size = Vector2i(1920, 1080)  # headless starts at 64x64, smaller than the menu
	var world: Node3D = load("res://scripts/world_view.gd").new()
	world.db_path = ":memory:"
	world.player_name = "World Smoke"
	add_child(world)
	var conn: Node = world.conn
	if not await _until(func() -> bool: return conn.own_id() >= 0 and world.views.has(conn.own_id())):
		return _fail("no own entity view (%s)" % conn.last_error())

	# A new character rides in from the tunnel; the smoke test starts where a settled player does, at the map spawn.
	world.chat.submit_text("::tele 32 23")
	if not await _until(func() -> bool: return conn.entity_position(conn.own_id()).x > 0.0):
		return _fail("::tele 32 23 did not move us out of the arrival ride (at %s)" % [conn.entity_position(conn.own_id())])
	if not await _until(func() -> bool: return not world.riding and not world.rig.locked and not world.cinema.active):
		return _fail("the arrival ride and its camera did not release after the teleport")
	# Ending the ride starts a look-round camera move; let it finish, then start from the settled player's defaults.
	# The move is as long as the usual wait, and longer when frames are slow.
	if not await _until(func() -> bool: return world.rig._move == null, 4 * TIMEOUT_MS):
		return _fail("the camera move after the ride never finished")
	world.rig.distance = 14.0

	# The world is built from the map data: the square we stand in and its eight neighbours (the town and the ground around it).
	var home: Array = []
	for sx in range(-1, 2):
		for sy in range(-1, 2):
			home.append(Vector2i(sx, sy))
	if not await _until(func() -> bool: return world.map.loaded_squares() == home):
		return _fail("loaded squares are %s" % [world.map.loaded_squares()])
	if not await _until(func() -> bool: return world.map.warm_left() == 0):
		return _fail("models were not all loaded ahead: %d left" % world.map.warm_left())
	var meshes: int = world.map.find_children("*", "MeshInstance3D", true, false).size()
	if meshes < 100:
		return _fail("only %d meshes in the world" % meshes)
	world.set_process(false)  # the world's own show_around, every frame, would pull the map back to the player
	world.map.show_around(Vector2i(700, 700))
	if not world.map.loaded_squares().is_empty():
		return _fail("far squares were not dropped")
	world.map.show_around(Vector2i(70, 32))
	var east: Array = []
	for sx in range(0, 3):
		for sy in range(-1, 2):
			east.append(Vector2i(sx, sy))
	if not world.map.loaded_squares().has(Vector2i(1, 0)):
		return _fail("the square you arrive on was not there at once")
	# Called every frame, as the world does for the player.
	if not await _until(func() -> bool:
		world.map.show_around(Vector2i(70, 32))
		return world.map.loaded_squares() == east):
		return _fail("a neighbouring square was not loaded: %s" % [world.map.loaded_squares()])
	# A place prepared ahead of a jump is built while the player is elsewhere; arriving then builds nothing.
	world.map.prepare(Vector2i(282, 43))
	if not await _until(func() -> bool:
		world.map.show_around(Vector2i(70, 32))
		return world.map.prepared_left() == 0):
		return _fail("the prepared place was not built: %d squares left" % world.map.prepared_left())
	world.map.log_steps = true
	world.map.step_log.clear()
	world.map.show_around(Vector2i(282, 43))
	world.map.log_steps = false
	var built_on_arrival: Array = world.map.step_log.filter(func(step: Dictionary) -> bool: return step.kind != "attach")
	if not built_on_arrival.is_empty():
		return _fail("arriving at a prepared place still built %s" % [built_on_arrival])
	if not world.map.loaded_squares().has(Vector2i(4, 0)):
		return _fail("the prepared square was not shown on arrival: %s" % [world.map.loaded_squares()])
	# A jump that is called off lets go of what it built.
	world.map.prepare(Vector2i(32, 32))
	world.map.cancel_prepare()
	if world.map.prepared_left() != 0:
		return _fail("a cancelled preparation still has %d squares to build" % world.map.prepared_left())
	world.set_process(true)

	# The tracker is put away while nothing is pinned, and comes back with the next pin.
	if not await _until(func() -> bool: return world.windows.is_closed("tracker")):
		return _fail("the tracker is showing with nothing pinned")
	var entries: Array = world.guide.journal().filter(func(e: Dictionary) -> bool: return e.state != "done")
	if entries.is_empty():
		return _fail("no quest in the journal to pin")
	world.toggle_pin(entries[0].name)
	if world.windows.is_closed("tracker"):
		return _fail("pinning a quest did not bring the tracker back")
	world.toggle_pin(entries[0].name)
	if not world.windows.is_closed("tracker"):
		return _fail("unpinning the last quest left the tracker showing")
	await get_tree().create_timer(0.5).timeout  # the layout reports above go out first: the server takes four intents a tick
	await get_tree().process_frame  # back at the start of a frame; the walk checks below count on it

	var own: int = conn.own_id()
	var size: Vector2 = world.get_viewport().get_visible_rect().size
	var own_tile := _tile(conn.entity_position(own))
	# The camera eases after the teleport above, so wait for it rather than assume it has arrived.
	world.rig.set_angles(0.0, deg_to_rad(52.0))
	var feet := func() -> Vector2: return world.rig.camera.unproject_position(world.views[own].position)
	await _until(func() -> bool: return absf(feet.call().x - size.x / 2.0) < 2.0 and world.tile_at_screen(feet.call()) == _tile(conn.entity_position(own)))
	own_tile = _tile(conn.entity_position(own))
	var centre: Variant = world.tile_at_screen(feet.call())
	if centre != own_tile or absf(feet.call().x - size.x / 2.0) > 2.0:
		return _fail("the tile under our feet on screen is %s, the player stands on %s" % [centre, own_tile])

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
		if "_flag" in world:
			return _fail("there is still a flag in the world")
		if leg[1].y > 0 and screen.y >= feet.call().y:
			return _fail("north is not up on screen")
		# A passer-by on that tile would take the click: let them move on.
		await _until(func() -> bool: return world._entries_at(screen)[0].kind == "walk")
		if not world.click_at(screen):
			return _fail("clicking tile %s did not send an intent" % target)
		if not world.has_destination or world.destination != target:
			return _fail("destination flag at %s, expected %s" % [world.destination, target])
		var opening: float = world.destination_marker.spread()
		await get_tree().process_frame
		if not world.destination_marker.visible or _tile_of(world.destination_marker.position) != target:
			return _fail("the clicked tile is not marked (visible %s, at %s, wanted %s, leg %s)" % [world.destination_marker.visible, _tile_of(world.destination_marker.position), target, leg])
		await get_tree().create_timer(0.3).timeout
		var open: float = world.destination_marker.spread()
		if opening > 0.05 or absf(open - Vector2(0.45, 0.45).length()) > 0.01:
			return _fail("the corners went from %s to %s" % [opening, open])
		if not await _until(func() -> bool: return _tile(conn.entity_position(own)) == target and not world.has_destination):
			return _fail("never arrived at %s (at %s, flag %s)" % [target, conn.entity_position(own), world.has_destination])
		await get_tree().process_frame
		if world.destination_marker.visible:
			return _fail("the destination stayed marked after arriving")
		# Let the camera settle on the player before the next click.
		world.rig.snap_to(world.views[own].position)
		await get_tree().process_frame

	# A tile with no way to it (off every map) is walked towards but never marked.
	var start: Vector2i = _tile(conn.entity_position(own))
	if not world._walk(Vector2i(start.x, -1000)):
		return _fail("the walk off the map was not sent")
	await get_tree().process_frame
	if world.has_destination or world.destination_marker.visible:
		return _fail("an unreachable tile was marked")
	if not world._walk(start):
		return _fail("the walk back was not sent")
	await get_tree().create_timer(0.3).timeout
	if not await _until(func() -> bool: return _tile(conn.entity_position(own)) == start and not world.has_destination):
		return _fail("never came back to %s (at %s)" % [start, conn.entity_position(own)])
	world.rig.snap_to(world.views[own].position)
	await get_tree().process_frame

	# `--only=guarded,shooting` runs just those parts, for whoever is fixing one; `--group=2` one group. Without
	# either, all of them.
	var parts: Array = []
	for group: Array in GROUPS:
		parts.append_array(group)
	for arg in args:
		if arg.begins_with("--only="):
			var only := arg.trim_prefix("--only=").split(",")
			parts = parts.filter(func(part: String) -> bool: return only.has(part))
		elif arg.begins_with("--group="):
			var number := arg.trim_prefix("--group=").to_int()
			if number < 1 or number > GROUPS.size():
				return _fail("there is no group %s" % arg)
			parts = GROUPS[number - 1]
	if parts.is_empty():
		return _fail("no such part: %s" % [args])
	for part: String in parts:
		if part in ["logging_out", "dropped_line"]:
			continue
		var problem: Variant = await _timed(part, Callable(self, "_" + part).bind(world, conn))
		# Compared this way so that a script error inside the check (which returns null) cannot pass.
		if not (problem is String and problem.is_empty()):
			return _fail(str(problem))

	world.conn.shutdown()
	await _put_away(world)
	if parts.has("logging_out"):
		var forgotten: Variant = await _timed("logging_out", _logging_out)
		if not (forgotten is String and forgotten.is_empty()):
			return _fail(str(forgotten))
	if parts.has("dropped_line"):
		var line: Node = load("res://scripts/line_smoke.gd").new()
		add_child(line)
		var lost: Variant = await _timed("dropped_line", line.check.bind(args))
		if not (lost is String and lost.is_empty()):
			return _fail(str(lost))
		line.queue_free()
	print("WORLD_OK")
	get_tree().quit(0)

## Free a world. The headless renderer sometimes looks up materials that have just gone, and `studio` lets that one error
## pass between these two lines (`Teardown` in `tools/studio/src/godot.rs`). They go the way errors go, to stay in order.
func _put_away(world: Node3D) -> void:
	printerr("PUTTING_AWAY")
	world.queue_free()
	await get_tree().process_frame
	await get_tree().process_frame
	printerr("PUT_AWAY")

func _timed(part: String, check: Callable) -> Variant:
	var began := Time.get_ticks_msec()
	var problem: Variant = await check.call()
	print("PART:%s %.1f s" % [part, (Time.get_ticks_msec() - began) / 1000.0])
	return problem

## Someone else comes into view, and leaves it.
func _second_player(world: Node3D, conn: Node) -> Variant:
	var peer: Node = ClassDB.instantiate("GameConnection")
	add_child(peer)
	if not peer.connect_to("127.0.0.1", conn.server_port(), "Peer Two"):
		return ("peer could not connect: " + peer.last_error())
	if not await _until(func() -> bool:
		for event: Dictionary in peer.poll_events():
			if event.type == "welcomed":
				peer.say("::tele 33 23")  # a new character rides in from the tunnel, far outside our view; come to us
		return world.views.size() - world.npcs.size() == 2):
		return ("no view for the second player (views: %d)" % world.views.size())
	peer.shutdown()
	if not await _until(func() -> bool: return world.views.size() - world.npcs.size() == 1):
		return ("the second player's view was not removed")
	return ""

## A trade with somebody at another client, asked for from the menu over them: offers, one taken back, two acceptances each.
func _trading(world: Node3D, conn: Node) -> Variant:
	world.chat.submit_text("::tele 32 23")
	world.chat.submit_text("::item scrap_steel 1")
	world.chat.submit_text("::item scrip 50")
	var peer: Node = ClassDB.instantiate("GameConnection")
	add_child(peer)
	if not peer.connect_to("127.0.0.1", conn.server_port(), "Peer Three"):
		return "peer could not connect: " + peer.last_error()
	var theirs := {}  # what the other client was last told, by event type
	var hear := func() -> void:
		for event: Dictionary in peer.poll_events():
			theirs[event.type] = event
			if event.type == "welcomed":
				for line: String in ["::tele 33 23", "::item copper_wire 1"]:
					peer.say(line)
	var until := func(cond: Callable) -> bool:
		return await _until(func() -> bool:
			hear.call()
			return cond.call())
	var holds := func(items: Array, item: String) -> int:
		var sum := 0
		for held: Dictionary in items:
			sum += held.count if world._library.item(held.item).name == item else 0
		return sum
	var packed := func(item: String) -> int: return holds.call(theirs.get("inventory", {}).get("items", []), item)
	var mine := func(item: String) -> int: return holds.call(world.slot_panels.inventory.items.values(), item)
	if not await until.call(func() -> bool: return world.others.size() == 1 and packed.call("Copper wire") == 1 and mine.call("Scrip") >= 50 and mine.call("Scrap steel") >= 1):
		return "the two are not ready to trade: %s, %s" % [world.others, theirs.get("inventory")]
	var before := [mine.call("Scrap steel"), mine.call("Copper wire"), mine.call("Scrip"), packed.call("Scrap steel")]
	var them: int = world.others.keys()[0]
	await _pause()
	var at: Vector2 = world.rig.camera.unproject_position(world.views[them].bounds().get_center())
	var target: Array = world.targets_at(at).filter(func(t: Dictionary) -> bool: return t.kind == "player")
	if target.is_empty():
		return "there is nobody to right-click at %s" % at
	await _press(world, at, MOUSE_BUTTON_RIGHT)
	var asks: int = world.menu.entry_texts().find("Trade with Peer Three")
	if asks < 0:
		return "the menu does not offer to trade: %s" % [world.menu.entry_texts()]
	world.menu.choose(asks)
	if not await until.call(func() -> bool: return "\n".join(world.messages.lines()).contains("You ask Peer Three to trade")):
		return "nobody was asked: %s" % [world.messages.lines().slice(-3)]
	peer.say("/accept")
	if not await until.call(func() -> bool: return world.trade.visible and theirs.has("trade")):
		return "the trade did not open: %s" % [world.messages.lines().slice(-3)]
	if world.trade.confirm or world._panel() != world.trade:
		return "the trade opened as '%s'" % world.trade.title()
	# Ours by the window's own menu words, theirs as their window would send it.
	var steel := -1
	for slot: int in world.trade.carried.items:
		if world.trade.carried.info(slot).name == "Scrap steel":
			steel = slot
	conn.send_intent("trade_offer", {"slot": steel, "item": world.trade.carried.items[steel].item, "amount": 1})
	var wire: Dictionary = theirs.inventory.items.filter(func(held: Dictionary) -> bool: return world._library.item(held.item).name == "Copper wire")[0]
	peer.send_intent("trade_offer", {"slot": wire.slot, "item": wire.item, "amount": 1})
	if not await until.call(func() -> bool: return world.trade.mine.items.size() == 1 and world.trade.theirs.items.size() == 1):
		return "the offers do not show: %s for %s" % [world.trade.mine.items, world.trade.theirs.items]
	peer.trade_accept(theirs.trade.revision)
	if not await until.call(func() -> bool: return world.trade.status_text().contains("has accepted")):
		return "their acceptance does not show: %s" % world.trade.status_text()
	peer.send_intent("trade_withdraw", {"slot": wire.slot, "item": wire.item, "amount": 1})
	if not await until.call(func() -> bool: return not world.trade.warning_text().is_empty() and world.trade.theirs.items.is_empty()):
		return "taking it back does not warn: '%s'" % world.trade.warning_text()
	if DisplayServer.get_name() != "headless":
		await _pause()
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("user://trade_smoke.png")
	peer.send_intent("trade_offer", {"slot": wire.slot, "item": wire.item, "amount": 1})
	for confirm: bool in [false, true]:
		if not await until.call(func() -> bool:
			return world.trade.confirm == confirm and theirs.trade.confirm == confirm and world.trade.theirs.items.size() == 1):
			return "the trade never came to its %s screen" % ("last" if confirm else "first")
		world.trade.accept_button.pressed.emit()
		peer.trade_accept(theirs.trade.revision)
	if not await until.call(func() -> bool: return not world.trade.visible and theirs.has("trade_closed")):
		return "the trade did not finish: %s" % world.trade.status_text()
	if not await until.call(func() -> bool: return mine.call("Copper wire") == before[1] + 1 and packed.call("Scrap steel") == before[3] + 1):
		return "the packs did not change hands"
	if mine.call("Scrap steel") != before[0] - 1 or packed.call("Copper wire") != 0 or mine.call("Scrip") != before[2]:
		return "the trade made or lost something: %s and %s" % [world.slot_panels.inventory.items, theirs.inventory]
	# One more, called off with Esc.
	theirs.erase("trade_closed")
	conn.trade_request(them)
	if not await until.call(func() -> bool: return Array(world.messages.lines().slice(-2)).any(func(l: String) -> bool: return l.contains("You ask Peer Three"))):
		return "nobody was asked again"
	peer.say("/accept")
	if not await until.call(func() -> bool: return world.trade.visible):
		return "a second trade did not open: %s" % [world.messages.lines().slice(-3)]
	_key(world, KEY_ESCAPE)
	if not await until.call(func() -> bool: return not world.trade.visible and theirs.has("trade_closed")):
		return "Esc did not call off the trade"
	peer.shutdown()
	if not await _until(func() -> bool: return world.others.is_empty()):
		return "the other trader's view was not removed"
	return ""

## The Exchange between two real clients that are never there together: one leaves copper wire with the clerk and logs
## out, the other buys it, and the seller logs back in for the Scrip.
func _exchange(world: Node3D, conn: Node) -> Variant:
	var window: Control = world.exchange
	var wire: int = world._library.id_of("item.copper_wire")
	var scrip: int = world._library.id_of("item.scrip")
	var holds := func(items: Array, item: int) -> int:
		var sum := 0
		for held: Dictionary in items:
			sum += held.count if held.item == item else 0
		return sum
	var mine := func(item: int) -> int: return holds.call(world.slot_panels.inventory.items.values(), item)
	await _stand_at(world, conn, Vector2i(53, 34))
	world.chat.submit_text("::item scrip 500")
	var clerk := -1
	for id: int in world.npcs:
		if world.npcs[id].name == "Sorrel":
			clerk = id
	if clerk < 0:
		return "the Exchange clerk is nowhere to be seen"

	var theirs := {}  # what the seller was last told, by event type
	var seller: Array[Node] = [null]
	var hear := func() -> void:
		for event: Dictionary in seller[0].poll_events():
			theirs[event.type] = event
			if event.type == "welcomed":
				seller[0].say("::tele 52 34")
	var until := func(cond: Callable) -> bool:
		return await _until(func() -> bool:
			if seller[0] != null:
				hear.call()
			return cond.call())
	var packed := func(item: int) -> int: return holds.call(theirs.get("inventory", {}).get("items", []), item)
	# Log the seller in and bring them to the window.
	var arrive := func() -> String:
		theirs.clear()
		seller[0] = ClassDB.instantiate("GameConnection")
		add_child(seller[0])
		if not seller[0].connect_to("127.0.0.1", conn.server_port(), "Peer Seller"):
			return "the seller could not connect: " + seller[0].last_error()
		if not await until.call(func() -> bool: return theirs.has("teleported") and world.others.size() == 1):
			return "the seller did not arrive: %s" % [world.others]
		await _pause()
		seller[0].interact_npc(clerk, 0, false)
		if not await until.call(func() -> bool: return theirs.has("exchange_opened")):
			return "the clerk did not open for the seller: %s" % [theirs.get("message")]
		return ""
	var leave := func() -> bool:
		seller[0].shutdown()
		seller[0].queue_free()
		seller[0] = null
		return await _until(func() -> bool: return world.others.is_empty())

	var wrong: String = await arrive.call()
	if not wrong.is_empty():
		return wrong
	seller[0].say("::item copper_wire 2")
	if not await until.call(func() -> bool: return packed.call(wire) >= 2):
		return "nothing to sell"
	var had: int = packed.call(wire)
	var purse: int = packed.call(scrip)
	seller[0].exchange_place(0, false, wire, 2, 100)
	if not await until.call(func() -> bool: return packed.call(wire) == had - 2 and theirs.has("exchange")):
		return "the sell offer was not taken: %s" % [theirs.get("message")]
	if not await leave.call():
		return "the seller did not leave"

	var money: int = mine.call(scrip)
	var carried: int = mine.call(wire)
	await _pause()
	conn.interact_npc(clerk, 0, false)
	if not await until.call(func() -> bool: return window.visible):
		return "the clerk did not open the Exchange"
	for i in 3:
		await get_tree().process_frame
	if world._panel() != window or window.tab != 0 or not window.card_text(0).begins_with("Empty"):
		return "the Exchange opens on page %d with '%s'" % [window.tab, window.card_text(0)]
	if world.veils.inventory.notice().is_empty():
		return "the inventory window is not shaded at the Exchange"
	_press(world, window.tab_button(1).get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	window.search.text = "copper w"
	window.search.text_changed.emit(window.search.text)
	if window.found().is_empty() or window.found()[0] != "Copper wire":
		return "the search finds %s" % [window.found()]
	window.want(wire)
	if not await until.call(func() -> bool: return window.price == 0 or window.shown_text("exchange.going") != ""):
		return "nothing is said about copper wire"
	window.set_amount(2)
	window.set_price(1000)
	if not window.place_button.disabled or window.refusal_text() != "Not enough Scrip.":
		return "an offer beyond the purse shows '%s'" % window.refusal_text()
	window.set_price(100)
	for i in 3:
		await get_tree().process_frame
	_press(world, window.place_button.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if not await until.call(func() -> bool: return window.offer(0).get("items", 0) == 2):
		return "the offer did not fill: %s, %s" % [window.offers, world.messages.lines().slice(-3)]
	if mine.call(scrip) != money - 200 or not window.card_text(0).contains("Buying Copper wire"):
		return "buying took %d and shows '%s'" % [money - mine.call(scrip), window.card_text(0)]
	# No tooltip for what the real pointer happens to be over in the picture.
	world.tooltip.modulate.a = 0.0
	for i in 3:
		await get_tree().process_frame
	if DisplayServer.get_name() != "headless":
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("user://exchange_smoke.png")
	world.tooltip.modulate.a = 1.0
	_press(world, window.collect_button(0).get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if not await until.call(func() -> bool: return mine.call(wire) == carried + 2 and window.offer(0).is_empty()):
		return "the wire was not collected: %s" % [window.offers]
	_key(world, KEY_ESCAPE)
	if not await until.call(func() -> bool: return not window.visible):
		return "Esc did not shut the Exchange"

	wrong = await arrive.call()
	if not wrong.is_empty():
		return wrong
	var waiting: Array = theirs.exchange_opened.offers
	# Two in the hundred are gone as tax.
	if waiting.size() != 1 or waiting[0].scrip != 198:
		return "the seller finds %s" % [waiting]
	seller[0].exchange_collect(0)
	if not await until.call(func() -> bool: return packed.call(scrip) == purse + 198):
		return "the seller was not paid: %s" % [theirs.get("inventory")]
	if not await leave.call():
		return "the seller did not leave again"
	return ""

## Log out from the Esc screen, then back in: the character is where it was left.
func _logging_out() -> Variant:
	var path := OS.get_temp_dir().path_join("logout_smoke_%d.db" % OS.get_process_id())
	DirAccess.remove_absolute(path)
	var left_at := Vector2i.ZERO
	for visit in 2:
		var world: Node3D = load("res://scripts/world_view.gd").new()
		world.db_path = path
		world.player_name = "Leaver"
		var gone: Array[bool] = [false]
		world.logged_out.connect(func() -> void: gone[0] = true)
		add_child(world)
		var conn: Node = world.conn
		if not await _until(func() -> bool: return conn.own_id() >= 0 and world.views.has(conn.own_id())):
			return "could not log in on visit %d: %s" % [visit, conn.last_error()]
		if visit == 1:
			if _tile(conn.entity_position(conn.own_id())) != left_at:
				return "came back at %s, left at %s" % [_tile(conn.entity_position(conn.own_id())), left_at]
			conn.shutdown()
		else:
			left_at = _tile(conn.entity_position(conn.own_id())) + Vector2i(2, 0)
			await _stand_at(world, conn, left_at)
			_key(world, KEY_ESCAPE)
			await get_tree().process_frame
			_press(world, world.settings.button_rect("Log out").get_center(), MOUSE_BUTTON_LEFT)
			if not gone[0] or conn.is_connected_to_server():
				return "Log out did not log out"
		await _put_away(world)
	DirAccess.remove_absolute(path)
	return ""

## Mara's menu, examine, hover, talking, salvaging and running. Returns what went wrong, or an empty string.
func _interaction(world: Node3D, conn: Node) -> Variant:
	var own: int = conn.own_id()
	await _stand_at(world, conn, Vector2i(26, 18))  # on the square, in sight of Mara at the scales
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

	# The street lamp and the scales behind Mara may add their own lines to the menu, but never take the click.
	var shown_text := [""]
	if not await _until(func() -> bool:
		world.hover_at(on_mara)
		shown_text[0] = "%s %s" % [world.hover_text(), world.tooltip.more_text()]
		return shown_text[0].begins_with("Talk to Mara + ") and shown_text[0].ends_with(" more options")):
		return "hovering Mara says '%s'" % shown_text[0]
	if not world.hover_frame.box().has_point(on_mara):
		return "no brackets round Mara: %s" % [world.hover_frame.box()]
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
	await get_tree().create_timer(0.3).timeout
	if absf(world.target_marker.spread() - Vector2(0.45, 0.45).length()) > 0.01:
		return "Mara's mark is not the square: corners at %s" % world.target_marker.spread()
	# Mara has a script: the dialogue window opens, and the line is in the message box with their name.
	var line := "Forty-one. It was forty-one yesterday."
	if not await _until(func() -> bool: return world.dialogue.visible and world.dialogue.line() == line):
		return "Mara never answered: %s" % [world.messages.lines()]
	if world.dialogue.speaker() != "Mara" or not world.messages.lines().has("Mara: " + line):
		return "the dialogue is %s's, and the messages are %s" % [world.dialogue.speaker(), world.messages.lines()]
	_key(world, KEY_SPACE)
	if not await _until(func() -> bool: return world.dialogue.choices().size() == 3):
		return "Space brought %s" % [world.dialogue.choices()]
	_key(world, KEY_1)
	if not await _until(func() -> bool: return world.dialogue.line() == "Crates. Paid for. Not collected."):
		return "the first choice brought '%s'" % world.dialogue.line()
	if world.pointer_in_world(world.dialogue.get_global_rect().get_center()):
		return "the world is still under the pointer over the dialogue"
	_key(world, KEY_ESCAPE)
	if world.dialogue.visible or world.settings.visible:
		return "Esc should close the dialogue and nothing else"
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
	if not await _until(func() -> bool: return world.messages.lines().has("You need a pry bar.")):
		return "salvaging got %s" % [world.messages.lines()]
	# Picked clean it is drawn as what is left of it, and full again as itself.
	var thing := Vector4i(heaps[0].id, heaps[0].x, heaps[0].y, heaps[0].plane)
	for empty: bool in [true, false]:
		world.map.set_exhausted(thing, empty)
		var left: Node3D = (heaps[0].node as Node3D).get_node_or_null("Spent")
		var whole := heaps[0].node.get_child(0) as Node3D
		if left == null or left.visible != empty or whole.visible == empty:
			return "a heap that is empty (%s) shows %s and %s" % [empty, whole, left]
	var weather: GDScript = load("res://scripts/town_weather.gd")
	if weather.reach(Vector2(150, 25)) != 1.0 or weather.reach(Vector2(-60, 30)) != 0.0:
		return "the town's rain reaches %s in the square and %s far out" % [weather.reach(Vector2(150, 25)), weather.reach(Vector2(-60, 30))]
	if weather.spell(100.0) != 1.0 or weather.spell(400.0) != 0.0:
		return "the spell of rain is %s at 100 s and %s at 400 s" % [weather.spell(100.0), weather.spell(400.0)]
	var air: GDScript = load("res://scripts/region_air.gd")
	var wheat: Dictionary = air.at(Vector2(-414, 20))
	var plaza: Dictionary = air.at(Vector2(37, 30))
	if wheat.rain != 0.0 or plaza.rain != 1.0 or wheat.fog == plaza.fog:
		return "the Grainlands' air (rain %s, haze %s) is not their own beside the Cross's (%s, %s)" % [wheat.rain, wheat.fog, plaza.rain, plaza.fog]
	for place: Dictionary in air.PLACES:
		for key: String in place.look:
			if not plaza.has(key):
				return "a place's air says %s, which nothing reads" % key
	var hear: GDScript = load("res://scripts/air_sound.gd")
	if hear.wanted(wheat, 0.0, 0.0, false).field != 1.0 or hear.wanted(plaza, 1.0, 1.0, false).rain != 1.0 or hear.wanted({}, 0.0, 0.0, true) != {"below": 1.0}:
		return "the beds of sound are %s in the wheat" % [hear.wanted(wheat, 0.0, 0.0, false)]
	for bed: String in hear.BEDS:
		if not ResourceLoader.exists("res://sounds/air/%s.wav" % bed):
			return "there is no sound for %s" % bed
	var jolt: RefCounted = load("res://scripts/work_jolt.gd").new()
	var heap: Node3D = heaps[0].node
	var rest := heap.scale
	jolt.set_working(999, Vector2(heaps[0].x, heaps[0].y), world.map.targets())
	jolt.update(0.125)
	if jolt.count() != 1 or heap.scale.y >= rest.y:
		return "a worked heap did not give: %s at rest %s" % [heap.scale, rest]
	jolt.set_working(999, null, [])
	if jolt.count() != 0 or heap.scale != rest:
		return "a heap left alone stayed squashed: %s, at rest %s" % [heap.scale, rest]
	world.run_enabled = false

	# The page keys tilt the camera.
	world.rig.set_angles(0.0, deg_to_rad(52.0))
	for press: Array in [[KEY_PAGEUP, Vector2(0, 1)], [KEY_PAGEDOWN, Vector2(0, -1)]]:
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
	var key := InputEventKey.new()
	key.keycode = KEY_R
	key.pressed = true
	world.get_viewport().push_input(key, true)
	if not await _until(func() -> bool: return conn.entity_motion(own) == 2):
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

## The click controls: a click on the ground walks, held it goes on after the pointer, and the keys turn the camera.
func _clicking(world: Node3D, conn: Node) -> Variant:
	var own: int = conn.own_id()
	var rig: Node3D = world.rig
	world.menu.close()
	world.dialogue.dismiss()
	world.chat.submit_text("::tele 32 23")
	if not await _until(func() -> bool: return _tile(conn.entity_position(own)) == Vector2i(32, 23)):
		return "could not get to the square"
	rig.set_angles(0.0, deg_to_rad(42.0))
	await _pause()
	var stood: Vector2 = conn.entity_position(own)
	for part: Array in [[KEY_D, "yaw", 1.0], [KEY_A, "yaw", -1.0], [KEY_W, "pitch", 1.0], [KEY_S, "pitch", -1.0]]:
		var was: float = rig.get(part[1])
		_hold(part[0], true)
		for i in 6:
			await get_tree().process_frame
		_hold(part[0], false)
		if (rig.get(part[1]) - was) * part[2] <= 0.0:
			return "%s took the camera's %s from %s to %s" % [OS.get_keycode_string(part[0]), part[1], was, rig.get(part[1])]
	await _pause()
	if conn.entity_position(own) != stood:
		return "the camera's keys walked us to %s" % conn.entity_position(own)
	rig.set_angles(0.0, deg_to_rad(42.0))
	await _pause()
	# Bare ground beside us, as the click would find it.
	var bare := func(from: Vector3) -> Variant:
		for off: Vector3 in [Vector3(3, 0, 0), Vector3(-3, 0, 0), Vector3(0, 0, 3), Vector3(0, 0, -3), Vector3(3, 0, 3), Vector3(-3, 0, 3)]:
			var at: Vector2 = rig.camera.unproject_position(from + off)
			var tile: Variant = world.tile_at_screen(at)
			if world.pointer_in_world(at) and world._entries_at(at)[0].kind == "walk" and tile != null \
					and world._library.can_walk(TileSpaceOf.to_tile(from), tile, 0):
				return at
		return null
	var spot: Variant = bare.call(world.views[own].position)
	if spot == null:
		return "no bare ground to click"
	var wanted: Vector2i = world.tile_at_screen(spot)
	_press(world, spot, MOUSE_BUTTON_LEFT)
	if not await _until(func() -> bool: return _tile(conn.entity_position(own)) == wanted):
		return "a click on %s left us at %s" % [wanted, conn.entity_position(own)]
	if world.mouse_look.leading():
		return "a click let go is still held"
	await _pause()
	# Held: the pointer moves on and we go after it, with no other click.
	spot = bare.call(world.views[own].position)
	if spot == null:
		return "no bare ground to hold on"
	var press := InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_LEFT
	press.pressed = true
	press.position = spot
	press.global_position = spot
	world.pointer_put = spot
	world.get_viewport().push_input(press, true)
	await get_tree().create_timer(0.5).timeout
	if not world.mouse_look.leading():
		return "holding the button does not lead us"
	world.pointer_put = rig.camera.unproject_position(TileSpaceOf.to_world(Vector2(32, 23)))
	var led := await _until(func() -> bool: return world.destination == world.tile_at_screen(world.pointer()))
	press = press.duplicate()
	press.pressed = false
	world.get_viewport().push_input(press, true)
	if not led:
		return "we were not led after the pointer: going to %s" % world.destination
	if world.mouse_look.leading():
		return "letting go did not end the hold"
	var last: Vector2i = world.destination
	world.pointer_put = spot
	await get_tree().create_timer(0.5).timeout
	if world.destination != last:
		return "after letting go we were sent on to %s" % world.destination
	# Space throws us towards the pointer, and a click walks on from there.
	if not await _until(func() -> bool: return conn.entity_motion(own) == 0 and world.steering.dodges > 0):
		return "never came to rest"
	world.pointer_put = rig.camera.unproject_position(world.views[own].position + Vector3(-3.0, 0.0, 0.0))
	var before: Vector2 = conn.entity_position(own)
	_key(world, KEY_SPACE)
	await get_tree().process_frame
	await get_tree().process_frame
	await _until(func() -> bool: return not world.steering.moving())
	if conn.entity_position(own).x > before.x - 1.0:
		return "a dodge to the west went from %s to %s" % [before, conn.entity_position(own)]
	world.pointer_put = null
	await _pause()
	spot = bare.call(world.views[own].position)
	wanted = world.tile_at_screen(spot)
	_press(world, spot, MOUSE_BUTTON_LEFT)
	if not await _until(func() -> bool: return _tile(conn.entity_position(own)) == wanted):
		return "after a dodge, a click on %s left us at %s" % [wanted, conn.entity_position(own)]
	# A dodge out of a fight goes back in; a click away stays away until an ability is pressed.
	await _stand_at(world, conn, Vector2i(48, 50))
	var before_dog: Array = world.npcs.keys()
	conn.say("::god")
	conn.say("::spawn floor_sweeper")
	var foes := func() -> Array:
		return world.npcs.keys().filter(func(id: int) -> bool:
			return not id in before_dog and world.npcs[id].name == "Floor sweeper" and world.views.has(id))
	if not await _until(func() -> bool: return not foes.call().is_empty()):
		return "no sweeper was made"
	var foe: int = foes.call()[0]
	world.perform({"kind": "option", "target": world._npc_target(foe, world.views[foe].bounds()), "option": 0})
	await _pause()
	if not await _until(func() -> bool: return world.steering.dodges > 0):
		return "no dodge came back"
	world.pointer_put = rig.camera.unproject_position(world.views[own].position + Vector3(-3.0, 0.0, 0.0))
	_key(world, KEY_SPACE)
	if world._go_back_to != foe:
		return "a dodge out of a fight forgot whom it was with"
	if not await _until(func() -> bool: return not world.views.has(foe) or (world._go_back_to < 0 and world._attacking == foe)):
		return "after the dodge we did not go back in"
	world.pointer_put = null
	if world.views.has(foe):
		world.perform({"kind": "walk", "tile": Vector2i(46, 50)})
		if world._attacking >= 0:
			return "a click away did not let go"
		var heavy: Dictionary = world.abilities.list.filter(func(a: Dictionary) -> bool: return a.get("targeted", false))[0]
		world.combat_hud.choose(foe)
		world.fight_with(heavy.id)
		if world._attacking != foe:
			return "an ability after a click away did not go back in"
	await _pause()  # what is said too soon after the last is not heard
	conn.say("::spawn clear")
	await _pause()
	conn.say("::god")
	await _pause()
	if not await _until(func() -> bool: return world.steering.dodges == world.steering.most_dodges, 2 * TIMEOUT_MS):
		return "the dodges never came back"
	return ""

## We steer ourselves: keys and mouse on the real client against the real server.
func _steering(world: Node3D, conn: Node) -> Variant:
	world.options.graphics_changed.emit("controls", world.rig.BEHIND)
	var problem: Variant = await _steered(world, conn)
	world.options.graphics_changed.emit("controls", world.rig.CLICK)
	return problem

func _steered(world: Node3D, conn: Node) -> Variant:
	var own: int = conn.own_id()
	world.menu.close()
	world.dialogue.dismiss()
	world.chat.submit_text("::tele 32 23")
	if not await _until(func() -> bool: return _tile(conn.entity_position(own)) == Vector2i(32, 23)):
		return "could not get to the square"
	await _pause()
	var here := func() -> Vector2: return conn.entity_position(own)
	# Ahead, by the way we face, at once and at running speed; the server agrees where that is.
	world.views[own].face(world.views[own].position + Vector3(5.0, 0.0, 0.0))
	await _pause()
	var from: Vector2 = here.call()
	_hold(KEY_W, true)
	await get_tree().process_frame
	await get_tree().process_frame
	if here.call() == from:
		return "holding W moved nothing in two frames"
	var began := Time.get_ticks_msec()
	var since: Vector2 = here.call()
	while Time.get_ticks_msec() - began < 700:
		await get_tree().process_frame
	var went: Vector2 = here.call() - since
	var pace := went.length() / ((Time.get_ticks_msec() - began) / 1000.0)
	_hold(KEY_W, false)
	if went.x <= 0.0 or absf(went.y) > absf(went.x) * 0.2 or pace < 3.2 or pace > 5.6:
		return "W facing east went %s at %.1f tiles a second" % [went, pace]
	if world.views[own].clip() != "Run":
		return "steering plays %s" % world.views[own].clip()
	if not await _until(func() -> bool: return not world.steering.moving()):
		return "letting go did not stop us: %s" % world.steering.velocity
	var stopped: Vector2 = here.call()
	await _pause()
	if here.call() != stopped:
		return "the server moved us from %s to %s after we stopped" % [stopped, here.call()]
	var peer: Node = ClassDB.instantiate("GameConnection")
	add_child(peer)
	if not peer.connect_to("127.0.0.1", conn.server_port(), "Onlooker"):
		return "nobody could watch: %s" % peer.last_error()
	var seen := func() -> bool:
		for event: Dictionary in peer.poll_events():
			if event.type == "welcomed":
				peer.say("::tele 33 23")  # a new character rides in from the tunnel, far outside our view
		return peer.has_entity(own) and peer.entity_position(own).distance_to(here.call()) < 0.02
	if not await _until(seen):
		return "an onlooker sees us at %s, we are at %s" % [peer.entity_position(own), here.call()]
	peer.shutdown()
	peer.queue_free()
	# Turning by key takes the camera along; Q steps aside.
	var yaw: float = world.rig.yaw
	_hold(KEY_A, true)
	for i in 6:
		await get_tree().process_frame
	_hold(KEY_A, false)
	if world.steering.heading >= PI / 2.0 or world.rig.yaw <= yaw:
		return "A turned us to %s and the camera from %s to %s" % [world.steering.heading, yaw, world.rig.yaw]
	# Steering with the right button faces the camera's way; a drag is no click.
	var middle := Vector2(900, 400)
	for part: Array in [[MOUSE_BUTTON_RIGHT, true], [0, true], [MOUSE_BUTTON_RIGHT, false]]:
		if part[0] == 0:
			var move := InputEventMouseMotion.new()
			move.position = middle + Vector2(60, 0)
			move.global_position = move.position
			move.relative = Vector2(60, 0)
			world.get_viewport().push_input(move, true)
			await get_tree().process_frame
			if absf(wrapf(world.steering.heading + world.rig.yaw, -PI, PI)) > 0.001:
				return "steering by mouse faces %s under a camera at %s" % [world.steering.heading, world.rig.yaw]
			continue
		var button := InputEventMouseButton.new()
		button.button_index = part[0]
		button.pressed = part[1]
		button.position = middle
		button.global_position = middle
		world.get_viewport().push_input(button, true)
	if world.menu.visible or world.mouse_look.holding():
		return "a drag with the right button opened the menu or was not let go"
	# Up and down again, and a dodge that spends one and is believed.
	_key(world, KEY_SPACE)
	if not await _until(func() -> bool: return world.steering.height > 0.3):
		return "Space did not jump"
	var stepped: int = world.step_sound.steps
	if not await _until(func() -> bool: return world.steering.height == 0.0):
		return "never landed"
	await get_tree().process_frame
	await get_tree().process_frame
	if world.step_sound.steps <= stepped:
		return "landing made no sound"
	var before: Vector2 = here.call()
	_key(world, KEY_V)
	if world.steering.dodges != world.steering.most_dodges - 1:
		return "V spent no dodge"
	if not await _until(func() -> bool: return not world.steering.moving()):
		return "the dodge never ended"
	await _pause()
	if here.call().distance_to(before) < 1.0:
		return "a dodge went from %s to %s" % [before, here.call()]
	# F speaks to who is before us; Tab finds nobody to fight in the square.
	var folk: Array = world.npcs.keys().filter(func(id: int) -> bool:
		return world.npcs[id].options.size() > 0 and world.npcs[id].options[0] == "Talk to" and world.views.has(id))
	folk.sort_custom(func(a: int, b: int) -> bool:
		return world.views[a].position.distance_to(world.views[own].position) < world.views[b].position.distance_to(world.views[own].position))
	if folk.is_empty():
		return "there is nobody to speak to"
	var beside := _tile(conn.entity_position(folk[0]))
	for off: Vector2i in [Vector2i(0, -1), Vector2i(1, 0), Vector2i(-1, 0), Vector2i(0, 1)]:
		if world._library.can_walk(beside, beside + off, 0):
			world.chat.submit_text("::tele %d %d" % [beside.x + off.x, beside.y + off.y])
			break
	if not await _until(func() -> bool: return not world.near_action.best.is_empty() and world.near_action.shown().size() > 1):
		return "nothing is offered beside %s" % world.npcs[folk[0]].name
	var lines: PackedStringArray = world.messages.lines()
	_key(world, KEY_F)
	if not await _until(func() -> bool: return world.dialogue.visible or world._panel() != null or world.messages.lines() != lines):
		return "F on %s did nothing: marked '%s', allowed %s, log %s" % [world.near_action.best.get("name", ""), world.selected_name(), world.steering.allowed(), lines.slice(-3)]
	world.dialogue.dismiss()
	return ""

## Seen from overhead: the camera stays put as we run, comes lower as it comes nearer, and the keys go by the screen.
func _overhead(world: Node3D, conn: Node) -> Variant:
	world.menu.close()
	world.dialogue.dismiss()
	world.options.graphics_changed.emit("controls", world.rig.OVERHEAD)
	var wrong: String = await _from_above(world, conn)
	world.pointer_put = null
	world.options.graphics_changed.emit("controls", world.rig.CLICK)
	if wrong.is_empty() and (world.rig.overhead or world.rig.distance != 14.0):
		return "the camera did not come back down"
	return wrong

func _from_above(world: Node3D, conn: Node) -> String:
	var own: int = conn.own_id()
	var rig: Node3D = world.rig
	world.chat.submit_text("::tele 32 23")
	if not await _until(func() -> bool: return _tile(conn.entity_position(own)) == Vector2i(32, 23)):
		return "could not get to the square"
	await _pause()
	rig.set_angles(0.0, rig.pitch)
	if rig.distance != rig.HIGH_FAR or rig.pitch < deg_to_rad(45.0):
		return "the overhead camera hangs at %s, tilted %s" % [rig.distance, rad_to_deg(rig.pitch)]
	rig.distance = rig.HIGH_NEAR
	if not await _until(func() -> bool: return rig.pitch < deg_to_rad(26.0)):
		return "zooming in did not lower the camera: %s" % rad_to_deg(rig.pitch)
	rig.distance = rig.HIGH_FAR
	# Each of eight ways by the screen, under two camera angles, at full speed and never put back.
	for yaw: float in [0.0, 1.0]:
		rig.set_angles(yaw, rig.pitch)
		for way: Array in [[[KEY_W], 0.0], [[KEY_W, KEY_D], 0.25], [[KEY_D], 0.5], [[KEY_S, KEY_D], 0.75], [[KEY_S], 1.0],
				[[KEY_S, KEY_A], -0.75], [[KEY_A], -0.5], [[KEY_W, KEY_A], -0.25]]:
			world.chat.submit_text("::tele 32 23")
			if not await _until(func() -> bool: return _tile(conn.entity_position(own)) == Vector2i(32, 23) and not world.steering.moving()):
				return "could not get back to the square"
			await _pause()
			for key: Key in way[0]:
				_hold(key, true)
			await get_tree().create_timer(0.15).timeout
			var from: Vector2 = conn.entity_position(own)
			var began := Time.get_ticks_msec()
			await get_tree().create_timer(0.25).timeout
			var went: Vector2 = conn.entity_position(own) - from
			var pace := went.length() / ((Time.get_ticks_msec() - began) / 1000.0)
			var heading: float = world.steering.heading
			for key: Key in way[0]:
				_hold(key, false)
			var wanted: float = way[1] * PI - yaw
			if absf(wrapf(atan2(went.x, went.y) - wanted, -PI, PI)) > 0.1 or pace < 3.2 or pace > 5.6:
				return "%s with the camera at %s went %s at %.1f tiles a second" % [way[0], yaw, went, pace]
			if absf(wrapf(heading - wanted, -PI, PI)) > 0.2:
				return "%s with the camera at %s faces %s, not %s" % [way[0], yaw, heading, wanted]
			if rig.yaw != yaw:
				return "running turned the overhead camera to %s" % rig.yaw
			await _until(func() -> bool: return not world.steering.moving())
			var stopped: Vector2 = conn.entity_position(own)
			await _pause()
			if conn.entity_position(own) != stopped:
				return "the server put us back from %s to %s" % [stopped, conn.entity_position(own)]
	# Space dodges towards the cursor when nothing is held, and nothing jumps.
	world.chat.submit_text("::tele 32 23")
	await _pause()
	rig.set_angles(0.0, rig.pitch)
	await _pause()
	world.pointer_put = rig.camera.unproject_position(world.views[own].position + Vector3(3.0, 0.0, 0.0))
	var stood: Vector2 = conn.entity_position(own)
	var left: int = world.steering.dodges
	_key(world, KEY_SPACE)
	if world.steering.dodges != left - 1 or world.steering.height > 0.0:
		return "Space from overhead left %d dodges of %d, %s up" % [world.steering.dodges, left, world.steering.height]
	await get_tree().process_frame
	await get_tree().process_frame
	if not await _until(func() -> bool: return not world.steering.moving()):
		return "the dodge never ended"
	var thrown: Vector2 = conn.entity_position(own) - stood
	if thrown.x < 1.0 or absf(thrown.y) > 0.4:
		return "a dodge towards a cursor to the east went %s" % thrown
	return await _by_cursor(world, conn)

## Overhead, of two dogs the one by the pointer is marked and set upon, by a click beside it and by an ability; what is
## right under the pointer comes first; and the right button opens the menu at once.
func _by_cursor(world: Node3D, conn: Node) -> String:
	await _stand_at(world, conn, Vector2i(48, 50))
	var before: Array = world.npcs.keys()
	conn.say("::god")
	conn.say("::spawn feral_dog 2")
	var dogs := func() -> Array:
		return world.npcs.keys().filter(func(id: int) -> bool:
			return not id in before and world.npcs[id].name == "Feral dog" and world.views.has(id))
	if not await _until(func() -> bool: return dogs.call().size() >= 2):
		return "two dogs were not made: %s" % [world.messages.lines().slice(-2)]
	await _pause()
	var size: Vector2 = world.get_viewport().get_visible_rect().size
	for go in 2:
		var pack: Array = dogs.call()
		if pack.size() < 2:
			return "a dog went before the check was done"
		var dog: int = pack[go]
		var on: Vector2 = world.rig.camera.unproject_position(world.views[dog].bounds().get_center())
		world.pointer_put = on
		if world.near_action.foe_by(on) != dog:
			return "the pointer on one dog means %s" % world.near_action.foe_by(on)
		if world.near_action.foe_by(on + Vector2(0.0, size.y * 0.5)) >= 0:
			return "a pointer half a screen away means a dog"
		if go == 0:
			world.click_world(on)
		else:
			var hits: Array = world.abilities.list.filter(func(a: Dictionary) -> bool: return a.get("targeted", false))
			world.fight_with(hits[0].id)
		if world._attacking != dog:
			return "%s by the pointer set upon %s, not %s" % ["a click" if go == 0 else "an ability", world._attacking, dog]
	# Beside a dog and on nothing: the click is meant for it. On something to use: it is not.
	var near: int = dogs.call()[0]
	var middle: Vector2 = world.rig.camera.unproject_position(world.views[near].bounds().get_center())
	var bare: Variant = null
	for step in 24:
		var at: Vector2 = middle + Vector2.from_angle(step * TAU / 24.0) * size.y * 0.06
		if world._entries_at(at)[0].kind != "option" and world.near_action.foe_by(at) >= 0:
			bare = at
			break
	if bare == null or world._pointed(bare)[0].get("target", {}).get("name", "") != "Feral dog":
		return "a click just beside a dog (%s) is not meant for it" % [bare]
	_press(world, bare, MOUSE_BUTTON_RIGHT)
	if not world.menu.visible:
		return "the right button did not open the menu"
	world.menu.close()
	conn.say("::spawn clear")
	await _stand_at(world, conn, Vector2i(22, 12))
	conn.say("::spawn feral_dog")
	if not await _until(func() -> bool: return world.near_action.foe_by(size / 2.0) >= 0 or not dogs.call().is_empty()):
		return "no dog was made by the heap"
	await _pause()
	var heaps: Array = world.map.targets().filter(func(t: Dictionary) -> bool: return t.name == "Slag heap")
	heaps.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		var me: Vector3 = world.views[conn.own_id()].position
		return a.bounds.get_center().distance_to(me) < b.bounds.get_center().distance_to(me))
	var heap: Vector2 = world.rig.camera.unproject_position(heaps[0].bounds.get_center())
	var share: float = world.near_action.pointed
	world.near_action.pointed = 2.0  # every enemy in sight counts as beside the pointer
	var meant: bool = world.near_action.foe_by(heap) >= 0
	var first: Dictionary = world._pointed(heap)[0]
	world.near_action.pointed = share
	if not meant or first.get("target", {}).get("name", "") != "Slag heap":
		return "with a dog about (%s), a click on a slag heap is for %s" % [meant, first.get("target", {}).get("name", first.kind)]
	conn.say("::spawn clear")
	conn.say("::god")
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
	var data: Dictionary = library.square(Vector2i(0, 0), 0)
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
	for window: Vector2i in [Vector2i(1920, 1080)]:
		get_tree().root.size = window
		await get_tree().process_frame
		screen = world.get_viewport().get_visible_rect()
		var rect := map.get_global_rect()
		if not screen.encloses(rect) or screen.end.x - rect.end.x > 24.0 or rect.position.y > 24.0:
			return "at %s the minimap is at %s" % [window, rect]

	# With the camera turned, a click 3 tiles along the screen's "up" walks 3 tiles that way (west).
	var own: int = conn.own_id()
	var before := _tile(conn.entity_position(own))
	await _stand_at(world, conn, Vector2i(37, 34))  # open ground, wherever the checks before left them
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
	await _stand_at(world, conn, before)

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
	if not world.windows.covers(up) or world.windows.covers(screen.get_center()):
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
	if compass.size != Vector2(36.0, 36.0) or orb.size != Vector2(36.0, 36.0):
		return "compass %s and orb %s are not 36 px" % [compass.size, orb.size]
	if not _in_top_corners(map):
		return "compass %s and orb %s are not in the corners of %s" % [compass, orb, area]
	return ""

func _in_top_corners(map: Control) -> bool:
	var area: Rect2 = map.map_rect()
	var compass: Rect2 = map.compass_rect()
	var orb: Rect2 = map.orb_rect()
	return area.encloses(compass) and area.encloses(orb) \
		and compass.position.distance_to(area.position) < 6.0 \
		and Vector2(orb.end.x, orb.position.y).distance_to(Vector2(area.end.x, area.position.y)) < 6.0

## The interface windows in the game, the Esc screen and editing. Returns what went wrong, or an empty string.
func _windows(world: Node3D, conn: Node) -> Variant:
	var windows: Control = world.windows
	var screen: Rect2 = world.get_viewport().get_visible_rect()
	windows.reset()
	await get_tree().process_frame
	for id: String in ["minimap", "messages", "inventory"]:
		if not windows.is_shown(id) or not screen.encloses(windows.window_rect(id)):
			return "%s is at %s" % [id, windows.window_rect(id)]
	if windows.window_rect("skills") != windows.window_rect("inventory") or windows.is_shown("skills"):
		return "skills does not share the inventory's place"
	if windows.covers(screen.get_center()):
		return "a window covers the middle of the screen"
	if get_window().min_size != Vector2i(1024, 640):
		return "the game window can shrink to %s" % [get_window().min_size]

	var settings_panel: Control = world.settings.find_children("*", "PanelContainer", true, false)[0]
	for panel: Control in [world.menu, settings_panel, world._banner]:
		if not panel.get_theme_stylebox("panel") is StyleBoxTexture:
			return "%s does not use the interface theme" % [panel.get_path()]

	# Over a window nothing in the world is hovered, clicked, right clicked or zoomed.
	var box: Vector2 = windows.window_rect("messages").get_center()
	if world.pointer_in_world(box) or not world.pointer_in_world(screen.get_center()):
		return "hover does not know about the windows"
	var distance: float = world.rig.distance
	_press(world, box, MOUSE_BUTTON_RIGHT)
	_press(world, box, MOUSE_BUTTON_LEFT)
	_press(world, box, MOUSE_BUTTON_WHEEL_UP)
	if world.menu.visible or world.has_destination or world.rig.distance != distance:
		return "a click on the messages reached the world"

	# Messages scroll and keep the last 50.
	for i in 60:
		world.messages.add_line("Line %d" % i)
	for i in 3:
		await get_tree().process_frame
	var kept: PackedStringArray = world.messages.lines()
	if kept.size() != 50 or kept[49] != "Line 59":
		return "%d messages kept, last '%s'" % [kept.size(), kept[-1]]
	var bar: VScrollBar = world.messages.get_v_scroll_bar()
	if bar.max_value <= bar.page or bar.value < bar.max_value - bar.page - 1.0:
		return "the newest message is out of sight (%s of %s)" % [bar.value, bar.max_value]

	var line: RichTextLabel = world.messages.find_children("*", "RichTextLabel", true, false)[0]
	var inset: float = line.get_global_rect().position.x - windows.window_rect("messages").position.x
	if inset < 14.0:
		return "message text starts %s px from the window's edge" % inset

	# A tab brings its window forward, and what changes is sent.
	world.last_layout_sent = ""
	_press(world, windows.tab_rect("skills").get_center(), MOUSE_BUTTON_LEFT)
	if not windows.is_shown("skills") or world.last_layout_sent != windows.serialize():
		return "the skills tab: shown %s, sent '%s'" % [windows.is_shown("skills"), world.last_layout_sent]

	# A layout from the server is applied.
	var saved: Dictionary = JSON.parse_string(windows.serialize())
	for frame: Dictionary in saved.frames:
		if frame.tabs.has("messages"):
			frame.w = 300.0
	world.last_layout_sent = ""
	world.news.handle({"type": "layout", "text": JSON.stringify(saved)})
	if windows.window_rect("messages").size.x != 300.0 or not world.last_layout_sent.is_empty():
		return "a layout from the server was not applied quietly"
	windows.reset()

	# Esc: the screen opens, and while it is open the world is out of reach.
	var settings: Control = world.settings
	_key(world, KEY_ESCAPE)
	if not settings.visible:
		return "Esc did not open the screen"
	var at: Vector2 = screen.get_center() + Vector2(-250.0, 0.0)
	_press(world, at, MOUSE_BUTTON_LEFT)
	_press(world, at, MOUSE_BUTTON_RIGHT)
	_press(world, at, MOUSE_BUTTON_WHEEL_UP)
	if world.menu.visible or world.has_destination or world.rig.distance != distance or world.pointer_in_world(at):
		return "the world was reachable behind the screen"
	var running: bool = world.run_enabled
	_key(world, KEY_R)
	var yaw: float = world.rig.yaw
	_hold(KEY_A, true)
	for i in 5:
		await get_tree().process_frame
	_hold(KEY_A, false)
	if world.run_enabled != running or world.rig.yaw != yaw:
		return "keys moved the camera or toggled run behind the screen"
	_key(world, KEY_ESCAPE)
	if settings.visible:
		return "Esc did not close the screen"

	# Edit interface from the screen; Esc or Done ends it.
	for ending: String in ["esc", "done"]:
		_key(world, KEY_ESCAPE)
		await get_tree().process_frame
		_press(world, settings.button_rect("Edit interface").get_center(), MOUSE_BUTTON_LEFT)
		if settings.visible or not windows.editing():
			return "Edit interface did not start editing"
		await get_tree().process_frame
		if not windows.covers(windows.done_rect().get_center()):
			return "there is no Done button"
		if ending == "esc":
			_key(world, KEY_ESCAPE)
		else:
			_press(world, windows.done_rect().get_center(), MOUSE_BUTTON_LEFT)
		if windows.editing() or settings.visible or world.has_destination:
			return "%s did not just end editing" % ending
	if windows.done_rect().has_area():
		return "the edit bar stayed"
	_key(world, KEY_ESCAPE)
	await get_tree().process_frame
	_press(world, settings.button_rect("Resume").get_center(), MOUSE_BUTTON_LEFT)
	if settings.visible:
		return "Resume did not close the screen"
	# A context menu closes at anything else, and what was done still happens.
	var middle: Vector2 = screen.get_center()
	world.open_menu(middle)
	_key(world, KEY_ESCAPE)
	if world.menu.visible or not settings.visible:
		return "Esc with a menu open: menu %s, screen %s" % [world.menu.visible, settings.visible]
	_key(world, KEY_ESCAPE)
	world.open_menu(middle)
	running = world.run_enabled
	_key(world, KEY_R)
	if world.menu.visible or world.run_enabled == running:
		return "R with a menu open should close it and toggle run"
	_key(world, KEY_R)
	for button: MouseButton in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_MIDDLE]:
		world.open_menu(middle)
		_press(world, middle + Vector2(0.0, -60.0), button)
		if world.menu.visible:
			return "mouse button %d left the menu open" % button
	world.open_menu(middle)
	_press(world, middle + Vector2(0.0, -60.0), MOUSE_BUTTON_LEFT)
	if world.menu.visible or world.has_destination:
		return "a click beside the menu should only close it"
	world.open_menu(windows.window_rect("messages").position + Vector2(60.0, -4.0))
	_press(world, windows.window_rect("messages").get_center(), MOUSE_BUTTON_LEFT)
	if world.menu.visible:
		return "a click on a window left the menu open"
	# Keys with no job, and losing focus (a screenshot tool takes it), leave the menu be; a key the game uses closes it.
	world.open_menu(middle)
	for code in [KEY_CTRL, KEY_SHIFT, KEY_ALT, KEY_META, KEY_PRINT, KEY_CAPSLOCK, KEY_F12, KEY_X]:
		var idle := InputEventKey.new()
		idle.keycode = code
		idle.pressed = true
		world.menu._input(idle)
	world.menu.notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
	if not world.menu.visible:
		return "a key with no job, or losing focus, closed the menu"
	var camera_key := InputEventKey.new()
	camera_key.keycode = KEY_W
	camera_key.pressed = true
	world.menu._input(camera_key)
	if world.menu.visible:
		return "a camera key left the menu open"

	# A minimap of another shape still keeps its buttons in the corners and walks to the clicked tile.
	var wide: Dictionary = JSON.parse_string(windows.serialize())
	for frame: Dictionary in wide.frames:
		if frame.tabs == ["minimap"]:
			frame.w = 300
			frame.h = 240
	windows.apply(JSON.stringify(wide))
	await get_tree().process_frame
	var map: Control = world.minimap
	if windows.window_rect("minimap").size != Vector2(300, 240) or not _in_top_corners(map):
		return "resized minimap: %s, map %s" % [windows.window_rect("minimap"), map.map_rect()]
	var own: int = conn.own_id()
	await _stand_at(world, conn, Vector2i(37, 34))  # open ground to the west
	var from := _tile(conn.entity_position(own))
	world.rig.set_angles(0.0, deg_to_rad(52.0))
	await get_tree().process_frame
	_press(world, map.map_rect().get_center() + Vector2(-3.0 * map.pixels_per_tile(), 0.0), MOUSE_BUTTON_LEFT)
	if not world.has_destination or world.destination != from + Vector2i(-3, 0):
		return "the resized map set %s from %s" % [world.destination, from]
	if not await _until(func() -> bool: return not world.has_destination):
		return "never arrived from the resized map"
	windows.reset()
	return ""

## Typing, sending, and who gets the keyboard. Returns what went wrong, or an empty string.
func _chat(world: Node3D, conn: Node) -> Variant:
	var windows: Control = world.windows
	var settings: Control = world.settings
	var chat: Control = world.chat
	var input: LineEdit = chat.input
	var own: int = conn.own_id()
	var screen: Rect2 = world.get_viewport().get_visible_rect()
	var me := "World Smoke: "
	windows.reset()
	await get_tree().process_frame
	if chat.active() or input.placeholder_text != "Press Enter to chat…":
		return "chat starts as active %s, '%s'" % [chat.active(), input.placeholder_text]

	var tall: float = input.size.y
	if absf(chat.send_button.size.y - tall) > 0.5:
		return "Send is %s tall, the box %s" % [chat.send_button.size.y, tall]

	# Enter activates; while typing the camera and run keys are only letters.
	_key(world, KEY_ENTER)
	if not chat.active():
		return "Enter did not activate chat"
	if input.placeholder_text != "":
		return "the prompt shows while typing: '%s'" % input.placeholder_text
	await get_tree().process_frame
	var yaw: float = world.rig.yaw
	var running: bool = world.run_enabled
	_hold(KEY_A, true)
	for i in 5:
		await get_tree().process_frame
	_hold(KEY_A, false)
	_type(world, "wasd r")
	if world.rig.yaw != yaw or world.run_enabled != running or input.text != "wasd r":
		return "typing: yaw %s to %s, run %s, text '%s'" % [yaw, world.rig.yaw, world.run_enabled, input.text]

	# Sent: the box clears and lets go of the keys; the line comes back with our name and floats over our head.
	_key(world, KEY_ENTER)
	if input.text != "" or chat.active():
		return "after sending: '%s', active %s" % [input.text, chat.active()]
	if not await _until(func() -> bool: return world.messages.lines().has(me + "wasd r")):
		return "our line never came: %s" % [world.messages.lines()]
	if world.views[own].speech() != "wasd r":
		return "over our head: '%s'" % world.views[own].speech()
	var count: int = world.messages.lines().size()
	_key(world, KEY_ENTER)  # opens chat again (sending let go of it) ...
	if not chat.active():
		return "Enter after sending did not open chat"
	_key(world, KEY_ENTER)  # ... and Enter on an empty line leaves it
	await _pause()
	if world.messages.lines().size() != count or chat.active():
		return "an empty Enter: %d lines, active %s" % [world.messages.lines().size(), chat.active()]
	_key(world, KEY_ENTER)
	if not chat.active():
		return "Enter did not come back to chat"

	# Esc leaves, keeping what was typed; only then does it open the screen again.
	_type(world, "half")
	_key(world, KEY_ESCAPE)
	if input.placeholder_text != "Press Enter to chat…":
		return "the prompt did not come back: '%s'" % input.placeholder_text
	if chat.active() or settings.visible or input.text != "half":
		return "Esc in chat: active %s, screen %s, text '%s'" % [chat.active(), settings.visible, input.text]
	_key(world, KEY_ESCAPE)
	if not settings.visible:
		return "a second Esc did not open the screen"
	_key(world, KEY_ENTER)
	if chat.active():
		return "chat activated behind the screen"
	_key(world, KEY_ESCAPE)
	_key(world, KEY_KP_ENTER)
	if not chat.active() or input.text != "half":
		return "the keypad Enter: active %s, text '%s'" % [chat.active(), input.text]

	# Inside its window chat stays active; so do scrolling and turning the camera anywhere.
	var log_middle: Vector2 = world.messages.get_global_rect().get_center()
	var bar: VScrollBar = world.messages.get_v_scroll_bar()
	var scrolled: float = bar.value
	_press(world, log_middle, MOUSE_BUTTON_WHEEL_UP)
	_press(world, log_middle, MOUSE_BUTTON_LEFT)
	_press(world, bar.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	_press(world, screen.get_center(), MOUSE_BUTTON_WHEEL_UP)
	_press(world, screen.get_center(), MOUSE_BUTTON_MIDDLE)
	if not chat.active() or bar.value >= scrolled:
		return "reading back: chat %s, bar %s from %s" % [chat.active(), bar.value, scrolled]

	# A click anywhere else leaves chat, and still does what it does. Keys are the game's again.
	var from := _tile(conn.entity_position(own))
	world.rig.set_angles(0.0, deg_to_rad(52.0))
	world.rig.snap_to(world.views[own].position)
	await get_tree().process_frame
	var elsewhere := {
		"world": _bare_ground(world, own),
		"minimap": world.minimap.map_rect().get_center() + Vector2(10.0, 0.0),
		"tab": windows.tab_rect("inventory").get_center(),
	}
	for where: String in elsewhere:
		chat.activate()
		_press(world, elsewhere[where], MOUSE_BUTTON_LEFT)
		if chat.active():
			return "a click on the %s left chat active" % where
		if where == "world" and not world.has_destination:
			return "the click that left chat did not walk"
	chat.activate()
	_press(world, screen.get_center(), MOUSE_BUTTON_RIGHT)
	if chat.active() or not world.menu.visible:
		return "right click: chat %s, menu %s" % [chat.active(), world.menu.visible]
	running = world.run_enabled
	_key(world, KEY_R)
	if world.run_enabled == running or input.text != "half":
		return "after clicking away R gave run %s, text '%s'" % [world.run_enabled, input.text]
	_key(world, KEY_R)
	await _pause()
	world.perform({"kind": "walk", "tile": from})
	if not await _until(func() -> bool: return _tile(conn.entity_position(own)) == from and not world.has_destination):
		return "never came back after chatting"
	chat.activate()

	# Send does what Enter does and takes no focus either way.
	# (The pause also keeps the clicks above out of this tick: the server takes four requests a tick.)
	await _pause()
	_press(world, chat.send_button.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if input.text != "" or chat.active():
		return "Send: '%s', active %s" % [input.text, chat.active()]
	if not await _until(func() -> bool: return world.messages.lines().has(me + "half")):
		return "Send sent nothing"
	await _pause()
	_key(world, KEY_ENTER)  # sending let go of chat: open it again to type
	_type(world, "later")
	_key(world, KEY_ESCAPE)
	_press(world, chat.send_button.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if chat.active() or input.text != "":
		return "Send while inactive: active %s, '%s'" % [chat.active(), input.text]

	# Markup is only text.
	await _pause()
	_key(world, KEY_ENTER)
	input.text = "[color=red]x"
	_key(world, KEY_ENTER)
	if not await _until(func() -> bool: return world.messages.lines().has(me + "[color=red]x")):
		return "markup was read: %s" % [world.messages.lines()]

	# A long paste is one line, cut at the limit, in a box that stays one line tall.
	await _pause()
	_key(world, KEY_ENTER)  # chat let go after sending
	input.insert_text_at_caret("one\ntwo " + "scrap ".repeat(80))
	input.text_changed.emit(input.text)
	for i in 3:
		await get_tree().process_frame
	if input.text.contains("\n") or input.text.length() != 300:
		return "pasted %d characters, line breaks %s" % [input.text.length(), input.text.contains("\n")]
	if input.size.y != tall or input.get_scroll_offset() == 0.0:
		return "the box is %s tall (was %s), scrolled %s" % [input.size.y, tall, input.get_scroll_offset()]
	var long: String = input.text.strip_edges()
	_key(world, KEY_ENTER)
	if not await _until(func() -> bool: return world.messages.lines().has(me + long)):
		return "the long line never came"
	if world.views[own]._speech_left <= 4.0 or world.views[own]._speech_left > 12.0:
		return "a long line stays up %s s" % world.views[own]._speech_left
	if world.views[own]._speech.width < 600.0 or world.views[own]._speech.font_size > 24:
		return "overhead text: %s wide, size %s" % [world.views[own]._speech.width, world.views[own]._speech.font_size]

	var said: RichTextLabel = world.messages.find_children("*", "RichTextLabel", true, false)[0]
	if said.get_theme_font_size("normal_font_size") != 13 or input.get_theme_font_size("font_size") != 13:
		return "chat text is not 13 px"

	# What could not be sent stays in the box.
	var send: Callable = chat.send
	chat.send = func(_text: String) -> bool: return false
	_key(world, KEY_ENTER)  # chat let go after sending
	_type(world, "kept")
	_key(world, KEY_ENTER)
	if input.text != "kept":
		return "an unsent line was lost"
	chat.send = send
	input.text = ""

	# Putting it behind another tab gives the keys back; Enter brings it forward again.
	var tabbed: Dictionary = JSON.parse_string(windows.serialize())
	var shared: Array = tabbed.frames.filter(func(f: Dictionary) -> bool: return f.tabs.has("inventory"))
	tabbed.frames = tabbed.frames.filter(func(f: Dictionary) -> bool: return not f.tabs.has("messages"))
	shared[0].tabs.append("messages")
	windows.apply(JSON.stringify(tabbed))
	await get_tree().process_frame
	running = world.run_enabled
	_key(world, KEY_R)
	if chat.active() or world.run_enabled == running:
		return "keys stayed in a chat behind a tab"
	_key(world, KEY_R)
	_key(world, KEY_ENTER)
	await get_tree().process_frame
	if not windows.is_shown("messages") or not chat.active():
		return "Enter: shown %s, active %s" % [windows.is_shown("messages"), chat.active()]

	# Editing the interface is not a time to type.
	windows.set_editing(true)
	await get_tree().process_frame
	await get_tree().process_frame
	_key(world, KEY_ENTER)
	if chat.active():
		return "chat is active while editing"
	windows.set_editing(false)
	return ""

## The overlays by command and from the Settings window, and holding the server's ticks.
func _dev_tools(world: Node3D, conn: Node) -> Variant:
	var overlays: Node3D = world.overlays
	world.chat.submit_text("::show grid")
	world.chat.submit_text("::show interest")
	if not await _until(func() -> bool: return overlays.drawn("grid") == 1 and overlays.drawn("interest") == 1):
		return "::show drew grid %d, interest %d" % [overlays.drawn("grid"), overlays.drawn("interest")]
	world.chat.submit_text("::show height")
	world.chat.submit_text("::show chunks")
	if not await _until(func() -> bool: return overlays.drawn("height") == 2 and overlays.drawn("chunks") == 1):
		return "::show drew height %d, chunks %d" % [overlays.drawn("height"), overlays.drawn("chunks")]
	_key(world, KEY_ESCAPE)
	await get_tree().process_frame
	_press(world, world.settings.button_rect("Settings").get_center(), MOUSE_BUTTON_LEFT)
	await get_tree().process_frame
	var options: Control = world.options
	if not options.visible or world.settings.visible or not options.overlay_box("grid").button_pressed:
		return "Settings from the Esc screen: shown %s" % options.visible
	options.show_page("Developer")
	options.render_mode_button("clay").pressed.emit()
	if get_viewport().debug_draw != Viewport.DEBUG_DRAW_LIGHTING:
		return "Lighting only left the viewport drawing %d" % get_viewport().debug_draw
	world.dev_render.reset()
	if get_viewport().debug_draw != Viewport.DEBUG_DRAW_DISABLED or not options.render_mode_button("game").button_pressed:
		return "Reset left the viewport drawing %d" % get_viewport().debug_draw
	# Scenery hidden stays hidden for squares that stream in later.
	options.render_kind_box("scenery").button_pressed = false
	var camera: Camera3D = world.rig.camera
	if camera.get_cull_mask_value(13) or not camera.get_cull_mask_value(11):
		return "hiding scenery left the camera drawing %d" % camera.cull_mask
	var streamed := Node3D.new()
	var prop := MeshInstance3D.new()
	streamed.add_child(prop)
	var soil := MeshInstance3D.new()
	soil.set_meta("render_kind", "terrain")
	streamed.add_child(soil)
	world.map.add_child(streamed)
	var layers := [prop.layers, soil.layers]
	streamed.free()
	if layers != [1 << 12, 1 << 10]:
		return "a prop and ground streamed in on layers %s" % [layers]
	var own_view: Node3D = world.views[conn.own_id()]
	var bodies := own_view.find_children("*", "MeshInstance3D", true, false)
	if bodies.is_empty() or not bodies.all(func(part: MeshInstance3D) -> bool: return part.layers == 1 << 13):
		return "the player is not all on the characters layer"
	world.dev_render.reset()
	if not camera.get_cull_mask_value(13) or not options.render_kind_box("scenery").button_pressed:
		return "Reset left scenery hidden"
	world.chat.submit_text("::view normals")
	if get_viewport().debug_draw != Viewport.DEBUG_DRAW_NORMAL_BUFFER or not options.render_mode_button("normals").button_pressed:
		return "::view normals left the viewport drawing %d" % get_viewport().debug_draw
	world.chat.submit_text("::view reset")
	if get_viewport().debug_draw != Viewport.DEBUG_DRAW_DISABLED:
		return "::view reset left the viewport drawing %d" % get_viewport().debug_draw
	for name: String in ["collision", "ids", "path"]:
		options.overlay_box(name).button_pressed = true
	options.overlay_box("grid").button_pressed = false
	if overlays.is_on("grid") or overlays.drawn("grid") != 0:
		return "unticking the grid left it drawn"
	if not await _until(func() -> bool: return overlays.drawn("collision") == 1 and not overlays.label_texts().is_empty()):
		return "collision %d, ids %s" % [overlays.drawn("collision"), overlays.label_texts()]
	# The headless run has no pointer, so give the path one, and read it before the next frame takes it away.
	var here := _tile(conn.entity_position(conn.own_id()))
	overlays.update(world._library, here, world.plane, here + Vector2i(3, 0), {})
	if overlays.drawn("path") != 1:
		return "no path was drawn to a tile three east"
	options.command_button("::tick pause").pressed.emit()
	if not await _until(func() -> bool: return _said(world, "Ticks held")):
		return "pausing was not answered"
	options.command_button("::tick resume").pressed.emit()
	if not await _until(func() -> bool: return _said(world, "Ticks running again.")):
		return "resuming was not answered"
	_key(world, KEY_ESCAPE)
	if options.visible or world.settings.visible:
		return "Esc over Settings: shown %s, menu %s" % [options.visible, world.settings.visible]
	# Count the rats, not everyone: a dog wandering into view meanwhile must not change the number.
	var rats := func() -> int:
		return world.npcs.values().filter(func(npc: Dictionary) -> bool: return npc.get("name", "") == "Slag rat").size()
	var before: int = rats.call()
	world.chat.submit_text("::spawn slag_rat 2")
	if not await _until(func() -> bool: return rats.call() == before + 2):
		return "::spawn made %d" % (rats.call() - before)
	world.chat.submit_text("::spawn clear")
	if not await _until(func() -> bool: return rats.call() == before):
		return "::spawn clear left %d" % (rats.call() - before)
	world.chat.submit_text("::show off")
	if not overlays.shown().is_empty():
		return "::show off left %s" % [overlays.shown()]
	return ""

static func _said(world: Node3D, start: String) -> bool:
	return Array(world.messages.lines()).any(func(l: String) -> bool: return l.begins_with(start))

## The dev view, what gets highlighted, and the slot grids. Returns what went wrong, or an empty string.
func _panels(world: Node3D, conn: Node) -> Variant:
	var windows: Control = world.windows
	windows.reset()
	for i in 3:
		await get_tree().process_frame

	# The dev view: F1 goes round compact, full and off, typing or not.
	var dev: Control = world.dev_view
	var said := func(words: Array) -> bool: return words.all(func(w: String) -> bool: return dev.text().contains(w))
	if not dev.visible or dev.graphs_shown():
		return "the dev view does not start compact"
	if not await _until(func() -> bool: return said.call(["fps", "frame", "ping", "tick", "level", "square"]) and not dev.text().contains("?")):
		return "the compact view says '%s'" % dev.text()
	if dev.text().contains("draw calls"):
		return "the compact view says too much"
	_key(world, KEY_F1)
	await get_tree().create_timer(1.3).timeout
	if not dev.visible or not dev.graphs_shown() 			or not said.call(["draw calls", "triangles", "tile", "pointer", "camera", "NPCs", "items", "nodes", "game cpu", "server cpu"]):
		return "the full view says '%s'" % dev.text()
	if dev.text().contains("?"):
		return "figures are missing from '%s'" % dev.text()
	get_tree().root.size = Vector2i(1024, 640)
	for i in 3:
		await get_tree().process_frame
	if not Rect2(0, 0, 1024, 640).encloses(dev.get_global_rect()):
		return "the full view does not fit: %s" % [dev.get_global_rect()]
	get_tree().root.size = Vector2i(1920, 1080)
	if dev.mouse_filter != Control.MOUSE_FILTER_IGNORE:
		return "the dev view takes clicks"
	_key(world, KEY_F1)
	await get_tree().process_frame
	if dev.visible:
		return "a second F1 did not turn it off"
	world.chat.activate()
	_key(world, KEY_F1)
	if not dev.visible or dev.graphs_shown() or not world.chat.active():
		return "F1 while typing: shown %s, chat %s" % [dev.visible, world.chat.active()]
	world.chat.deactivate()

	# Help: F2 opens it and Esc shuts it; a command goes into the chat line.
	var help: Control = world.help
	_key(world, KEY_F2)
	await get_tree().process_frame
	if not help.visible or help.command_button("::tele") == null:
		return "F2: shown %s, ::tele listed %s" % [help.visible, help.command_button("::tele") != null]
	_key(world, KEY_ESCAPE)
	if help.visible or world.settings.visible:
		return "Esc over help: help %s, menu %s" % [help.visible, world.settings.visible]
	world.chat.submit_text("::help")
	if not help.visible:
		return "::help did not open the help window"
	help.command_button("::tele").pressed.emit()
	if help.visible or not world.chat.active() or world.chat.input.text != "::tele ":
		return "picking ::tele: help %s, chat %s '%s'" % [help.visible, world.chat.active(), world.chat.input.text]
	world.chat.input.clear()
	world.chat.deactivate()

	# Only what can be used lights up; scenery with nothing but examine does not.
	world.rig.set_angles(0.0, deg_to_rad(52.0))
	world.rig.snap_to(world.views[conn.own_id()].position)
	await get_tree().process_frame
	var screen: Rect2 = world.get_viewport().get_visible_rect()
	var plain := 0
	var usable := 0
	for x in range(40, int(screen.size.x), 40):
		for y in range(40, int(screen.size.y), 40):
			var at := Vector2(x, y)
			var found: Array = world.targets_at(at)
			if found.is_empty() or not world.pointer_in_world(at):
				continue
			var can_use: bool = found.any(func(t: Dictionary) -> bool: return not t.options.is_empty())
			world.hover_at(at)
			if can_use != (world.highlighted() != null):
				return "%s highlighted %s" % [found.map(func(t: Dictionary) -> String: return t.name), world.highlighted()]
			usable += int(can_use)
			plain += int(not can_use)
	if plain == 0 or usable == 0:
		return "the hover check saw %d plain and %d usable things" % [plain, usable]
	world.hover_at(null)

	# Slots keep their size; the window decides how many fit across, and scrolls the rest.
	for id: String in ["inventory"]:
		if not windows.is_shown(id):
			windows.show_window(id)
		var grid: Control = world.slot_panels[id]
		var home: Rect2 = windows.window_rect(id)
		await _resize(windows, id, home.size)
		var cell: float = grid.cell
		var across: int = grid.columns()
		if across != 5 or grid.get_v_scroll_bar().visible:
			return "%s at its own size: %d across, scrolling %s" % [id, across, grid.get_v_scroll_bar().visible]
		await _resize(windows, id, Vector2(home.size.x * 2.0, home.size.y))
		if grid.columns() <= across or grid.cell != cell:
			return "%s twice as wide: %d across of %s px" % [id, grid.columns(), grid.cell]
		await _resize(windows, id, Vector2(home.size.x, 100.0))
		if not grid.get_v_scroll_bar().visible or grid.cell != cell:
			return "%s at 100 px tall does not scroll" % id
		windows.reset()

	# A line starts beside the name even when its first word is too long for that, and breaks at the edge.
	var who := "Somebody Longish"
	for width: float in [460.0, 240.0]:
		await _resize(windows, "messages", Vector2(width, 170.0))
		for body: String in ["a".repeat(55), "a".repeat(300), "hi " + "b".repeat(200)]:
			world.messages.add_line(body, who)
			for i in 3:
				await get_tree().process_frame
			var label: RichTextLabel = world.messages.find_children("*", "RichTextLabel", true, false).back()
			if label.get_character_line(who.length() + 2) != 0 or label.get_content_width() > label.size.x + 1.0:
				return "at %s px '%s...' starts on line %d, %s wide of %s" % [width, body.left(8),
					label.get_character_line(who.length() + 2), label.get_content_width(), label.size.x]
			if world.messages.lines()[-1] != "%s: %s" % [who, body]:
				return "wrapping changed the text"
	world.messages.add_line("an ordinary sentence keeps its words whole", who)
	await get_tree().process_frame
	var last: RichTextLabel = world.messages.find_children("*", "RichTextLabel", true, false).back()
	if last.get_parsed_text() != world.messages.lines()[-1]:
		return "break points were put in ordinary words"
	windows.reset()
	return ""

func _resize(windows: Control, id: String, to: Vector2) -> void:
	var layout: Dictionary = JSON.parse_string(windows.serialize())
	for frame: Dictionary in layout.frames:
		if frame.tabs.has(id):
			frame.w = to.x
			frame.h = to.y
	windows.apply(JSON.stringify(layout))
	for i in 3:
		await get_tree().process_frame

## The inventory, items on the ground and Use. Returns what went wrong, or an empty string.
func _carrying(world: Node3D, conn: Node) -> Variant:
	var windows: Control = world.windows
	var own: int = conn.own_id()
	windows.reset()
	for i in 3:
		await get_tree().process_frame
	var bag: Control = world.slot_panels.inventory
	var here := Vector2i(42, 60)  # out of the streets: nobody walks over what is dropped
	await _stand_at(world, conn, here)
	conn.say("::item scrap_steel 2")
	if not await _until(func() -> bool: return bag.items.size() == 2):
		return "the command gave %s" % [bag.items]
	if bag.icon_of(0) == null:
		return "scrap has no icon"

	# The item is dragged, not the slot: slot 0 stays where it is and is now empty.
	var first: Rect2 = bag.slot_rect(0)
	_drag(world, first.get_center(), bag.slot_rect(5).get_center())
	# Shown where it was dropped before the server answers: no flick back to the old slot.
	if not bag.items.has(5) or bag.items.has(0):
		return "until the server answered, the drag showed %s" % [bag.items.keys()]
	await _pause()  # and the server's answer agrees
	if not await _until(func() -> bool: return bag.items.has(5) and not bag.items.has(0)):
		return "dragging left %s" % [bag.items.keys()]
	if bag.slot_rect(0) != first:
		return "the slot moved"
	if not world.using.is_empty():
		return "a drag selected the item for use"

	# Right click: Use, Drop, Examine, Cancel.
	_press(world, bag.slot_rect(5).get_center(), MOUSE_BUTTON_RIGHT)
	var texts: Array = world.menu.entry_texts()
	if texts != ["Use Scrap steel", "Drop Scrap steel", "Examine Scrap steel", "Cancel"]:
		return "the item's menu is %s" % [texts]
	world.menu.choose(texts.find("Drop Scrap steel"))
	if not await _until(func() -> bool: return world.ground.at(here).size() == 1 and bag.items.size() == 1):
		return "dropping left %s carried, %s underfoot" % [bag.items, world.ground.at(here)]
	if world.ground.lines(here) != ["Scrap steel"]:
		return "one dropped scrap is labelled %s" % [world.ground.lines(here)]
	await get_tree().process_frame
	var dot := Vector2(here) + Vector2(0.5, 0.5)
	if not world.minimap.heaps().has(dot):
		return "no red dot for the scrap: %s" % [world.minimap.heaps()]

	# On the ground it is a thing with Pick up and Examine, lit on hover; walking about does not collect it.
	await _walk_to(world, conn, here + Vector2i(-2, 0))
	world.rig.set_angles(0.0, deg_to_rad(52.0))
	world.rig.snap_to(world.views[own].position)
	await get_tree().process_frame
	var spot: Vector2 = world.rig.camera.unproject_position(TileSpaceOf.to_world(Vector2(here)) + Vector3(0.0, 0.05, 0.0))
	world.hover_at(spot)
	if world.hover_text() != "Pick up Scrap steel" or world.highlighted() == null:
		return "hovering the scrap says '%s'" % world.hover_text()
	world.open_menu(spot)
	texts = world.menu.entry_texts()
	if not (texts.has("Pick up Scrap steel") and texts.has("Examine Scrap steel")):
		return "its menu is %s" % [texts]
	world.menu.close()
	if bag.items.size() != 1:
		return "walking about picked something up"
	await _pause()
	world.click_at(spot)
	if not await _until(func() -> bool: return bag.items.size() == 2 and world.ground.at(here).is_empty()):
		return "picking up left %s carried, %s there" % [bag.items, world.ground.at(here)]

	# Left click is Use: the item is lit and the next click says what it is used on.
	var slots: Array = bag.items.keys()
	slots.sort()
	_press(world, bag.slot_rect(slots[0]).get_center(), MOUSE_BUTTON_LEFT)
	if world.using.get("slot", -1) != slots[0] or bag.selected != slots[0]:
		return "left click selected %s" % [world.using]
	await _stand_at(world, conn, Vector2i(26, 18))
	await _until(func() -> bool: return world.npcs.values().any(func(n: Dictionary) -> bool: return n.name == "Mara"))
	var mara := -1
	for id: int in world.npcs:
		if world.npcs[id].name == "Mara":
			mara = id
	world.rig.distance = 26.0  # far enough out that Mara is on screen wherever they have wandered
	world.rig.set_angles(0.0, deg_to_rad(52.0))
	world.rig.snap_to(world.views[own].position)
	for i in 3:
		await get_tree().process_frame
	if world.using.is_empty():
		return "walking by command ended the selection"
	var on_mara: Vector2 = world.rig.camera.unproject_position(world.views[mara].position + Vector3(0.0, 1.0, 0.0))
	world.hover_at(on_mara)
	if world.hover_text() != "Use Scrap steel → Mara":
		return "hovering Mara with scrap says '%s' at %s" % [world.hover_text(), on_mara]
	var tip: Control = world.tooltip
	var words: Array = [["Use", UiThemeOf.TEXT], ["Scrap steel", UiThemeOf.NAME_ITEM], ["→", UiThemeOf.DIM],
		["Mara", UiThemeOf.NAME_NPC]]
	if tip.words() != words:
		return "the tooltip is coloured %s" % [tip.words()]
	var by_pointer: Vector2 = tip.get_global_rect().position - on_mara
	if by_pointer.x < 4.0 or by_pointer.y < 4.0 or by_pointer.length() > 40.0:
		return "the tooltip is %s from the pointer" % by_pointer
	for part: Control in [tip] + tip.find_children("*", "Control", true, false):
		if part.mouse_filter != Control.MOUSE_FILTER_IGNORE:
			return "the tooltip would eat clicks (%s)" % part
	var screen: Vector2 = world.get_viewport().get_visible_rect().size
	tip.show_words(words, screen - Vector2(2.0, 2.0))
	if not Rect2(Vector2.ZERO, screen).encloses(tip.get_global_rect()):
		return "the tooltip left the screen: %s" % tip.get_global_rect()
	# Over bare ground the held item is still named; over another carried item, what it would be used on.
	var bare := _bare_ground(world, own)
	world.hover_at(bare)
	if world.hover_text() != "Use Scrap steel →":
		return "using over bare ground says '%s'" % world.hover_text()
	world.hover_at(bag.slot_rect(slots[1]).get_center())
	if world.hover_text() != "Use Scrap steel → Scrap steel":
		return "using over a carried item says '%s'" % world.hover_text()
	world.stop_using()
	world.hover_at(bag.slot_rect(slots[1]).get_center())
	if world.hover_text() != "Use Scrap steel":
		return "over a carried item it says '%s'" % world.hover_text()
	for silent: Variant in [bag.slot_rect(20).get_center(), bare, world.minimap.map_rect().get_center(), null]:
		world.hover_at(silent)
		if world.hover_text() != "" or tip.visible:
			return "over %s it says '%s'" % [silent, world.hover_text()]
	world.open_menu(on_mara)
	world.hover_at(on_mara)
	if tip.visible:
		return "the tooltip shows over an open menu"
	world.menu.close()
	_press(world, bag.slot_rect(slots[0]).get_center(), MOUSE_BUTTON_LEFT)
	world.open_menu(on_mara)
	if not world.menu.entry_texts().has("Use Scrap steel → Mara"):
		return "the menu while using is %s" % [world.menu.entry_texts()]
	world.menu.close()
	var nothing := "Nothing interesting happens."
	var heard := func() -> int: return Array(world.messages.lines()).count(nothing)
	var before: int = heard.call()
	await _pause()
	_press(world, bag.slot_rect(slots[1]).get_center(), MOUSE_BUTTON_LEFT)
	if not await _until(func() -> bool: return heard.call() == before + 1):
		return "using one item on another said nothing"
	if not world.using.is_empty() or bag.selected != -1:
		return "the selection stayed after using it"
	await _pause()
	_press(world, bag.slot_rect(slots[0]).get_center(), MOUSE_BUTTON_LEFT)
	world.click_at(on_mara)
	if not world.using.is_empty() or world.selected_name() != "Mara":
		return "using on Mara: still %s, marked '%s'" % [world.using, world.selected_name()]
	if not await _until(func() -> bool: return heard.call() == before + 2):
		return "using on Mara said nothing"

	# Other clicks end the selection: the same item, an empty slot, the minimap, the ground; and Esc.
	for where: Vector2 in [bag.slot_rect(slots[0]).get_center(), bag.slot_rect(20).get_center(),
			world.minimap.map_rect().get_center() + Vector2(6.0, 0.0)]:
		_press(world, bag.slot_rect(slots[0]).get_center(), MOUSE_BUTTON_LEFT)
		_press(world, where, MOUSE_BUTTON_LEFT)
		if not world.using.is_empty():
			return "a click at %s kept the selection" % where
	_press(world, bag.slot_rect(slots[0]).get_center(), MOUSE_BUTTON_LEFT)
	world.click_at(_bare_ground(world, own))
	if not world.using.is_empty() or not world.has_destination:
		return "a click on the ground: using %s, walking %s" % [world.using, world.has_destination]
	_press(world, bag.slot_rect(slots[0]).get_center(), MOUSE_BUTTON_LEFT)
	_key(world, KEY_ESCAPE)
	if not world.using.is_empty() or not world.settings.visible:
		return "Esc: using %s, screen %s" % [world.using, world.settings.visible]
	_key(world, KEY_ESCAPE)

	await _pause()
	conn.say("::item scrip 150000")
	if not await _until(func() -> bool: return bag.items.size() == 3):
		return "no scrip"
	var scrip: int = bag.items.keys().filter(func(s: int) -> bool: return not slots.has(s))[0]
	if bag.count_text(scrip) != "150K" or bag.count_text(slots[0]) != "":
		return "counts read '%s' and '%s'" % [bag.count_text(scrip), bag.count_text(slots[0])]

	world.rig.distance = 14.0
	world.rig.set_angles(0.0, deg_to_rad(52.0))
	await _stand_at(world, conn, here)
	for slot: int in [slots[0], slots[1], scrip]:
		await _pause()
		conn.drop_item(slot)
	if not await _until(func() -> bool: return world.ground.at(here).size() == 3):
		return "the pile is %s" % [world.ground.at(here)]
	if world.ground.lines(here) != ["Scrip (150K)", "Scrap steel ×2"]:
		return "the pile is labelled %s" % [world.ground.lines(here)]
	await get_tree().process_frame
	if world.minimap.heaps().count(Vector2(here) + Vector2(0.5, 0.5)) != 1:
		return "the pile has dots %s" % [world.minimap.heaps()]

	var heap: Node3D = GroundItemsOf.new()
	heap.library = world.ground.library
	world.add_child(heap)
	var kinds: PackedInt64Array = heap.library.item_ids()
	var many := []
	for i in kinds.size():
		many.append({"id": i, "x": 1, "y": 1, "item": kinds[i], "count": 1})
	heap.apply(many, PackedInt64Array())
	var shown: Array = heap.lines(Vector2i(1, 1))
	if shown.size() != 6 or shown[5] != "+ %d more" % (kinds.size() - 5):
		return "a big pile is labelled %s" % [shown]
	heap.apply([], PackedInt64Array(range(kinds.size())))
	if not heap.lines(Vector2i(1, 1)).is_empty() or not heap.tiles().is_empty() 			or heap.find_children("*", "Label3D", true, false).any(func(l: Node) -> bool: return not l.get_parent().is_queued_for_deletion()):
		return "an emptied tile kept its labels"
	heap.queue_free()
	return ""

## Gear: a left click puts it on, it shows on the character, and a left click in Equipment takes it off.
func _dressing(world: Node3D, conn: Node) -> Variant:
	var windows: Control = world.windows
	windows.reset()
	for i in 3:
		await get_tree().process_frame
	var bag: Control = world.slot_panels.inventory
	var gear: Control = world.slot_panels.equipment
	var me: Node3D = world.views[conn.own_id()]
	if me.shows_part("Backpack"):
		return "a bare character has a backpack"
	var hair: int = me.hair_triangles()
	if hair == 0:
		return "a bare head has no hair"

	var wanted := ["pipe_wrench", "hard_hat", "bin_lid", "canvas_pack", "work_gloves"]
	var had: int = bag.items.size()
	for name: String in wanted:
		await _pause()
		conn.say("::item " + name)
	if not await _until(func() -> bool: return bag.items.size() == had + wanted.size()):
		return "the commands gave %s" % [bag.items]
	var slot_of := func(label: String) -> int:
		for slot: int in bag.items:
			if bag.info(slot).name == label:
				return slot
		return -1

	var wrench: int = slot_of.call("Pipe wrench")
	_press(world, bag.slot_rect(wrench).get_center(), MOUSE_BUTTON_RIGHT)
	var texts: Array = world.menu.entry_texts()
	if texts != ["Equip Pipe wrench", "Use Pipe wrench", "Drop Pipe wrench", "Examine Pipe wrench", "Cancel"]:
		return "the wrench's menu is %s" % [texts]
	world.menu.close()
	world.hover_at(bag.slot_rect(wrench).get_center())
	if world.hover_text() != "Equip Pipe wrench":
		return "over the wrench it says '%s'" % world.hover_text()

	for label: String in ["Pipe wrench", "Hard hat", "Bin lid", "Canvas pack", "Work gloves"]:
		await _pause()
		var count: int = gear.items.size()
		_press(world, bag.slot_rect(slot_of.call(label)).get_center(), MOUSE_BUTTON_LEFT)
		if not await _until(func() -> bool: return gear.items.size() == count + 1):
			return "left click did not put on the %s: %s" % [label, gear.items]
	if not world.using.is_empty():
		return "putting gear on left it selected for use"
	await get_tree().process_frame
	if me.worn_pieces() != ["BinLid", "HardHat", "PipeWrench", "WorkGloves", "WorkGloves"]:  # gloves on both hands
		return "on the character: %s" % [me.worn_pieces()]
	# A fitted brace shows on the arm.
	world.news.handle({"type": "implants", "items": [{"slot": 0, "item": world._library.id_of("item.grip_brace"), "count": 1}]})
	if me.worn_pieces().count("GripBrace") != 1:
		return "the brace does not show: %s" % [me.worn_pieces()]
	world.news.handle({"type": "implants", "items": []})
	if me.worn_pieces().has("GripBrace"):
		return "the brace stayed after it was taken out"
	if not me.shows_part("Backpack"):
		return "the pack does not show"
	var trimmed: int = me.hair_triangles()
	if trimmed >= hair:
		return "the hat trimmed nothing (%d of %d)" % [trimmed, hair]

	# The Equipment window shares the inventory's frame; its tab brings it forward.
	_press(world, windows.tab_rect("equipment").get_center(), MOUSE_BUTTON_LEFT)
	for i in 3:
		await get_tree().process_frame
	if not windows.is_shown("equipment"):
		return "the Equipment tab did not show it"
	var head := 0
	var at: Vector2 = gear.slot_rect(head).get_center()
	world.hover_at(at)
	if world.hover_text() != "Unequip Hard hat":
		return "over the worn hat it says '%s'" % world.hover_text()
	_press(world, at, MOUSE_BUTTON_RIGHT)
	texts = world.menu.entry_texts()
	if texts != ["Unequip Hard hat", "Examine Hard hat", "Cancel"]:
		return "a worn item's menu is %s" % [texts]
	world.menu.close()
	# On and off again: the same hair comes back each time.
	for round in 2:
		await _pause()
		_press(world, gear.slot_rect(head).get_center(), MOUSE_BUTTON_LEFT)
		if not await _until(func() -> bool: return not gear.items.has(head) and slot_of.call("Hard hat") >= 0):
			return "left click did not take the hat off: %s" % [gear.items]
		if me.hair_triangles() != hair or me.worn_pieces().has("HardHat"):
			return "bare headed again: %d of %d hair, %s" % [me.hair_triangles(), hair, me.worn_pieces()]
		await _pause()
		conn.equip(slot_of.call("Hard hat"))
		if not await _until(func() -> bool: return gear.items.has(head)):
			return "the hat would not go back on"
		if me.hair_triangles() != trimmed:
			return "trimmed %d the second time, %d before" % [me.hair_triangles(), trimmed]

	# Someone else sees it.
	var peer: Node = ClassDB.instantiate("GameConnection")
	add_child(peer)
	if not peer.connect_to("127.0.0.1", conn.server_port(), "Onlooker"):
		return "onlooker could not connect: " + peer.last_error()
	var seen := []
	if not await _until(func() -> bool:
		for event: Dictionary in peer.poll_events():
			if event.type == "welcomed":
				peer.say("::tele 33 23")  # a new character rides in from the tunnel, far outside our view; come to us
			if event.type == "appearance":
				seen.append(event.items.size())
		return not seen.is_empty()):
		return "the onlooker saw nothing worn"
	if seen[0] != 4:
		return "the onlooker saw %d things, not 4" % seen[0]
	peer.shutdown()
	if not await _until(func() -> bool: return world.views.size() - world.npcs.size() == 1):
		return "the onlooker did not leave"
	return ""

## The bank: open it at Odile's, move things both ways by clicks, menu, buttons and a typed amount, and close it.
## A heap worked until something comes out, with the animation, XP and a level; and the spots in the canal.
func _gathering(world: Node3D, conn: Node) -> Variant:
	var skills: Control = world.slot_panels.skills
	# Level 1 in everything, but 10 in Constitution.
	if skills.level_of("Salvaging") != 1 or skills.total() != skills._skills.size() + 9:
		return "a new character's skills total %d" % skills.total()
	await _stand_at(world, conn, Vector2i(22, 12))
	var own: int = conn.own_id()
	await _pause()
	conn.say("::item pry_bar")
	await _pause()
	conn.say("::setlevel salvaging 4")
	if not await _until(func() -> bool: return skills.level_of("Salvaging") == 4):
		return "setting a level showed %d" % skills.level_of("Salvaging")
	var heaps: Array = world.map.targets().filter(func(t: Dictionary) -> bool: return t.name == "Slag heap")
	heaps.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		var at: Vector3 = world.views[own].position
		return a.bounds.get_center().distance_to(at) < b.bounds.get_center().distance_to(at))
	world.perform({"kind": "option", "option": 0, "target": heaps[0]})
	if not await _until(func() -> bool: return world.views[own].clip() == "Interact"):
		return "working looks like %s; %s" % [world.views[own].clip(), world.messages.lines().slice(-3)]
	# Clicking the same heap again gets no reply, and must not leave it marked.
	await get_tree().create_timer(0.8).timeout
	world.perform({"kind": "option", "option": 0, "target": heaps[0]})
	await get_tree().create_timer(0.9).timeout
	if world.selected_name() != "":
		return "the heap stayed marked while being worked"
	var got := func() -> bool: return world.messages.lines().has("You salvage some scrap steel.")
	var deadline := Time.get_ticks_msec() + 3 * TIMEOUT_MS
	while Time.get_ticks_msec() < deadline and not got.call():
		await get_tree().process_frame
	if not got.call():
		return "nothing came out of the heap"
	if not world.notices.texts().has("You salvage some scrap steel."):
		return "the catch is not a notice: %s" % [world.notices.texts()]
	if not await _until(func() -> bool: return world.xp_drops.texts().has("Salvaging +15")):
		return "no XP drop: %s" % [world.xp_drops.texts()]
	await _walk_to(world, conn, Vector2i(22, 12))
	if not await _until(func() -> bool: return world.views[own].clip() == "Idle"):
		return "still working after walking off"

	# The scrap goes to the workbench and comes back a shiv.
	var benches: Array = world.map.targets().filter(func(t: Dictionary) -> bool: return t.name == "Workbench")
	if benches.is_empty():
		return "there is no workbench to be seen"
	world.perform({"kind": "option", "option": 0, "target": benches[0]})
	deadline = Time.get_ticks_msec() + 3 * TIMEOUT_MS
	while Time.get_ticks_msec() < deadline and not world.making.visible:
		await get_tree().process_frame
	if not world.making.visible or world.making.title() != "Workbench":
		return "the workbench did not open: %s" % [world.messages.lines().slice(-3)]
	if world.making.is_dimmed("Shiv"):
		return "the shiv is dimmed with scrap in hand"
	await _pause()
	_press(world, world.making.line("Shiv").get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if not await _until(func() -> bool: return not world.making.visible and world.views[own].clip() == "Interact"):
		return "choosing the shiv: open %s, clip %s; %s" % [world.making.visible, world.views[own].clip(),
			world.messages.lines().slice(-3)]
	if not await _until(func() -> bool: return world.messages.lines().has("You make a shiv.")):
		return "no shiv: %s" % [world.messages.lines().slice(-3)]

	await _stand_at(world, conn, Vector2i(46, -1))
	var spot := -1
	for id: int in world.npcs:
		if world.npcs[id].name == "Fishing spot":
			spot = id
	if spot < 0:
		return "there is no fishing spot to be seen"
	if world.views[spot].bounds().size.y > 0.6:
		return "a spot on the water is as tall as a person"

	# Fishing puts the line in the hand, in place of the weapon; walking off gives the weapon back.
	var bag: Control = world.slot_panels.inventory
	for slot: int in bag.items:
		if bag.info(slot).name == "Shiv":
			conn.equip(slot)
	var me: Node3D = world.views[own]
	var shows := func() -> bool:
		return me.find_children("Shiv", "Node3D", true, false).any(func(n: Node3D) -> bool: return n.is_visible_in_tree())
	if not await _until(shows):
		return "the shiv is not in the hand"
	await _pause()
	conn.say("::item hand_line")
	await _pause()
	conn.interact_npc(spot, 0, false)
	if not await _until(func() -> bool: return me.holding() == "hand_line"):
		return "no line while fishing: %s, %s" % [me.clip(), world.messages.lines().slice(-3)]
	if shows.call():
		return "the shiv shows along with the line"
	await _walk_to(world, conn, Vector2i(46, -3))
	if not await _until(func() -> bool: return me.holding() == ""):
		return "the line stayed after walking off"
	if not shows.call():
		return "the shiv did not come back"
	return ""

func _banking(world: Node3D, conn: Node) -> Variant:
	var bank: Control = world.bank
	var bag: Control = world.slot_panels.inventory
	await _stand_at(world, conn, Vector2i(54, 31))
	var odile := -1
	for id: int in world.npcs:
		if world.npcs[id].name == "Odile":
			odile = id
	if odile < 0:
		return "Odile is nowhere to be seen"
	if absf(angle_difference(world.views[odile].rotation.y, PI / 2.0)) > 0.01:
		return "Odile does not face the counter"
	if bank.visible:
		return "the bank is open before anyone asked"
	await _pause()
	conn.say("::item scrap_steel 3")
	var count_of := func(panel: Control, label: String) -> int:
		var total := 0
		for slot: int in panel.items:
			if panel.info(slot).name == label:
				total += panel.items[slot].count
		return total
	var slot_of := func(panel: Control, label: String) -> int:
		for slot: int in panel.items:
			if panel.info(slot).name == label:
				return slot
		return -1
	if not await _until(func() -> bool: return count_of.call(bag, "Scrap steel") >= 3):
		return "no scrap to bank"
	var scrap: int = count_of.call(bag, "Scrap steel")

	await _pause()
	conn.interact_npc(odile, 0, false)
	if not await _until(func() -> bool: return bank.visible):
		return "Odile did not open the bank"
	for i in 3:
		await get_tree().process_frame
	if bank.grid.columns() != 12 or bank.carried.columns() != 4:
		return "the bank is %d across and its inventory %d" % [bank.grid.columns(), bank.carried.columns()]
	if bank.carried.items != bag.items or bank.gear.items != world.slot_panels.equipment.items:
		return "the bank shows different things from the windows"
	var worn: int = bank.gear.items.size()
	if worn == 0:
		return "nothing is worn to test with"
	for id: String in ["inventory", "equipment"]:
		if not world.veils[id].notice().ends_with("Currently unavailable"):
			return "the %s window is not shaded" % id
	if not bank.carried.is_visible_in_tree() or bank.gear.is_visible_in_tree():
		return "the bank does not start on its inventory tab"
	# The title, the slots and the amounts keep one left edge, and the two columns end together.
	for i in 3:
		await get_tree().process_frame
	var left: float = bank.title_label.global_position.x
	var slot_left: float = bank.grid.slot_rect(0).position.x + bank.grid.GAP
	if left != slot_left or bank.picks.global_position.x != left:
		return "bank edges: title %s, slots %s, amounts %s" % [left, slot_left, bank.picks.global_position.x]
	if bank.deposit_all.get_global_rect().end.y != bank.picks.get_global_rect().end.y:
		return "the bank's footer is uneven: %s and %s" % [bank.deposit_all.get_global_rect(), bank.picks.get_global_rect()]
	if bank.close_button.size.x != bank.close_button.size.y:
		return "the close button is %s" % bank.close_button.size

	# A left click moves the chosen amount, which starts at 1.
	var at: Vector2 = bank.carried.slot_rect(slot_of.call(bank.carried, "Scrap steel")).get_center()
	world.hover_at(at)
	if world.hover_text() != "Deposit 1 Scrap steel":
		return "over carried scrap it says '%s'" % world.hover_text()
	_press(world, at, MOUSE_BUTTON_LEFT)
	if not await _until(func() -> bool: return count_of.call(bank.grid, "Scrap steel") == 1):
		return "left click did not bank one: %s" % [bank.grid.items]
	_press(world, bank.picks.button(5).get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	await _pause()
	_press(world, bank.carried.slot_rect(slot_of.call(bank.carried, "Scrap steel")).get_center(), MOUSE_BUTTON_LEFT)
	if not await _until(func() -> bool: return count_of.call(bank.grid, "Scrap steel") == scrap):
		return "with 5 chosen the rest did not go: %s" % [bank.grid.items]

	# The menu offers the other amounts, and a typed one.
	_press(world, bank.grid.slot_rect(0).get_center(), MOUSE_BUTTON_RIGHT)
	var texts: Array = world.menu.entry_texts()
	var wanted := ["Withdraw 5", "Withdraw 1", "Withdraw 10", "Withdraw All", "Withdraw X…", "Examine"]
	wanted = wanted.map(func(verb: String) -> String: return verb + " Scrap steel") + ["Cancel"]
	if texts != wanted:
		return "a banked item's menu is %s" % [texts]
	world.menu.choose(4)
	await get_tree().process_frame
	if not bank.picks.typing():
		return "Withdraw X asked for nothing"
	var yaw: float = world.rig.yaw
	_type(world, "2")
	_key(world, KEY_ENTER)
	if not await _until(func() -> bool: return count_of.call(bank.carried, "Scrap steel") == 2):
		return "typing 2 withdrew %d" % count_of.call(bank.carried, "Scrap steel")
	if bank.picks.typing() or world.chat.active() or world.rig.yaw != yaw:
		return "typing an amount did more than that"

	# Scrolling over the grid does not zoom the camera.
	var distance: float = world.rig.distance
	_press(world, bank.grid.get_global_rect().get_center(), MOUSE_BUTTON_WHEEL_DOWN)
	_press(world, bank.get_global_rect().position + Vector2(4.0, 4.0), MOUSE_BUTTON_WHEEL_DOWN)
	await get_tree().process_frame
	if world.rig.distance != distance:
		return "scrolling the bank zoomed the camera"
	bank.grid.scroll_vertical = 0

	# The ordinary inventory is out of use meanwhile.
	var before: Dictionary = bag.items.duplicate()
	var beside: Vector2 = bag.slot_rect(slot_of.call(bag, "Scrap steel")).get_center()
	if not bank.get_global_rect().has_point(beside):
		_press(world, beside, MOUSE_BUTTON_LEFT)
		_press(world, beside, MOUSE_BUTTON_RIGHT)
		await _pause()
		if bag.items != before or world.menu.visible or not world.using.is_empty():
			return "the ordinary inventory still answered"

	# Deposit all takes what the shown tab shows.
	_press(world, bank.tab_button(1).get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	await _pause()
	_press(world, bank.deposit_all.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if not await _until(func() -> bool: return bank.gear.items.is_empty()):
		return "Deposit all on the equipment tab left %s" % [bank.gear.items]
	_press(world, bank.tab_button(0).get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	await _pause()
	_press(world, bank.deposit_all.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if not await _until(func() -> bool: return bank.carried.items.is_empty()):
		return "Deposit all on the inventory tab left %s" % [bank.carried.items]

	# On the equipment tab a click puts banked gear on; other things still come out.
	await _pause()
	_press(world, bank.tab_button(1).get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	for i in 3:
		await get_tree().process_frame
	var hat: Vector2 = bank.grid.slot_rect(slot_of.call(bank.grid, "Hard hat")).get_center()
	world.hover_at(hat)
	if world.hover_text() != "Wear Hard hat":
		return "on the equipment tab the banked hat says '%s'" % world.hover_text()
	world.hover_at(bank.grid.slot_rect(slot_of.call(bank.grid, "Scrap steel")).get_center())
	if world.hover_text() != "Withdraw 5 Scrap steel":
		return "on the equipment tab banked scrap says '%s'" % world.hover_text()
	_press(world, hat, MOUSE_BUTTON_LEFT)
	if not await _until(func() -> bool: return bank.gear.items.has(0)):
		return "the hat did not go on from the bank"
	await _pause()
	_press(world, bank.gear.slot_rect(0).get_center(), MOUSE_BUTTON_LEFT)
	if not await _until(func() -> bool: return bank.gear.items.is_empty()):
		return "clicking the worn hat did not bank it"
	_press(world, bank.tab_button(0).get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	_press(world, bank.grid.slot_rect(slot_of.call(bank.grid, "Hard hat")).get_center(), MOUSE_BUTTON_RIGHT)
	texts = world.menu.entry_texts()
	if texts[0] != "Withdraw 5 Hard hat" or not texts.has("Wear Hard hat"):
		return "on the inventory tab the banked hat offers %s" % [texts]
	world.menu.close()

	# Dragging in the bank swaps.
	await _pause()
	var first: int = bank.grid.items[0].item
	var second: int = bank.grid.items[1].item
	_drag(world, bank.grid.slot_rect(0).get_center(), bank.grid.slot_rect(1).get_center())
	await _pause()
	if bank.grid.items[0].item != second or bank.grid.items[1].item != first:
		return "dragging did not swap: %s" % [bank.grid.items]

	_key(world, KEY_ESCAPE)
	await _pause()
	if bank.visible or world.settings.visible:
		return "Esc did not just close the bank"
	conn.interact_npc(odile, 0, false)
	if not await _until(func() -> bool: return bank.visible):
		return "the bank did not open again"
	if bank.grid.items[0].item != second or bank.grid.items[1].item != first:
		return "the server did not hear of the drag: %s" % [bank.grid.items]
	_press(world, bank.close_button.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if bank.visible:
		return "the cross did not close it"
	await _pause()
	conn.interact_npc(odile, 0, false)
	if not await _until(func() -> bool: return bank.visible):
		return "the bank did not open a third time"

	# The interface files are read again while the bank is open.
	var old_bag: Control = world.slot_panels.inventory
	var held: Dictionary = old_bag.items.duplicate()
	var wrong: String = world.ui_watch.take()
	await get_tree().process_frame
	var new_bag: Control = world.slot_panels.inventory
	if not wrong.is_empty() or new_bag == old_bag or new_bag.items != held or not new_bag.locked or not bank.visible:
		return "reading the interface again said '%s'; the inventory holds %s, not %s" % [wrong, new_bag.items, held]
	if bank.grid.items[0].item != second or bank.size.x < 100.0:
		return "the bank did not come through reading the interface again"

	# It fits the smallest game window.
	get_tree().root.size = Vector2i(1024, 640)
	for i in 3:
		await get_tree().process_frame
	var screen := Rect2(Vector2.ZERO, world.get_viewport().get_visible_rect().size)
	if not screen.encloses(bank.get_global_rect()):
		return "at 1024 x 640 the bank is at %s" % [bank.get_global_rect()]
	get_tree().root.size = Vector2i(1920, 1080)

	await _stand_at(world, conn, Vector2i(54, 31))
	if bank.visible:
		return "walking off left the bank open"
	if world.veils.inventory.notice() != "":
		return "the shade stayed after the bank closed"
	return ""

## The shop: open it at Bel's, sell and buy by clicking, see prices and the shelf, and close it.
func _shopping(world: Node3D, conn: Node) -> Variant:
	var shop: Control = world.shop
	var bag: Control = world.slot_panels.inventory
	await _stand_at(world, conn, Vector2i(17, 28))
	var bel := -1
	for id: int in world.npcs:
		if world.npcs[id].name == "Bel":
			bel = id
	if bel < 0:
		return "Bel is nowhere to be seen"
	var count_of := func(panel: Control, label: String) -> int:
		var total := 0
		for slot: int in panel.items:
			if panel.info(slot).name == label:
				total += panel.items[slot].count
		return total
	var slot_of := func(panel: Control, label: String) -> int:
		for slot: int in panel.items:
			if panel.info(slot).name == label:
				return slot
		return -1
	# What the bank checks left behind does not matter: this works with what it adds.
	var had: int = count_of.call(bag, "Scrap steel")
	var money: int = count_of.call(bag, "Scrip")
	await _pause()
	conn.say("::item scrap_steel 7")
	if not await _until(func() -> bool: return count_of.call(bag, "Scrap steel") == had + 7):
		return "no scrap to sell"

	await _pause()
	conn.interact_npc(bel, 0, false)
	if not await _until(func() -> bool: return shop.visible):
		return "Bel did not open the shop"
	for i in 3:
		await get_tree().process_frame
	if shop.title() != "Bel's stall" or shop.shelf.columns() != 12:
		return "the shop is '%s', %d across" % [shop.title(), shop.shelf.columns()]
	if shop.money_text() != "You have %d" % money or shop.carried.items != bag.items:
		return "the shop shows '%s' and %s" % [shop.money_text(), shop.carried.items]
	if world.veils.inventory.notice() != "Inventory
Currently unavailable":
		return "the inventory window is not shaded at the shop"
	if not shop.shelf.is_visible_in_tree() or shop.carried.is_visible_in_tree() or not shop.trade_button.disabled:
		return "the shop does not open on Buy with nothing picked"
	var left: float = shop.title_label.global_position.x
	if shop.shelf.slot_rect(0).position.x + shop.shelf.GAP != left or shop.name_label.global_position.x != left:
		return "shop edges: title %s, slots %s, name %s" % [left, shop.shelf.slot_rect(0).position.x, shop.name_label.global_position.x]
	var size_buying: Vector2 = shop.size

	# Sell: a click only picks. Amounts stay within what is carried, and the totals follow.
	_press(world, shop.tab_button(1).get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	for i in 3:
		await get_tree().process_frame
	if shop.shelf.is_visible_in_tree() or shop.carried.columns() != 12 or shop.size != size_buying:
		return "the Sell tab: %d across, %s against %s" % [shop.carried.columns(), shop.size, size_buying]
	var scrap: Vector2 = shop.carried.slot_rect(slot_of.call(shop.carried, "Scrap steel")).get_center()
	world.hover_at(scrap)
	if world.hover_text() != "Scrap steel" or world.tooltip.note_text() != "2 each":
		return "over carried scrap it says '%s' / '%s'" % [world.hover_text(), world.tooltip.note_text()]
	var carried_scrap: int = count_of.call(shop.carried, "Scrap steel")
	_press(world, scrap, MOUSE_BUTTON_LEFT)
	await _pause()
	if count_of.call(shop.carried, "Scrap steel") != carried_scrap:
		return "a click sold without being asked"
	if shop.name_label.text != "Scrap steel" or shop.quantity != 1 or shop.total_text() != "Total 2" 			or shop.money_text() != "You have %d → %d" % [money, money + 2]:
		return "picked scrap: '%s' x%d '%s' '%s'" % [shop.name_label.text, shop.quantity, shop.total_text(), shop.money_text()]
	_press(world, shop.plus_button.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	_press(world, shop.plus_button.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	_press(world, shop.minus_button.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if shop.quantity != 2 or shop.total_text() != "Total 4":
		return "plus, plus, minus gave %d, '%s'" % [shop.quantity, shop.total_text()]
	_press(world, shop.max_button.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if shop.quantity != carried_scrap:
		return "Max picked %d of %d" % [shop.quantity, carried_scrap]
	_press(world, shop.trade_button.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if not await _until(func() -> bool: return count_of.call(shop.carried, "Scrap steel") == 0):
		return "Sell left %s" % [shop.carried.items]
	money += 2 * carried_scrap
	if not await _until(func() -> bool: return shop.money_text() == "You have %d" % money):
		return "after selling it reads '%s'" % shop.money_text()
	if shop.name_label.text == "Scrap steel" or not shop.trade_button.disabled:
		return "what was sold out is still picked"

	# What the shop will not buy is dim, says so on hover, cannot be picked and says nothing in chat.
	var coins: int = slot_of.call(shop.carried, "Scrip")
	if not shop.carried.is_dimmed(coins):
		return "Scrip is not dimmed in the shop"
	var said: int = world.messages.lines().size()
	var at_coins: Vector2 = shop.carried.slot_rect(coins).get_center()
	world.hover_at(at_coins)
	if world.tooltip.note_text() != "Bel won't buy this":
		return "over Scrip it says '%s'" % world.tooltip.note_text()
	_press(world, at_coins, MOUSE_BUTTON_LEFT)
	_press(world, at_coins, MOUSE_BUTTON_RIGHT)
	if world.menu.entry_texts() != ["Examine Scrip", "Cancel"]:
		return "Scrip's menu is %s" % [world.menu.entry_texts()]
	world.menu.close()
	await _pause()
	if shop.name_label.text == "Scrip" or world.messages.lines().size() != said:
		return "Scrip was picked, or something was said"

	# Buy.
	_press(world, shop.tab_button(0).get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	for i in 3:
		await get_tree().process_frame
	var hat: int = slot_of.call(shop.shelf, "Hard hat")
	var at: Vector2 = shop.shelf.slot_rect(hat).get_center()
	world.hover_at(at)
	if world.hover_text() != "Hard hat" or world.tooltip.note_text() != "14 each":
		return "over the shelf hat it says '%s' / '%s'" % [world.hover_text(), world.tooltip.note_text()]
	_press(world, at, MOUSE_BUTTON_RIGHT)
	var texts: Array = world.menu.entry_texts()
	var wanted := ["Buy 1", "Buy 5", "Buy 10", "Buy All", "Buy X…", "Examine"]
	wanted = wanted.map(func(verb: String) -> String: return verb + " Hard hat") + ["Cancel"]
	if texts != wanted:
		return "a shelf item's menu is %s" % [texts]
	world.menu.choose(4)
	await get_tree().process_frame
	if not shop.typing() or shop.name_label.text != "Hard hat":
		return "Buy X did not ask for a number"
	var yaw: float = world.rig.yaw
	_type(world, "99")
	var most: int = mini(3, money / 14)
	if shop.quantity != most:
		return "typing 99 picked %d, expected %d" % [shop.quantity, most]
	_key(world, KEY_ENTER)
	if shop.typing() or world.chat.active() or world.rig.yaw != yaw:
		return "typing an amount did more than that"
	if money < 14:
		return "not enough Scrip to test buying: %d" % money
	_press(world, shop.minus_button.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	_press(world, shop.minus_button.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	_press(world, shop.minus_button.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if shop.quantity != 1:
		return "minus went to %d" % shop.quantity
	var hats: int = count_of.call(shop.carried, "Hard hat")
	await _pause()
	_press(world, shop.trade_button.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if not await _until(func() -> bool: return count_of.call(shop.carried, "Hard hat") == hats + 1):
		return "the hat was not bought"
	if not await _until(func() -> bool: return shop.shelf.count_text(hat) == "2"):
		return "after buying the shelf says '%s'" % shop.shelf.count_text(hat)
	if shop.name_label.text != "Hard hat":
		return "the pick was lost after buying"

	# The shelf cannot be rearranged.
	await _pause()
	var before: Dictionary = shop.shelf.items.duplicate(true)
	_drag(world, shop.shelf.slot_rect(0).get_center(), shop.shelf.slot_rect(1).get_center())
	await _pause()
	if shop.shelf.items[0].item != before[0].item or shop.shelf.items[1].item != before[1].item:
		return "the shelf was rearranged"

	# It fits the smallest game window.
	get_tree().root.size = Vector2i(1024, 640)
	for i in 3:
		await get_tree().process_frame
	var screen := Rect2(Vector2.ZERO, world.get_viewport().get_visible_rect().size)
	if not screen.encloses(shop.get_global_rect()):
		return "at 1024 x 640 the shop is at %s" % [shop.get_global_rect()]
	get_tree().root.size = Vector2i(1920, 1080)

	_key(world, KEY_ESCAPE)
	await _pause()
	if shop.visible or world.settings.visible or world.veils.inventory.notice() != "":
		return "Esc did not just close the shop"
	conn.interact_npc(bel, 0, false)
	if not await _until(func() -> bool: return shop.visible):
		return "the shop did not open again"
	_press(world, shop.close_button.get_global_rect().get_center(), MOUSE_BUTTON_LEFT)
	if shop.visible or world.veils.inventory.notice() != "":
		return "the cross did not close it"
	await _pause()
	conn.interact_npc(bel, 0, false)
	if not await _until(func() -> bool: return shop.visible):
		return "the shop did not open a third time"
	await _stand_at(world, conn, Vector2i(17, 28))
	if shop.visible:
		return "walking off left the shop open"
	return ""

## Where on screen a click only walks: the street is full of people and things, and someone may stand on the first choice.
## The noodle stall (`client/life/people/poses.json`): a sitter's click box, name and bar sit over the stool, talking
## to one stands them up to face us and they sit again, a step or a blow ends a pose, and the cook still trades.
func _life(world: Node3D, conn: Node) -> Variant:
	await _stand_at(world, conn, Vector2i(34, 23))
	var find := func(key: String, tile: Vector2i) -> int:
		for id: int in world.npcs:
			if world.npcs[id].key == key and world.views.has(id) and _tile(conn.entity_position(id)) == tile:
				return id
		return -1
	if not await _until(func() -> bool: return find.call("npc.cross_diner", Vector2i(32, 26)) >= 0):
		return "nobody at the noodle stall"
	var id: int = find.call("npc.cross_diner", Vector2i(32, 26))
	var view: Node3D = world.views[id]
	if not await _until(func() -> bool: return view.posed() == "sit_eat"):
		return "the diner did not sit (pose '%s')" % view.posed()
	# The labels turn with the body, so they are only over the stool once it has turned to the counter.
	if not await _until(func() -> bool: return absf(angle_difference(view.rotation.y, view.facing())) < 0.02):
		return "the diner never finished turning to the counter"
	var stool := TileSpaceOf.to_world(Vector2(32.55, 26.18))
	var seated: AABB = view.bounds()
	var over := func(point: Vector3) -> bool: return Vector2(point.x - stool.x, point.z - stool.z).length() < 0.1
	if not over.call(seated.get_center()) or seated.size.y > 1.75:
		return "a sitter's click box is %s, the stool at %s" % [seated, stool]
	if not over.call(view.tag_point()) or view.tag_point().y - view.position.y > 2.0:
		return "a sitter's name hangs at %s, the stool at %s" % [view.tag_point(), stool]
	view.set_health(5, 10)
	var bar: Vector3 = view.position + view._bar.position.rotated(Vector3.UP, view.rotation.y)
	if view.health_bar() < 0.0 or not over.call(bar):
		return "a sitter's health bar is at %s, the stool at %s" % [bar, stool]
	view.set_health(10, 10)
	world.rig.distance = 9.0
	world.rig.set_angles(0.0, deg_to_rad(45.0))
	world.rig.snap_to(world.views[conn.own_id()].position)
	for i in 3:
		await get_tree().process_frame
	var at: Vector2 = world.rig.camera.unproject_position(seated.position + seated.size * Vector3(0.5, 0.6, 0.5))
	var first: Dictionary = world._entries_at(at)[0]
	if first.kind != "option" or first.target.get("id", -1) != id or first.target.options[first.option] != "Talk to":
		return "a click on the sitter means %s" % [first]
	await _press(world, at, MOUSE_BUTTON_LEFT)
	if not await _until(func() -> bool: return view.posed() == ""):
		return "talked to, the diner stayed sitting"
	var us: Vector3 = world.views[conn.own_id()].position
	var towards := atan2(us.x - view.position.x, us.z - view.position.z)
	if not await _until(func() -> bool: return absf(angle_difference(view.rotation.y, towards)) < 0.2):
		return "talked to, the diner looks %f, we are at %f" % [view.rotation.y, towards]
	if not await _until(func() -> bool: return view.posed() == "sit_eat"):
		return "the diner never sat down again"
	view.flinch()
	if view.posed() != "":
		return "a blow left the diner sitting"
	if not await _until(func() -> bool: return view.posed() == "sit_eat"):
		return "the diner did not sit again after the blow"
	world.set_process(false)  # or the next frame puts the diner back
	view.place(conn.entity_position(id) + Vector2(0.0, -1.0), 0.1)
	var walking: String = view.posed()
	world.set_process(true)
	if walking != "":
		return "a step left the pose '%s'" % walking

	var cook: int = find.call("npc.cross_noodle_cook", Vector2i(36, 27))
	if cook < 0:
		return "Pell is not at the pot"
	await _pause()
	conn.interact_npc(cook, world.npcs[cook].options.find("Trade"), false)
	if not await _until(func() -> bool: return world.shop.visible):
		return "Pell did not open the shop from where the pot is"
	await _stand_at(world, conn, Vector2i(32, 23))
	return ""

func _bare_ground(world: Node3D, own: int) -> Vector2:
	var at := Vector2.ZERO
	for away: float in [3.0, 2.0, 4.0]:
		for turn in 8:
			at = world.rig.camera.unproject_position(world.views[own].position + Vector3.LEFT.rotated(Vector3.UP, turn * PI / 4.0) * away)
			var targets: Array = world.targets_at(at).filter(func(t: Dictionary) -> bool: return not t.options.is_empty())
			var tile: Variant = world.tile_at_screen(at)
			if targets.is_empty() and tile != null and world.pointer_in_world(at) \
					and world._library.can_walk(TileSpaceOf.to_tile(world.views[own].position), tile, world.plane):
				return at
	return at

## Stand on a tile at once, with the dev command, so a check starts where it means to without a walk there. Walking
## itself is what `_walk_to` is for.
## Knocked out: the bag stays behind in a cache, which the minimap marks and a click empties again.
func _dying(world: Node3D, conn: Node) -> Variant:
	var bag: Control = world.slot_panels.inventory
	await _stand_at(world, conn, Vector2i(25, 17))
	var held: int = bag.items.size()
	if held == 0:
		return "nothing is carried to lose"
	await _pause()
	conn.say("::die")
	if not await _until(func() -> bool: return world.cache.there() and bag.items.is_empty()):
		return "dying left %d things carried; %s" % [bag.items.size(), world.messages.lines().slice(-3)]
	await get_tree().process_frame
	if not world.haul_timer.visible or not world.haul_timer.text.begins_with("Your things: 1"):
		return "the time left is not on screen: '%s'" % world.haul_timer.text
	if world.minimap.cache_point() != Vector2(25.5, 17.5):
		return "the cache is marked at %s" % [world.minimap.cache_point()]
	await _stand_at(world, conn, Vector2i(25, 19))
	var found: Array = world.cache.targets()
	if found.size() != 1 or not world.cache.note().contains("left: "):
		return "the cache offers %s, noted %s" % [found, world.cache.note()]
	world.perform({"kind": "option", "option": 0, "target": found[0]})
	if not await _until(func() -> bool: return not world.cache.there()):
		return "recovering left the cache; %s" % [world.messages.lines().slice(-3)]
	if not await _until(func() -> bool: return bag.items.size() == held):
		return "%d of %d things came back" % [bag.items.size(), held]
	return ""

## A jump the server announces: the place is built and the player dissolves while the notice runs, the move is made on
## its tick, and the player comes back out; walking in the meantime calls it off.
func _jumping(world: Node3D, conn: Node) -> Variant:
	await _stand_at(world, conn, Vector2i(32, 32))
	var own: int = conn.own_id()
	var from: Vector2 = conn.entity_position(own)
	await _pause()
	conn.say("::jump cokeworks in=8")
	if not await _until(func() -> bool: return world.departure.active()):
		return "the departure did not start; %s" % [world.messages.lines().slice(-2)]
	if world.departure.gone() > 0.9:
		return "the player was gone at once"
	if not await _until(func() -> bool: return world.departure.gone() > 0.4):
		return "the player never began to dissolve"
	var faded := 0
	var overlaid := 0
	for part: GeometryInstance3D in world.views[own].find_children("*", "GeometryInstance3D", true, false):
		if part.transparency > 0.0:
			faded += 1
		if part.material_overlay == world.departure._overlay:
			overlaid += 1
	if faded == 0 or overlaid == 0:
		return "dissolving: %d parts faded, %d with the scan lines" % [faded, overlaid]
	if not await _until(func() -> bool: return Vector2(conn.entity_position(own)).distance_to(from) > 50.0):
		return "the jump was never made"
	if not await _until(func() -> bool: return not world.departure.active()):
		return "the departure did not end"
	for part: GeometryInstance3D in world.views[own].find_children("*", "MeshInstance3D", true, false):
		if part.transparency != 0.0 or part.material_overlay == world.departure._overlay:
			return "the player is left faded after arriving"
	await _stand_at(world, conn, Vector2i(32, 32))
	await _pause()
	conn.say("::jump cokeworks in=60")
	if not await _until(func() -> bool: return world.departure.active()):
		return "the second departure did not start"
	await _pause()
	conn.walk_to(34, 32, false)
	if not await _until(func() -> bool: return not world.departure.active()):
		return "walking did not call the departure off"
	if world.map.prepared_left() != 0:
		return "a jump called off left %d squares to build" % world.map.prepared_left()
	return ""

## The core door in the Dead Tower lets you into a shaft of your own, where the boss stands, and out again. It is not there from outside.
func _instance(world: Node3D, conn: Node) -> Variant:
	await _pause()
	conn.say("::god")
	await _pause()
	conn.say("::tele 22 150 -1")
	var own: int = conn.own_id()
	if not await _until(func() -> bool: return conn.entity_position(own) == Vector2(22, 150)):
		return "never stood at the core door"
	var door: int = world._library.id_of("object.tower_core_door")
	var boss := func() -> bool:
		return world.npcs.values().any(func(n: Dictionary) -> bool: return n.name == "Superintendent")
	await _pause()
	if boss.call():
		return "the Superintendent is seen from outside"
	conn.interact_object(door, 18, 152, 0, true)
	if not await _until(func() -> bool: return conn.entity_position(own).y >= 153.0):
		return "the door did not open; %s" % [world.messages.lines().slice(-2)]
	if not await _until(boss):
		return "nobody is in the shaft"
	# With the core door at our back, the camera stays on our side of it.
	world.rig.set_angles(0.0, deg_to_rad(20.0))
	if world.rig.camera.global_position.z > -153.0:
		return "the camera is behind the core door, at %s" % world.rig.camera.global_position
	await _pause()
	conn.interact_object(door, 18, 152, 0, true)
	if not await _until(func() -> bool: return conn.entity_position(own).y < 152.0 and not boss.call()):
		return "the door did not let us out; %s" % [world.messages.lines().slice(-2)]
	await _pause()
	conn.say("::god")
	await _pause()
	conn.say("::tele 32 32 0")
	await _until(func() -> bool: return conn.entity_position(own) == Vector2(32, 32))
	return ""

## The Dead Tower's windows light with a var, on the tower itself and on the one the horizon draws from afar.
func _skyline(world: Node3D, conn: Node) -> Variant:
	await _stand_at(world, conn, Vector2i(32, 32))
	if not await _until(func() -> bool: return world.map.settled()):
		return "the map never settled"
	for lit: int in [0, 1, 6, 0]:
		conn.say("::var footing_band %d" % lit)
		if not await _until(func() -> bool: return _tower_lights(world) == [lit, lit, 6]):
			return "at %d the near and far towers show %s (lit near, lit far, of)" % [lit, _tower_lights(world)]
	return ""

## The animals: there in the open, gone when switched off, in the studio and below ground, still under reduced motion,
## and never through a wall on the wing.
## A tower as wide as the City's spire is lowered when its walls hide the walker or fill the picture beside them, and
## stands when only the empty corner of its box is in between. The ground is never lowered.
func _cutaway(world: Node3D, _conn: Node) -> Variant:
	var cut := preload("res://scripts/whole_cutaway.gd").new()
	var set_up := Node3D.new()
	world.add_child(set_up)
	var round_tower := CylinderMesh.new()
	round_tower.top_radius = 51.0
	round_tower.bottom_radius = 51.0
	round_tower.height = 500.0
	var ground := BoxMesh.new()
	ground.size = Vector3(300.0, 6.0, 300.0)
	for shape: PrimitiveMesh in [round_tower, ground]:
		var holder := Node3D.new()
		var part := MeshInstance3D.new()
		shape.material = StandardMaterial3D.new()
		part.mesh = shape
		part.position.y = shape.get_aabb().size.y / 2.0
		holder.add_child(part)
		set_up.add_child(holder)
		cut.dress(holder, Rect2(-200.0, -200.0, 400.0, 400.0))
	var wrong := ""
	if cut._objects.size() != 1:
		wrong = "%d things can be lowered, not only the tower" % cut._objects.size()
	else:
		var inside := Vector3(0.0, 100.0, 0.0)
		cut.lower(1.0, Vector3(0.0, 15.0, -40.0), Vector3(0.0, 1.2, -55.0), true)
		if not cut.lowered_at(inside):
			wrong = "a wide tower hides the walker and stands"
		cut.lower(1.0, Vector3(80.0, 15.0, 0.0), Vector3(95.0, 1.2, 0.0), true)
		cut.lower(1.0, Vector3(0.0, 5.0, -48.0), Vector3(0.0, 1.2, -60.0), true)
		if not cut.lowered_at(inside):
			wrong = "a low camera inside the tower leaves it standing"
		cut.lower(1.0, Vector3(45.0, 15.0, -33.0), Vector3(45.0, 1.2, -48.0), true)
		if cut.lowered_at(inside):
			wrong = "the empty corner of a tower's box lowers it"
	cut.undress()

	# A row of shop fronts in one mesh each: opened while one is in the sight line, never lowered.
	var row := Node3D.new()
	set_up.add_child(row)
	var fronts: Array[MeshInstance3D] = []
	for x: float in [0.0, 60.0]:
		var front := MeshInstance3D.new()
		var box := BoxMesh.new()
		box.size = Vector3(13.0, 4.0, 5.0)
		box.material = StandardMaterial3D.new()
		front.mesh = box
		front.position = Vector3(x, 2.0, 0.0)
		row.add_child(front)
		fronts.append(front)
	cut.dress_holed(row)
	var opened := func() -> bool: return fronts[0].get_surface_override_material(0) != null
	cut.lower(1.0, Vector3(0.0, 5.0, 8.0), Vector3(0.0, 1.2, -5.0), true)
	if not opened.call() or cut.lowered_at(Vector3(0.0, 3.0, 0.0)):
		wrong = "a shop front in front of the walker is not opened, or is lowered"
	cut.lower(1.0, Vector3(30.0, 5.0, 8.0), Vector3(30.0, 1.2, -5.0), true)
	if opened.call():
		wrong = "the street between two shops opens them"
	cut.undress()

	# A long front fades when the walker stands behind its very end; a square thing's eaves do not count.
	var map: Node3D = preload("res://scripts/map_view.gd").new()
	var stood: Array[MeshInstance3D] = []
	for size: Vector3 in [Vector3(16.0, 5.0, 4.0), Vector3(8.0, 5.0, 8.0)]:
		var holder := Node3D.new()
		var part := MeshInstance3D.new()
		var box := BoxMesh.new()
		box.size = size
		part.mesh = box
		holder.add_child(part)
		holder.position = Vector3(200.0 * stood.size(), 2.5, 0.0)
		holder.set_meta("tall", AABB(-size / 2.0, size))
		set_up.add_child(holder)
		map._tall.append(holder)
		stood.append(part)
	map._tall_wait = 100.0
	var behind := [Vector3(-7.5, 1.2, -5.0), Vector3(196.5, 1.2, -6.0)]
	map.step_aside(1.0, Vector3(-7.5, 3.0, 8.0), [behind[0]], true)
	if not is_equal_approx(stood[0].transparency, 1.0):
		wrong = "the end of a long front hides the walker and stays"
	map.step_aside(1.0, Vector3(196.5, 3.0, 8.0), [behind[1]], true)
	if stood[1].transparency != 0.0:
		wrong = "the eaves of a square thing fade it"
	map.free()
	set_up.queue_free()
	return wrong

func _wildlife(world: Node3D, conn: Node) -> Variant:
	await _stand_at(world, conn, Vector2i(92, 31))
	if not await _until(func() -> bool: return world.map.settled()):
		return "the map never settled"
	var life: Node3D = world.get_node("Wildlife")
	var was: int = world.quality.values.get("life", 2)
	var animals := [0, 0, 0]
	for level: int in [0, 1, 2]:
		world.quality.values.life = level
		life._process(0.016)
		animals[level] = life.population() if life.visible else 0
	if animals[0] != 0 or animals[1] == 0 or animals[1] > animals[2]:
		return "Off, Some and All show %s animals" % [animals]
	world._studio = true
	life._process(0.016)
	var in_studio := life.visible
	world._studio = false
	var plane: int = world.plane
	world.plane = -1
	life._process(0.016)
	var below := life.visible
	world.plane = plane
	if in_studio or below:
		return "shown in the studio (%s) or below ground (%s)" % [in_studio, below]
	Accessibility.reduced_motion = true
	life._until_glints = 0.0
	life._process(0.016)
	var lights: int = life.lights()
	Accessibility.reduced_motion = false
	if lights != 0:
		return "%d moths and fireflies under reduced motion" % lights
	# Walk up to the flock and let them go up, round and down again.
	await _stand_at(world, conn, Vector2i(94, 31))
	life._stats = true
	life._clips = 0
	var flew := false
	for i in 400:
		life._process(0.05)
		flew = flew or life.flying() > 0
	life._stats = false
	world.quality.values.life = was
	if not flew:
		return "no bird took off when walked at"
	if life._clips > 0:
		return "birds were inside walls for %d frames" % life._clips
	return ""

func _tower_lights(world: Node3D) -> Array:
	var near := 0
	for holder: Node in world.map.find_children("*", "Node3D", true, false):
		if holder.has_meta("when") and holder.get_meta("when").var == "var.footing_band" and holder.visible:
			near += 1
	var far: int = world._horizon._lit.filter(func(lit: Array) -> bool: return lit[0].visible).size()
	return [near, far, world._horizon._lit.size()]

## With click-through on, the lines of the Messages window take no mouse while nobody is chatting: the GUI finds nothing
## under the pointer there and the world does. The title bar and the box to type in stay solid.
func _click_through(world: Node3D, _conn: Node) -> Variant:
	var windows: Control = world.windows
	windows.reset()
	var rect: Rect2 = windows.window_rect("messages")
	var lines: Rect2 = world.chat.well.get_global_rect()
	var spots := {"lines": lines.get_center(), "input": world.chat.input.get_global_rect().get_center(),
		"send": world.chat.send_button.get_global_rect().get_center(), "title": rect.position + Vector2(40.0, 10.0)}
	var hover := func(spot: Vector2) -> Control:
		var motion := InputEventMouseMotion.new()
		motion.position = spot
		motion.global_position = spot
		world.get_viewport().push_input(motion)
		await get_tree().process_frame
		await get_tree().process_frame
		return world.get_viewport().gui_get_hovered_control()
	for name: String in spots:
		if world.pointer_in_world(spots[name]):
			return "the %s was open to the world before click-through" % name
	var solid: Control = await hover.call(spots.lines)
	if solid == null:
		return "the lines did not take the pointer before click-through"
	world.options.click_through_box().button_pressed = true
	await get_tree().process_frame
	if not world.pointer_in_world(spots.lines):
		return "click-through left the pointer on the lines"
	var open: Control = await hover.call(spots.lines)
	if open != null and lines.encloses(open.get_global_rect()):
		return "the GUI still finds %s under the lines" % open
	for name: String in ["input", "send", "title"]:
		if world.pointer_in_world(spots[name]):
			return "click-through freed the %s" % name
		if await hover.call(spots[name]) == null:
			return "the %s no longer takes the pointer under click-through" % name
	world.options.click_through_box().button_pressed = false
	await get_tree().process_frame
	if world.pointer_in_world(spots.lines):
		return "turning click-through off left the lines see-through"
	return ""

## The bar fills from the book, a drag rearranges it and is saved, and a press is answered.
func _abilities(world: Node3D, conn: Node) -> Variant:
	var windows: Control = world.windows
	var bar: Control = world.ability_bar
	windows.reset()
	windows.show_window("abilities")
	for i in 3:
		await get_tree().process_frame
	if world.abilities.list.size() != 13 or bar.slots[0] != "ability.haymaker" or bar.slots[10] != "ability.double_tap" or bar.slots[11] != "ability.pin":
		return "the bar starts with %s" % [bar.slots]
	if not get_viewport().get_visible_rect().encloses(windows.window_rect("bar")):
		return "the ability bar is at %s" % windows.window_rect("bar")
	world.ability_book.show_ability("ability.brace")
	await get_tree().process_frame
	_drag(world, world.ability_book.cell_rect("ability.brace").get_center(), bar.cell_rect(11).get_center())
	await get_tree().process_frame
	if bar.slots[11] != "ability.brace" or windows.bar_slots() != bar.slots:
		return "dragging Brace to the last slot gave %s, saved %s" % [bar.slots, windows.bar_slots()]
	if world.last_layout_sent != windows.serialize():
		return "the bar's arrangement was not sent"
	await _stand_at(world, conn, Vector2i(25, 17))
	await _pause()
	_key(world, KEY_1)  # Haymaker, with nothing to hit
	if not await _until(func() -> bool: return world.notices.texts().has("You are not fighting anything.")):
		return "an ability with no target was not refused: %s" % [world.notices.texts()]
	await _pause()
	conn.say("::setlevel defence 5")
	if not await _until(func() -> bool: return not world.abilities.locked(world.abilities.by_key("ability.brace"))):
		return "level 5 does not open Brace"
	await _pause()
	_key(world, KEY_EQUAL)
	var me: Node3D = world.views[conn.own_id()]
	if not await _until(func() -> bool: return world.abilities.adrenaline == 10):
		return "Brace gave %d adrenaline; %s" % [world.abilities.adrenaline, world.notices.texts()]
	if not bar.vitals_text().contains(" 10%"):
		return "the vitals read '%s'" % bar.vitals_text()
	if not await _until(func() -> bool: return me.effects_text() == "Braced"):
		return "bracing shows '%s'" % me.effects_text()
	var id: int = world.abilities.by_key("ability.brace").id
	# The server says so in a message of its own, which may come after the effect.
	if not await _until(func() -> bool: return world.abilities.wait(id).x > 3.0 and world.abilities.queued == 0):
		return "after Brace: wait %s, waiting %d" % [world.abilities.wait(id), world.abilities.queued]
	windows.reset()
	if bar.slots[11] != "ability.brace" or windows.bar_slots() != bar.slots:
		return "resetting the layout lost the bar"
	return ""

## A dog starts a fight by the forest edge, in sight of a Yard Guard, and the guard ends it.
func _guarded(world: Node3D, conn: Node) -> Variant:
	await _stand_at(world, conn, Vector2i(58, 50))
	# A dog made beside us, since the wild one wanders over only when it likes. A made one does not come back.
	var before: Array = world.npcs.keys()
	conn.say("::spawn feral_dog")
	var made := func() -> Array:
		return world.npcs.keys().filter(func(id: int) -> bool: return not id in before and world.npcs[id].name == "Feral dog" \
				and world.views.has(id) and world.views[id].position.distance_to(world.views[conn.own_id()].position) < 2.5)
	if not await _until(func() -> bool: return not made.call().is_empty()):
		return "no dog was made"
	var dog: int = made.call()[0]
	var bitten := false
	var guarded := false
	var deadline := Time.get_ticks_msec() + 3 * TIMEOUT_MS
	while Time.get_ticks_msec() < deadline:
		for id: int in world.npcs:
			if not world.views.has(id):
				continue
			# A view keeps its last strike, so only one under way says who is fighting now.
			var strike: Tween = world.views[id]._strike
			if strike == null or not strike.is_running():
				continue
			guarded = guarded or world.npcs[id].name == "Yard Guard"
			bitten = bitten or id == dog
		if bitten and guarded and not world.views.has(dog):
			return ""
		await get_tree().process_frame
	return "dog bit %s, guard struck %s, dog still there %s" % [bitten, guarded, world.views.has(dog)]

## A gun and nails, a dog at range: a nail is drawn flying, the pile goes down, and the bar knows what is held.
func _dodging(world: Node3D, conn: Node) -> Variant:
	var problem: Variant = ""
	# Our own blows can fell it before it has shown all it does; then another is sent for.
	for go in 3:
		problem = await _swept(world, conn)
		if not (problem is String and problem.begins_with(FELLED)):
			return problem
	return problem

func _swept(world: Node3D, conn: Node) -> Variant:
	await _stand_at(world, conn, Vector2i(48, 50))
	conn.say("::spawn floor_sweeper")
	var made := func() -> Array:
		return world.npcs.keys().filter(func(id: int) -> bool: return world.npcs[id].name == "Floor sweeper" and world.views.has(id))
	if not await _until(func() -> bool: return not made.call().is_empty()):
		return "no sweeper was made"
	var sweeper: int = made.call()[0]
	await _pause()
	conn.interact_npc(sweeper, 0, false)
	var deadline := Time.get_ticks_msec() + 4 * TIMEOUT_MS
	while Time.get_ticks_msec() < deadline:
		if not world.views.has(sweeper):
			return FELLED + "its third swing"
		if world.views[sweeper].winding_up():
			if not await _until(func() -> bool: return not world.views.has(sweeper) or not world.views[sweeper].winding_up()):
				return "the mark stayed"
			return await _parrying(world, conn, sweeper)
		await get_tree().process_frame
	return "no wind-up was seen"

## C in the last of an aimed blow's tell turns it, and the one who swung reels.
func _parrying(world: Node3D, _conn: Node, foe: int) -> Variant:
	var tried: Array[String] = []  # each press: how long before the blow, and how long the frame was
	var deadline := Time.get_ticks_msec() + 4 * TIMEOUT_MS
	while Time.get_ticks_msec() < deadline:
		if not world.views.has(foe):
			return FELLED + "a parry"
		var left: float = world.views[foe].lands_in()
		if left > 0.0 and left < 0.3 and world.parry_left == 0.0:
			tried.append("%.2f s ahead in a %.0f ms frame" % [left, 1000.0 * get_process_delta_time()])
			_key(world, KEY_C)
			if world.parry_left <= 0.0:
				return "C did not parry"
			if await _until(func() -> bool: return not world.views.has(foe) or world.views[foe].effects().has("Open")):
				if world.fight_sound.played.get("parry", 0) < 1 or world.fight_sound.played.get("tell", 0) < 1:
					return "a parry made no sound: %s" % world.fight_sound.played
				return ""
		await get_tree().process_frame
	return "no parry turned a blow: tried %s, foe at %s, we at %s with %s, log %s" % [tried, world.views[foe].position,
		world.views[_conn.own_id()].position, world.views[_conn.own_id()].effects(), world.messages.lines().slice(-4)]

func _shooting(world: Node3D, conn: Node) -> Variant:
	var bag: Control = world.slot_panels.inventory
	var gear: Control = world.slot_panels.equipment
	var slot_of := func(wanted: String) -> int:
		for slot: int in bag.items:
			if bag.info(slot).name == wanted:
				return slot
		return -1
	await _stand_at(world, conn, Vector2i(56, 53))
	conn.say("::item nail_gun")
	await _pause()
	conn.say("::item nails 100")
	if not await _until(func() -> bool: return slot_of.call("Nail gun") >= 0 and slot_of.call("Nails") >= 0):
		return "no gun and nails to be had: %s" % [bag.items]
	await _pause()
	conn.equip(slot_of.call("Nail gun"))
	await _pause()
	conn.equip(slot_of.call("Nails"))
	var ammo: int = gear.items.size()
	if not await _until(func() -> bool: return gear.items.size() >= ammo + 1 and world.abilities.gun and slot_of.call("Nails") < 0):
		return "the gun and nails would not go on: %s" % [gear.items]
	var abilities: RefCounted = world.abilities
	if not abilities.suits(abilities.by_key("ability.double_tap")) or abilities.suits(abilities.by_key("ability.haymaker")):
		return "with a gun the bar still offers blows"
	var dog := [-1]
	if not await _until(func() -> bool:
			for id: int in world.npcs:
				if world.npcs[id].name == "Feral dog" and world.views.has(id):
					dog[0] = id
			return dog[0] >= 0):
		return "no dog to shoot at"
	var me: Node3D = world.views[conn.own_id()]
	await _pause()
	conn.interact_npc(dog[0], 0, false)
	var nails_left := func() -> int:
		for slot: int in gear.items:
			if gear.info(slot).name == "Nails":
				return gear.items[slot].count
		return 0
	if not await _until(func() -> bool: return me.shots_shown > 0 and nails_left.call() < 100):
		return "no shot: %d drawn, %d nails, %s" % [me.shots_shown, nails_left.call(), world.notices.texts()]
	# What we shoot at is the target, with its name and level.
	if not await _until(func() -> bool: return world.combat_hud.target_text().begins_with("Feral dog (level-")):
		return "the dog we shot at is not in the target box: '%s'" % world.combat_hud.target_text()
	return ""

func _stand_at(world: Node3D, conn: Node, tile: Vector2i) -> void:
	await _pause()
	conn.say("::tele %d %d" % [tile.x, tile.y])
	await _until(func() -> bool: return conn.entity_position(conn.own_id()) == Vector2(tile))
	for i in 3:
		await get_tree().process_frame

func _walk_to(world: Node3D, conn: Node, tile: Vector2i) -> void:
	await _pause()
	conn.walk_to(tile.x, tile.y, false)
	# Standing still on it, not merely gliding in, so that the camera has stopped too.
	await _until(func() -> bool: return conn.entity_position(conn.own_id()) == Vector2(tile))
	for i in 3:
		await get_tree().process_frame

func _drag(world: Node3D, from: Vector2, to: Vector2) -> void:
	var down := InputEventMouseButton.new()
	down.button_index = MOUSE_BUTTON_LEFT
	down.pressed = true
	down.position = from
	down.global_position = from
	world.get_viewport().push_input(down, true)
	for step in [0.5, 1.0]:
		var move := InputEventMouseMotion.new()
		move.position = from.lerp(to, step)
		move.global_position = move.position
		move.relative = (to - from) * 0.5  # Godot's own drags start on how far the mouse has moved
		move.button_mask = MOUSE_BUTTON_MASK_LEFT
		world.get_viewport().push_input(move, true)
	var up := InputEventMouseButton.new()
	up.button_index = MOUSE_BUTTON_LEFT
	up.pressed = false
	up.position = to
	up.global_position = to
	world.get_viewport().push_input(up, true)

## Longer than the server asks between two messages.
func _pause() -> void:
	await get_tree().create_timer(0.35).timeout

func _type(world: Node3D, text: String) -> void:
	for letter in text:
		for pressed: bool in [true, false]:
			var event := InputEventKey.new()
			event.keycode = OS.find_keycode_from_string(letter.to_upper()) if letter != " " else KEY_SPACE
			event.unicode = letter.unicode_at(0) if pressed else 0
			event.pressed = pressed
			world.get_viewport().push_input(event, true)

func _key(world: Node3D, code: Key) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventKey.new()
		event.keycode = code
		event.pressed = pressed
		world.get_viewport().push_input(event, true)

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

func _until(cond: Callable, patience := TIMEOUT_MS) -> bool:
	var deadline := Time.get_ticks_msec() + patience
	while Time.get_ticks_msec() < deadline:
		if cond.call():
			return true
		await get_tree().process_frame
	return false

func _fail(reason: String) -> void:
	print("WORLD_FAIL:", reason)
	get_tree().quit(1)
