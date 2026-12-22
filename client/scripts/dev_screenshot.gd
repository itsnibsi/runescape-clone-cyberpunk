extends Node

const TileSpaceOf := preload("res://scripts/tile_space.gd")
## Dev tool, not a test: `godot --path client -- --screenshot=<file.png> --server=<path>` (windowed, not headless).
## Joins a second player who walks nearby, clicks a destination for the first, and saves what the camera sees.
## `--say="::var crossing 2"` runs a dev command first. `--at=x,y[,level]` first puts the player on that tile (the `::tele` dev command). `--speech` talks to Mara and waits for the answer;
## `--select=<name>` chooses that thing's first option just before the picture; `--walk=x,y` sets off just before it, `--run` turns running on first.
## `--edit` shows the interface being edited, `--lock` the interface locked, `--esc` the `Esc` screen, `--settings` the Settings window on its Developer
## page, `--show=grid,path,...` switches debug overlays on. `--chat` has both players talk and leaves
## a long line typed in the box. `--items` fills part of the inventory and drops a few things.
## `--freight` has the driverless freight going past on the Line.
## `--make` (with `--at=` beside the workbench) takes some salvage to it and shows the make window.
## `--journal` shows the quest journal. `--map` opens the world map. `--commands` opens the help window. `--dev` opens the dev view in full. `--talk` shows Mara's first choices, `--line` their first line.
## `--gear` puts on one of everything wearable and shows the Equipment window.
## `--implant` (with `--at=` beside Dr. Lask) buys the brace, uses Clamp and shows the Implants tab.
## `--shop` (with `--at=` near a stall) sells the nearest keeper a few things and shows the shop; `--sell` too shows its Sell tab.
## `--bank` (with `--at=` beside the ticket window) banks a few things and shows the bank on its equipment tab.
## `--skills` (with `--at=` beside a fishing spot) sets a few levels, fishes and shows the Skills window.
## With `--menu` or `--hover` it opens Mara's right-click menu, or hovers them, instead of clicking.
## `--cmd="::spawn feral_dog;::hit hit 7"` sends commands like `--say=`, but after `--at=` (`;` between them).
## `--at=` also takes a name: a built-in place or a `::mark` bookmark. `--cam=yaw,pitch,zoom` (same as `--view=`) places the camera.
## `--wait=<seconds>` settles that much longer before the picture. `--seed=<n>` seeds the world's randomness (the server's `JIG_SEED`).
## `--tour=<file>` photographs a list of places instead (`dev_tour.gd`, `studio look`).
## `--costs` also prints what each part of the picture costs there (`dev_costs.gd`).
## `--no-ui` hides the whole interface; `--only=<window,...>` puts away every window but those (`inventory`, `skills`...).
## Saving only part of the picture (far fewer pixels to look at): `--crop=x,y,w,h` is that rectangle of the screen;
## `--around=self`, `--around=npc/feral_dog` (the nearest), `--around=ui/<window>` or `--around=<tileX>,<tileY>` is a box
## around that, grown by `--pad=<px>` (default 80) and never smaller than `--min=<w>x<h>` (default 320x240).

func run(args: PackedStringArray) -> void:
	var out_path := ""
	for a in args:
		if a.begins_with("--screenshot="):
			out_path = a.substr("--screenshot=".length())
	for a in args:
		if a.begins_with("--seed="):
			OS.set_environment("JIG_SEED", a.substr("--seed=".length()))
	var world: Node3D = load("res://scripts/world_view.gd").new()
	world.db_path = ":memory:"
	world.player_name = "Screenshot"
	add_child(world)
	var conn: Node = world.conn
	while conn.own_id() < 0 or not world.views.has(conn.own_id()):
		await get_tree().process_frame
	for a in args:
		if a.begins_with("--tour="):
			var only := PackedStringArray()
			for b in args:
				if b.begins_with("--stops="):
					only = b.trim_prefix("--stops=").split(",")
			var tour := preload("res://scripts/dev_tour.gd")
			await tour.run(world, out_path, tour.stops(a.trim_prefix("--tour="), only))
			conn.shutdown()
			get_tree().quit(0)
			return
	# `--view=yaw,pitch,distance` (degrees, degrees, metres) overrides the default camera.
	for a in args:
		if a.begins_with("--view=") or a.begins_with("--cam="):
			var v := a.substr(a.find("=") + 1).split_floats(",")
			world.rig.distance = v[2]
			world.rig.set_angles(deg_to_rad(v[0]), deg_to_rad(v[1]))
	# `--say=` sends a chat line first, as often as given: dev commands that set the scene up.
	for a in args:
		if a.begins_with("--say="):
			conn.say(a.substr("--say=".length()))
			await get_tree().create_timer(0.5).timeout
	for a in args:
		if a.begins_with("--at=") and not _is_tile_spec(a.substr("--at=".length())):
			# A place by name (`--at=arena`): the server knows where; wait until we have moved.
			var from_here: Vector2 = conn.entity_position(conn.own_id())
			conn.say("::tele " + a.substr("--at=".length()))
			var give_up := Time.get_ticks_msec() + 30000
			while Time.get_ticks_msec() < give_up and Vector2(conn.entity_position(conn.own_id())).distance_to(from_here) < 3.0:
				await get_tree().process_frame
			await get_tree().create_timer(0.6).timeout
			world.rig.snap_to(world.views[conn.own_id()].position)
		elif a.begins_with("--at="):
			var to := a.substr("--at=".length()).split_floats(",")
			conn.say("::tele %d %d %d" % [int(to[0]), int(to[1]), int(to[2]) if to.size() > 2 else 0])
			var give_up := Time.get_ticks_msec() + 6000
			while Time.get_ticks_msec() < give_up and Vector2(conn.entity_position(conn.own_id())).floor() != Vector2(to[0], to[1]):
				await get_tree().process_frame
			# A picture of the wrong place is worse than none.
			if Vector2(conn.entity_position(conn.own_id())).floor() != Vector2(to[0], to[1]):
				print("SMOKE_FAIL:nobody can stand at %s; pick a free tile" % [to])
				get_tree().quit(1)
				return
			world.rig.snap_to(world.views[conn.own_id()].position)
	# `--cmd="::spawn feral_dog;::tele arena"` sends chat commands in order, after any `--at=` (`;` between them).
	for a in args:
		if a.begins_with("--cmd="):
			for command in a.substr("--cmd=".length()).split(";"):
				if command.strip_edges().begins_with("::view "):  # the client's own command
					world._say(command.strip_edges())
					continue
				conn.say(command.strip_edges())
				await get_tree().create_timer(0.5).timeout
	var peer: Node = ClassDB.instantiate("GameConnection")
	add_child(peer)
	peer.connect_to("127.0.0.1", conn.server_port(), "Neighbour")
	while peer.own_id() < 0:
		peer.poll_events()
		await get_tree().process_frame
	var here: Vector2 = conn.entity_position(conn.own_id())
	peer.walk_to(floori(here.x) + 5, floori(here.y) - 3, false)
	var size: Vector2 = world.get_viewport().get_visible_rect().size
	var on_mara := "--menu" in args or "--hover" in args
	if not on_mara and not Array(args).any(func(a: String) -> bool: return a.begins_with("--at=")):
		world.click_at(Vector2(size.x * 0.62, size.y * 0.30))
	var until := Time.get_ticks_msec() + 1800
	while Time.get_ticks_msec() < until:
		peer.poll_events()
		await get_tree().process_frame
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	for i in 30:
		await get_tree().process_frame
	var started := Time.get_ticks_usec()
	for i in 200:
		await get_tree().process_frame
	print("FRAME:%.2f ms average" % ((Time.get_ticks_usec() - started) / 200000.0))
	if "--costs" in args:
		preload("res://scripts/dev_costs.gd").parts(world)
		await preload("res://scripts/dev_costs.gd").run(world)
	var middle: Vector2 = size / 2.0
	var picking := Time.get_ticks_usec()
	for i in 200:
		world.hover_at(middle)
	print("HOVER:%.2f ms per frame, %d named objects" % [(Time.get_ticks_usec() - picking) / 200000.0, world.map.targets().size()])
	if "--freight" in args:
		var train: Node3D = load("res://scripts/freight.gd").new()
		world.trams.add_child(train)
		train.pass_by(TileSpaceOf.to_tile(world.views[conn.own_id()].position).x - 70.0, 46.0, 1.0, 140.0)
		train._process(10.0)
	if "--speech" in args:
		for id: int in world.npcs:
			if world.npcs[id].name == "Mara":
				conn.interact_npc(id, 0, false)
		var give_up := Time.get_ticks_msec() + 90000
		while Time.get_ticks_msec() < give_up 				and not world.views.values().any(func(v: Node3D) -> bool: return not v.speech().is_empty()):
			await get_tree().process_frame
	for a in args:
		if a.begins_with("--select="):
			var wanted := a.substr("--select=".length())
			var all: Array = world.map.targets()
			for id: int in world.npcs:
				all.append({"kind": "npc", "name": world.npcs[id].name, "id": id})
			for target: Dictionary in all:
				if target.name == wanted:
					world.perform({"kind": "option", "option": 0, "target": target})
					break
			await get_tree().process_frame
			await get_tree().process_frame
	if "--talk" in args or "--line" in args:
		for id: int in world.npcs:
			if world.npcs[id].name == "Mara":
				conn.interact_npc(id, 0, false)
		var give_up := Time.get_ticks_msec() + 20000
		while Time.get_ticks_msec() < give_up and not world.dialogue.visible:
			await get_tree().process_frame
		if "--talk" in args:
			world.dialogue.key(KEY_SPACE)
		await get_tree().create_timer(0.8).timeout
	if "--skills" in args:
		for command in ["::setlevel salvaging 7", "::setlevel fishing 4", "::item hand_line"]:
			conn.say(command)
			await get_tree().create_timer(0.35).timeout
		world.windows.show_window("skills")
		var nearest := -1
		var from: Vector3 = world.views[conn.own_id()].position
		for id: int in world.npcs:
			if world.npcs[id].name == "Fishing spot" and (nearest < 0 
					or world.views[id].position.distance_to(from) < world.views[nearest].position.distance_to(from)):
				nearest = id
		var spot: Dictionary = world.npcs[nearest]
		world.perform({"kind": "option", "option": 0, "target": {"kind": "npc", "name": spot.name,
			"examine": spot.examine, "options": spot.options, "level": 0, "id": nearest,
			"node": world.views[nearest], "bounds": world.views[nearest].bounds()}})
		# Until something is caught, so that the XP drop is in the picture.
		var give_up := Time.get_ticks_msec() + 40000
		while Time.get_ticks_msec() < give_up and world.xp_drops.texts().is_empty():
			await get_tree().process_frame
		await get_tree().create_timer(0.5).timeout
	if "--gear" in args:
		for name: String in ["pipe_wrench", "hard_hat", "bin_lid", "canvas_pack", "work_gloves"]:
			conn.say("::item " + name)
			await get_tree().create_timer(0.35).timeout
		for slot in 5:
			conn.equip(slot)
			await get_tree().create_timer(0.2).timeout
		world.windows.show_window("equipment")
	if "--implant" in args:
		conn.say("::item scrip 400")
		await get_tree().create_timer(0.5).timeout
		for id: int in world.npcs:
			if world.npcs[id].name == "Dr. Lask":
				conn.interact_npc(id, 0, false)
		# Through what they say to the choice, and take the first.
		var page: Control = world.slot_panels.equipment.implants
		var give_up := Time.get_ticks_msec() + 30000
		while Time.get_ticks_msec() < give_up and page.items.is_empty():
			await get_tree().create_timer(0.4).timeout
			if world.dialogue.visible:
				world.dialogue.key(KEY_1)
				world.dialogue.key(KEY_SPACE)
		world.windows.show_window("equipment")
		world.slot_panels.equipment.show_tab(1)
		for def: Dictionary in world.abilities.list:
			if def.key == "ability.clamp":
				world.ability_bar.place(def.key, 0)
				world.abilities.press(def.id)
		await get_tree().create_timer(2.0).timeout
	if "--cache" in args:
		for name: String in ["scrap_steel", "scrip 400", "copper_wire 12", "::die"]:
			conn.say(name if name.begins_with("::") else "::item " + name)
			await get_tree().create_timer(0.35).timeout
		var fell: Vector2i = world.cache.tile()
		conn.say("::tele %d %d" % [fell.x + 1, fell.y - 1])
		await get_tree().create_timer(1.0).timeout
	if "--bank" in args:
		for name: String in ["hard_hat", "bin_lid", "scrap_steel 6", "scrip 400", "copper_wire 12", "work_gloves"]:
			conn.say("::item " + name)
			await get_tree().create_timer(0.35).timeout
		_ask_nearest(world, "Bank")
		var give_up := Time.get_ticks_msec() + 20000
		while Time.get_ticks_msec() < give_up and not world.bank.visible:
			await get_tree().process_frame
		if not world.bank.visible:
			return _fail("no bank opened; stand near a banker with --at=junction.bank")
		for slot in 9:
			conn.send_intent("deposit", {"slot": slot, "amount": 1})
			await get_tree().create_timer(0.15).timeout
		conn.equip(world.bank.carried.items.keys().max())
		world.bank.show_tab(1)
		await get_tree().create_timer(0.5).timeout
	if "--shop" in args:
		for name: String in ["scrap_steel 6", "copper_wire 12", "raw_canal_fish", "scrip 40"]:
			conn.say("::item " + name)
			await get_tree().create_timer(0.35).timeout
		_ask_nearest(world, "Trade")
		var give_up := Time.get_ticks_msec() + 20000
		while Time.get_ticks_msec() < give_up and not world.shop.visible:
			await get_tree().process_frame
		if not world.shop.visible:
			return _fail("no shop opened; stand near a keeper with --at=x,y")
		for slot in 3:
			conn.send_intent("sell", {"slot": slot, "item": world.shop.carried.items[slot].item, "amount": 1})
			await get_tree().create_timer(0.15).timeout
		world.shop.select(3)
		var hat: Vector2 = world.shop.shelf.slot_rect(3).get_center()
		if "--sell" in args:
			world.shop.show_tab(1)
			await get_tree().process_frame
			world.shop.select(world.shop.carried.items.keys()[0])
			hat = world.shop.carried.slot_rect(world.shop.carried.items.keys().max()).get_center()
		get_viewport().warp_mouse(hat)
		await get_tree().create_timer(0.5).timeout
	if "--make" in args:
		for command: String in ["::item scrap_steel", "::item copper_wire 5", "::setlevel fabrication 6"]:
			conn.say(command)
			await get_tree().create_timer(0.35).timeout
		var benches: Array = world.map.targets().filter(func(t: Dictionary) -> bool: return t.name == "Workbench")
		world.perform({"kind": "option", "option": 0, "target": benches[0]})
		var give_up := Time.get_ticks_msec() + 20000
		while Time.get_ticks_msec() < give_up and not world.making.visible:
			await get_tree().process_frame
		await get_tree().create_timer(0.5).timeout
	if "--tram" in args:
		# A tram standing at the stop below the player (the Line runs along y 45), doors open.
		var stood := Vector2(TileSpaceOf.to_tile(world.views[conn.own_id()].position))
		world.trams.called(9999, Vector2(stood.x, 45), Vector2(stood.x + 1, 45))
		await get_tree().create_timer(2.4).timeout
	if "--departures" in args:
		world.departures.open([{"object": 1, "name": "The cokeworks", "distance": 240, "x": 300, "y": 45, "known": true},
			{"object": 2, "name": "Pleasant Acres", "distance": 433, "x": 520, "y": 60, "known": false}], Vector2i(40, 45), "The junction")
		world.ride_overlay.begin("The cokeworks")
		world.ride_overlay.progress(0.4)
	if "--run" in args:
		world.toggle_run()
	for a in args:
		if a.begins_with("--walk="):
			var to := a.substr("--walk=".length()).split_floats(",")
			world.perform({"kind": "walk", "tile": Vector2i(int(to[0]), int(to[1]))})
			for i in 3:
				await get_tree().process_frame
	if "--chat" in args:
		world.messages.add_line("You have nothing to salvage with yet.")
		peer.say("Evening. Anyone selling scrap? I will take whatever the yard did not want, as long as it is mostly metal.")
		conn.say("Try the heap by the junction.")
		var until_said := Time.get_ticks_msec() + 1000
		while Time.get_ticks_msec() < until_said:
			peer.poll_events()
			await get_tree().process_frame
		world.chat.activate()
		world.chat.input.insert_text_at_caret("Heading over now. If the crane is still stuck I will go round by the canal, so give me a few minutes")
		for i in 5:
			await get_tree().process_frame
	if "--items" in args:
		for command in ["scrap_steel 2", "raw_canal_fish", "scrip 150000", "copper_wire 40", "spent_cell 3", "rag",
				"empty_tin", "pipe_wrench", "plank", "ration_bar"]:
			conn.say("::item " + command)
			for i in 20:
				await get_tree().process_frame
		for slot in [3, 9, 10]:
			conn.drop_item(slot)
		var settle := Time.get_ticks_msec() + 1200
		while Time.get_ticks_msec() < settle:
			await get_tree().process_frame
	if on_mara:
		for id: int in world.npcs:
			if world.npcs[id].name != "Mara":
				continue
			var at: Vector2 = world.rig.camera.unproject_position(world.views[id].position + Vector3(0.0, 1.0, 0.0))
			world.messages.add_line("Counting something, and not pleased with the total.")
			world.set_process(false)  # keep the real mouse from replacing the hover
			if "--menu" in args:
				world.open_menu(at)
			world.hover_at(at)
		await get_tree().process_frame
	if "--edit" in args:
		world.windows.set_editing(true)
		await get_tree().process_frame
	if "--lock" in args:
		world.windows.set_locked(true)
		await get_tree().process_frame
	if "--esc" in args:
		world.menu.close()
		world.settings.open()
		await get_tree().process_frame
	if "--abilities" in args:  # the book on the Defence tab, pointing at Brace
		world.windows.show_window("abilities")
		world.ability_book.show_ability("ability.brace")
		world.ability_book._show_detail("ability.brace")
		await get_tree().create_timer(0.3).timeout
	for arg: String in args:
		if arg.begins_with("--search="):
			world.bank.search.text = arg.trim_prefix("--search=")
			world.bank.grid.show_match(world.bank.search.text)
			await get_tree().create_timer(0.3).timeout
	if "--map" in args:
		world.minimap.map_requested.emit()
		await get_tree().create_timer(2.5).timeout
	if "--journal" in args:
		world.windows.show_window("journal")
		world.quest_book.show_quest("The level crossing")
		await get_tree().create_timer(0.3).timeout
	for arg: String in args:
		if arg.begins_with("--show="):
			for name in arg.trim_prefix("--show=").split(","):
				world.overlays.set_on(name, true)
			await get_tree().create_timer(0.5).timeout
	if "--fight" in args:  # a dog at our side, then the readouts as they look badly hurt
		conn.say("::spawn feral_dog")
		await get_tree().create_timer(3.0).timeout
		world.set_process(false)
		world.banner.announce("Fishing level 15", "You can now catch eel.")
		world.combat_hud.show_self({"Guarding": 6.0, "Bleeding": 3.0}, 18, 100, Vector2(640, 636), 0.1)
		world.ability_bar.set_health(18, 100)
		for id: int in world.views:  # every kind of blow on everyone, to see the splats
			for kind: String in ["hit", "miss", "guarded", "sure", "over_time"]:
				world.views[id].show_hit(7, kind)
		await get_tree().create_timer(0.3).timeout
	for arg: String in args:  # --opacity=0.5 draws the windows' faces half solid
		if arg.begins_with("--opacity="):
			world.windows.set_opacity(float(arg.trim_prefix("--opacity=")))
			world.options.show_window_settings(float(arg.trim_prefix("--opacity=")), false)
	if "--settings" in args:
		world.open_options()
		world.options.show_page("Developer")
		for arg: String in args:
			if arg.begins_with("--page="):
				world.options.show_page(arg.trim_prefix("--page="))
		await get_tree().create_timer(0.2).timeout
	if "--commands" in args:
		world.help.open()
		await get_tree().create_timer(0.2).timeout
	if "--dev" in args:
		world.dev_view.set_mode(world.dev_view.Mode.FULL)
		await get_tree().create_timer(8.0).timeout
	for a in args:
		if a.begins_with("--wait="):
			await get_tree().create_timer(float(a.substr("--wait=".length()))).timeout
		if a.begins_with("--only="):
			var keep := a.substr("--only=".length()).split(",")
			for id: String in world.windows._specs.keys():
				if id not in keep:
					world.windows.close_window(id)
			await get_tree().process_frame
	if "--no-ui" in args:
		for child in world.get_children():
			if child is CanvasLayer:
				child.visible = false
	for a in args:
		if a.begins_with("--plan="):  # the `::plan` view, this many tiles across
			world.toggle_plan(float(a.substr("--plan=".length())))
			await get_tree().process_frame
			await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var image := get_viewport().get_texture().get_image()
	var part := _crop_of(args, world, conn, image.get_size())
	print("CROP:", part)
	if part.has_area():
		image = image.get_region(part)
	print("SHOT:", out_path, " ", image.save_png(out_path), " ", image.get_size())
	peer.shutdown()
	conn.shutdown()
	get_tree().quit(0)

## The part of the picture asked for with `--crop=` or `--around=`, or an empty rectangle for all of it.
func _crop_of(args: PackedStringArray, world: Node3D, conn: Node, whole: Vector2i) -> Rect2i:
	var pad := 80.0
	var least := Vector2(320.0, 240.0)
	var around := ""
	for a in args:
		if a.begins_with("--crop="):
			var v := a.substr("--crop=".length()).split_floats(",")
			return Rect2i(Vector2i(int(v[0]), int(v[1])), Vector2i(int(v[2]), int(v[3]))).intersection(Rect2i(Vector2i.ZERO, whole))
		if a.begins_with("--pad="):
			pad = float(a.substr("--pad=".length()))
		if a.begins_with("--min="):
			var m := a.substr("--min=".length()).split("x")
			least = Vector2(float(m[0]), float(m[1]))
		if a.begins_with("--around="):
			around = a.substr("--around=".length())
	if around.is_empty():
		return Rect2i()
	var box := Rect2()
	var camera: Camera3D = world.rig.camera
	if around.begins_with("ui/"):
		box = world.windows.window_rect(around.trim_prefix("ui/"))
	elif around == "self" or around.begins_with("npc/"):
		var view: Node3D = null
		if around == "self":
			view = world.views[conn.own_id()]
		else:
			var wanted := around.trim_prefix("npc/").replace("_", " ").to_lower()
			var from: Vector3 = world.views[conn.own_id()].position
			for id: int in world.npcs:
				if world.npcs[id].name.to_lower() == wanted and world.views.has(id) \
						and (view == null or world.views[id].position.distance_to(from) < view.position.distance_to(from)):
					view = world.views[id]
		if view == null:
			push_warning("--around=%s: nothing like that in view, saving the whole picture" % around)
			return Rect2i()
		var feet := camera.unproject_position(view.position)
		var head := camera.unproject_position(view.position + Vector3.UP * view.bounds().size.y)
		box = Rect2(feet, Vector2.ZERO).expand(head)
	else:
		var at := around.split_floats(",")
		if at.size() >= 2:
			box = Rect2(camera.unproject_position(TileSpaceOf.to_world(Vector2(at[0] + 0.5, at[1] + 0.5), 0.0)), Vector2.ZERO)
	if box.size == Vector2.ZERO and box.position == Vector2.ZERO:
		return Rect2i()
	box = box.grow(pad)
	var grow := (least - box.size).max(Vector2.ZERO)
	box = box.grow_individual(grow.x / 2.0, grow.y / 2.0, grow.x / 2.0, grow.y / 2.0)
	return Rect2i(box).intersection(Rect2i(Vector2i.ZERO, whole))


## Whether `--at=` names a tile (`22,42`, `-110,44`) and not a place: it starts with a digit or a minus sign and a digit.
static func _is_tile_spec(spec: String) -> bool:
	if spec.is_empty():
		return false
	if spec[0] == "-":
		return spec.length() > 1 and spec[1].is_valid_int()
	return spec[0].is_valid_int()

## Pick `option` on the nearest person who has it.
func _ask_nearest(world: Node3D, option: String) -> void:
	var conn: Node = world.conn
	var here: Vector3 = world.views[conn.own_id()].position
	var best := -1
	for id: int in world.npcs:
		if Array(world.npcs[id].options).has(option) and (best < 0
				or world.views[id].position.distance_squared_to(here) < world.views[best].position.distance_squared_to(here)):
			best = id
	if best >= 0:
		conn.interact_npc(best, Array(world.npcs[best].options).find(option), false)

## A picture without what was asked for is worse than none.
func _fail(why: String) -> void:
	print("SMOKE_FAIL:" + why)
	get_tree().quit(1)
