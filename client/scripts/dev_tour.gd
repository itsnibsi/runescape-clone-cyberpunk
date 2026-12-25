extends RefCounted
## `--tour=<file in client/tours>`: photographs a list of places in one run, one file each beside the `--screenshot=`
## path, which becomes the sheet of all of them. `--stops=market,acres` takes only those whose names begin so. Prints
## what each place costs to draw, so the same run says where the world is too heavy. `studio look` starts it.

const ACROSS := 3
const THUMB := Vector2i(800, 450)
const SETTLE_SECONDS := 1.2
const TIMED_FRAMES := 40

static func stops(path: String, only: PackedStringArray) -> Array:
	var found := []
	for line in FileAccess.get_file_as_string("res://tours/" + path).split("\n"):
		var words := line.split("#")[0].split(" ", false)
		if words.size() == 3 and (only.is_empty() or Array(only).any(func(o: String) -> bool: return words[0].begins_with(o))):
			found.append({"name": words[0], "at": words[1].split_floats(","), "view": words[2].split_floats(",")})
	return found

static func run(world: Node3D, sheet_path: String, places: Array) -> void:
	var tree := world.get_tree()
	var viewport := world.get_viewport().get_viewport_rid()
	RenderingServer.viewport_set_measure_render_time(viewport, true)
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	for layer in world.get_children():
		if layer is CanvasLayer:
			layer.visible = false
	var sheet := Image.create_empty(THUMB.x * ACROSS, THUMB.y * ceili(places.size() / float(ACROSS)), false, Image.FORMAT_RGB8)
	for i: int in places.size():
		var stop: Dictionary = places[i]
		var tile := Vector2(stop.at[0], stop.at[1])
		world.conn.say("::tele %d %d %d" % [int(tile.x), int(tile.y), int(stop.at[2]) if stop.at.size() > 2 else 0])
		var give_up := Time.get_ticks_msec() + 6000
		while Time.get_ticks_msec() < give_up and Vector2(world.conn.entity_position(world.conn.own_id())).distance_to(tile) > 1.5:
			await tree.process_frame
		if Time.get_ticks_msec() >= give_up:
			print("STOP:%-15s nobody can stand at %s, so this is the last place again" % [stop.name, tile])
		world.rig.distance = stop.view[2]
		world.rig.set_angles(deg_to_rad(stop.view[0]), deg_to_rad(stop.view[1]))
		world.rig.snap_to(world.views[world.conn.own_id()].position)
		await tree.create_timer(SETTLE_SECONDS).timeout
		while world.map.prepared_left() > 0:
			await tree.process_frame
		var started := Time.get_ticks_usec()
		for frame in TIMED_FRAMES:
			await tree.process_frame
		var each := (Time.get_ticks_usec() - started) / 1000.0 / TIMED_FRAMES
		await RenderingServer.frame_post_draw
		print("STOP:%-15s %5.1f ms a frame, gpu %5.1f ms, %5d draws, %4dk triangles, %3d people" % [stop.name, each,
			RenderingServer.viewport_get_measured_render_time_gpu(viewport),
			RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME),
			RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000, world.npcs.size()])
		var image := world.get_viewport().get_texture().get_image()
		image.convert(Image.FORMAT_RGB8)
		image.save_png("%s_%s.png" % [sheet_path.get_basename(), stop.name])
		image.resize(THUMB.x, THUMB.y, Image.INTERPOLATE_LANCZOS)
		sheet.blit_rect(image, Rect2i(Vector2i.ZERO, THUMB), Vector2i(i % ACROSS, i / ACROSS) * THUMB)
	print("SHEET:", sheet_path, " ", error_string(sheet.save_png(sheet_path)))
