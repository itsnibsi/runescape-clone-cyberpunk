extends RefCounted
## What each part of the picture costs where you stand (`studio godot shot <png> --at=junction --costs`): the same view is
## timed as it is, then with one thing left out at a time. Prints CPU and GPU milliseconds a frame and draw calls.

const SETTLE := 12
const FRAMES := 30

static func run(world: Node3D) -> void:
	var tree := world.get_tree()
	var view := world.get_viewport()
	var env := (world.find_children("*", "WorldEnvironment", true, false)[0] as WorldEnvironment).environment
	var sun: DirectionalLight3D = world.find_children("*", "DirectionalLight3D", true, false)[0]
	RenderingServer.viewport_set_measure_render_time(view.get_viewport_rid(), true)
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	Engine.max_fps = 0
	var lamps: Array = world.find_children("*", "OmniLight3D", true, false) + world.find_children("*", "SpotLight3D", true, false)
	var particles: Array = world.find_children("*", "GPUParticles3D", true, false)
	var labels: Array = world.find_children("*", "Label3D", true, false)
	var hide := func(nodes: Array, on: bool) -> void:
		for node: Variant in nodes:
			if is_instance_valid(node):
				node.visible = on
	var camera: Camera3D = world.rig.camera
	var layers := camera.cull_mask
	var steps := {
		"everything": [func() -> void: pass, func() -> void: pass],
		"moon shadows": [func() -> void: sun.shadow_enabled = false, func() -> void: sun.shadow_enabled = true],
		"ambient occlusion": [func() -> void: env.ssao_enabled = false, func() -> void: env.ssao_enabled = true],
		"glow": [func() -> void: env.glow_enabled = false, func() -> void: env.glow_enabled = true],
		"lamps (%d)" % lamps.size(): [hide.bind(lamps, false), hide.bind(lamps, true)],
		"particles (%d)" % particles.size(): [hide.bind(particles, false), hide.bind(particles, true)],
		"names (%d)" % labels.size(): [hide.bind(labels, false), hide.bind(labels, true)],
		"horizon": [func() -> void: world._horizon.visible = false, func() -> void: world._horizon.visible = true],
		"antialiasing": [func() -> void: view.msaa_3d = Viewport.MSAA_DISABLED, func() -> void: view.msaa_3d = ProjectSettings.get_setting("rendering/anti_aliasing/quality/msaa_3d")],
		"half the pixels": [func() -> void: view.scaling_3d_scale = 0.7, func() -> void: view.scaling_3d_scale = 1.0],
		"game scripts": [func() -> void: world.process_mode = Node.PROCESS_MODE_DISABLED, func() -> void: world.process_mode = Node.PROCESS_MODE_INHERIT],
	}
	for kind: String in world.DevRender.KINDS:
		var bit: int = 1 << (world.DevRender.KINDS[kind][1] - 1)
		steps[kind] = [func() -> void: camera.cull_mask = layers & ~bit, func() -> void: camera.cull_mask = layers]
	# Which script it is: every kind that runs each frame, stopped in turn.
	var running := {}
	for node: Node in [world] + world.find_children("*", "", true, false):
		if node.is_processing() or node is AnimationPlayer or node is AnimationTree:
			var kind := (node.get_script() as Script).resource_path.get_file() if node.get_script() != null else node.get_class()
			if not running.has(kind):
				running[kind] = []
			running[kind].append(node)
	for kind: String in running:
		var nodes: Array = running[kind]
		steps["%s x%d" % [kind, nodes.size()]] = [_run.bind(nodes, false), _run.bind(nodes, true)]
	print("COSTS: left out | frame ms | render cpu ms | render gpu ms | draw calls")
	for what: String in steps:
		steps[what][0].call()
		for i in SETTLE:
			await tree.process_frame
		var began := Time.get_ticks_usec()
		var cpu := 0.0
		var gpu := 0.0
		for i in FRAMES:
			await tree.process_frame
			cpu += RenderingServer.viewport_get_measured_render_time_cpu(view.get_viewport_rid()) + RenderingServer.get_frame_setup_time_cpu()
			gpu += RenderingServer.viewport_get_measured_render_time_gpu(view.get_viewport_rid())
		var took := (Time.get_ticks_usec() - began) / 1000.0 / FRAMES
		print("COSTS: %-20s %6.1f %6.1f %6.1f %6d" % [what, took, cpu / FRAMES, gpu / FRAMES,
				RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME)])
		steps[what][1].call()

static func _run(nodes: Array, on: bool) -> void:
	for node: Variant in nodes:
		if is_instance_valid(node):
			if node is AnimationMixer:
				(node as AnimationMixer).active = on
			else:
				(node as Node).set_process(on)

## What each piece of the world's own frame takes, called by hand.
static func parts(world: Node3D) -> void:
	var own: int = world.conn.own_id()
	var at: Vector3 = world.views[own].position
	var tile: Vector2i = world.TileSpace.to_tile(at)
	var people := []
	for id: int in world.views:
		people.append(world.views[id].position)
	var back: Vector3 = world.rig.camera.global_position - at
	var pieces := {
		"report perf": func() -> void: world._report_perf(0.0),
		"overlays": func() -> void: world._draw_overlays(),
		"combat": func() -> void: world._draw_combat(0.0),
		"people placed": func() -> void:
			for id: int in world.views:
				world.views[id].place(world.conn.entity_position(id), 0.0),
		"people moving": func() -> void:
			for id: int in world.views:
				world.views[id].set_motion(world.conn.entity_motion(id)),
		"people named": func() -> void:
			for id: int in world.views:
				world.views[id].set_near(world.views[id].notable()),
		"map around": func() -> void: world.map.show_around(tile, world.plane),
		"walls cut": func() -> void: world.map.cut_walls(tile, Vector2(back.x, -back.z)),
		"horizon": func() -> void: world._horizon.follow(at, 0.0),
		"district": func() -> void: world._district.update(tile, world.plane, world.rig.camera, people, 0.0),
		"places": func() -> void:
			for place: Node3D in world._places:
				place.update(tile, world.plane, world.rig.camera, people, 0.0),
		"hover": func() -> void: world._update_hover(),
		"  things there": func() -> void: world.targets_at(Vector2(800, 450)),
		"  tile there": func() -> void: world.tile_at_screen(Vector2(800, 450)),
		"  in the world": func() -> void: world.pointer_in_world(Vector2(800, 450)),
		"destination": func() -> void: world._update_destination(own),
		"items named": func() -> void: world.ground.name_within(at, 17.0),
		"weather": func() -> void: world._weather.update(at, Vector2(at.x, -at.z), true, false, world._sun, world._env, world._horizon, 0.0),
		"news polled": func() -> void: world.conn.poll_events(),
		"camera": func() -> void: world.rig.follow(at, 0.0),
		"minimap": func() -> void: world._update_minimap(own),
		"trams": func() -> void: world._update_trams(0.0),
		"selection": func() -> void: world._update_selection(0.0),
	}
	for what: String in pieces:
		var began := Time.get_ticks_usec()
		for i in 20:
			pieces[what].call()
		print("PARTS: %-16s %6.2f ms" % [what, (Time.get_ticks_usec() - began) / 20000.0])
