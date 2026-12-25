extends "res://scripts/play_bot.gd"
## Films shots of the real game for a trailer: `--film=` (the command is in `docs/world/trailer.md`) reads `client/films/<name>.txt` and leaves
## each shot's frames, all the same length of time apart, in `target/film/<name>/<shot>/`. Cutting them is another program's job.
## The interface is put away and the camera goes where the shot says; the world, its people and its rules are the game's own.
##
##   shot name seconds          begins a shot; the lines under it belong to it
##   lens 40                    degrees from the bottom to the top of the picture
##   key 0 22,50,1.2 > 22,116,60   at 0 s the camera is at tile 22,50, 1.2 m up, looking at 22,116, 60 m up; it glides through
##                              its keys. `@1,2,3` is counted from the player, who may be walking
##   star Floor sweeper         `&3,1,0.6` is counted from the nearest one: metres towards the player, to the player's right, up
##   roll 0 3                   tilt of the picture in degrees, at the start and at the end
##   at 2.5 do Hand in Build board   any step of `play_bot.gd`, that long into the shot
##   hide me                    the player is not in the picture
##   interface                  filmed as it is played: the interface shows and the game keeps its own camera (`look`)
##   bare                       as `interface`, with the interface put away: running about by `ahead` and `turn`
##   evade                      a marked blow is dodged with the key, half a second after the mark
##   parry                      an aimed blow is turned as its tile flashes, and a wide one is dodged; the body answers, not the camera
##   marks                      the numbers and bars over fighters stay in a picture without the interface
##   handheld 0.5               the camera is held by someone: how many degrees it wanders
##   blur 0.08                  what is nearer or further than what it looks at goes soft; more is softer
##   at 1 face 90               turned that way at once (0 north, 90 east); with `at 1 ahead 2` they run that way for 2 s
##   at 1 turn 57 1.2          the camera and whoever it follows turn that many degrees to the right, over so long; `orbit` turns the camera alone
##   rain on, rain off          the weather
##   clear                      nothing small flying past the lens; the slow barges stay
##   light 1.2                  how much brighter the lens lets the picture be
##   anything else              a step of `play_bot.gd`, done before the camera runs
## `--plain` films with the colours the game starts with, and faster.
## `--stills` takes three pictures of each shot instead of all of them, for looking for the right place to stand.

const PICTURE := Vector2i(1920, 1080)
const RATE := 30
const MOST_SAVING := 12
const Quality := preload("res://scripts/quality.gd")
const LOOK := {"bounce": 0, "lamp_shadows": 1, "sun_shadows": 2, "ao": 2, "air": 1, "bloom": 1, "film": 1, "puddles": 1, "aa": 2, "resolution": 3}

const SkyLanes := preload("res://scripts/district/sky_lanes.gd")

var _scene := {}
var _clock := -1.0  # seconds into the shot being filmed
var _stills := false
var _taken := 0
var _due := 0
var _exposure := 1.0
var _saving: Array[int] = []
var _shaking := FastNoiseLite.new()
var _star := -1  # who the camera is counted from, where they are and which way the player is from them, smoothed
var _star_at := Vector3.ZERO
var _star_to := Vector3.BACK

func run(args: PackedStringArray) -> void:
	var file := ""
	var only := PackedStringArray()
	for arg in args:
		if arg.begins_with("--film="):
			file = arg.trim_prefix("--film=")
		elif arg.begins_with("--film-out="):
			out = arg.trim_prefix("--film-out=")
		elif arg.begins_with("--shots="):
			only = arg.trim_prefix("--shots=").split(",", false)
	_stills = "--stills" in args
	var shots := _read(FileAccess.get_file_as_string(file))
	if shots.is_empty() or out.is_empty():
		return _over("nothing to film at %s" % file)
	process_priority = 1000  # after the game has put its camera where it wants it
	get_tree().root.size = PICTURE
	reflexes = {"fight": false, "eat": false, "dodge": false, "parry": false}
	world = load("res://scripts/world_view.gd").new()
	world.db_path = ":memory:"
	world.player_name = "Rook"
	add_child(world)
	conn = world.conn
	if not await _until(func() -> bool: return conn.own_id() >= 0 and world.views.has(conn.own_id()), 20.0):
		return _over("could not enter the world: %s" % conn.last_error())
	world.news.heard.connect(_on_news)
	await _wait(3.0)  # the ride into town begins a moment after we are in
	await _until(func() -> bool: return not world.riding and not world.rig.locked and not world.cinema.active \
			and world.rig._move == null, 30.0)
	world.quality.choose(LOOK.merged({"film": 0, "lamp_shadows": 0, "ao": 1, "aa": 1}, true) if "--plain" in args else LOOK)
	_exposure = world._env.tonemap_exposure
	world.rig.locked = true
	_put_away()
	for shot: Dictionary in shots:
		if only.is_empty() or shot.name in only:
			var why: String = await _roll(shot)
			if not why.is_empty():
				print("FILM_PROBLEM %s: %s" % [shot.name, why])
	for task in _saving:
		WorkerThreadPool.wait_for_task_completion(task)
	_over("")

## When a blow lands in a shot, for whoever puts the sound to it.
func _on_news(event: Dictionary) -> void:
	super(event)
	if _clock >= 0.0 and event.type in ["hit", "wind_up", "health"]:
		var ours: String = "us" if event.get("target", event.get("id", -1)) == conn.own_id() else "them"
		print("FILM_EVENT %s %.2f %s %s %s %s" % [_scene.name, _clock, event.type, event.get("damage", event.get("current", event.get("seconds", ""))),
				event.get("kind", event.get("reach", "-")), ours])
	if _clock >= 0.0 and event.type == "effect":
		print("FILM_EVENT %s %.2f %s 0 - them" % [_scene.name, _clock, event.word])
	if _clock >= 0.0 and event.type == "wind_up" and event.seconds > 0.0 and _scene.parry:
		if event.reach == 0:
			_parry(event.id)
		else:
			await _wait(event.seconds - 0.7)
			world.steering.dodge(-_way())
	if _clock >= 0.0 and event.type == "wind_up" and _scene.evade:
		await _wait(0.5)
		world.steering.dodge(Vector2(_way().y, -_way().x))

func _over(why: String) -> void:
	if world != null:
		conn.shutdown()
	print("FILM_OK" if why.is_empty() else "FILM_FAIL:%s" % why)
	get_tree().quit(0 if why.is_empty() else 1)

func _read(text: String) -> Array:
	var shots := []
	for line in text.split("\n"):
		line = line.split("#")[0].strip_edges()
		if line.is_empty():
			continue
		var words := line.split(" ", false)
		if words[0] == "shot":
			shots.append({"name": words[1], "seconds": float(words[2]), "keys": [], "steps": [], "at": [], "lens": 40.0,
				"roll": [0.0, 0.0], "hide": false, "light": 1.0, "ui": false, "bare": false, "evade": false, "parry": false, "marks": false, "handheld": 0.0, "blur": 0.0, "star": "", "clear": false})
			continue
		var shot: Dictionary = shots[-1]
		match words[0]:
			"lens": shot.lens = float(words[1])
			"light": shot.light = float(words[1])
			"roll": shot.roll = [float(words[1]), float(words[2])]
			"key": shot.keys.append({"at": float(words[1]), "eye": words[2], "look": words[4]})
			"hide": shot.hide = true
			"interface": shot.ui = true
			"bare":
				shot.ui = true
				shot.bare = true
			"clear": shot.clear = true
			"evade": shot.evade = true
			"parry": shot.parry = true
			"marks": shot.marks = true
			"handheld": shot.handheld = float(words[1])
			"blur": shot.blur = float(words[1])
			"star": shot.star = line.trim_prefix("star ")
			"at": shot.at.append({"at": float(words[1]), "step": line.split(" ", false, 2)[2]})
			_: shot.steps.append(line)
	return shots

func _roll(shot: Dictionary) -> String:
	print("FILM %s" % shot.name)
	_show_interface(shot.ui)
	world.rig._move = null  # the look round that follows the ride into town
	world.rig._offset = Vector3.ZERO
	for step: String in shot.steps:
		if step.begins_with("rain"):
			world._weather._clock = 60.0 if step.ends_with("on") else 420.0
			continue
		if step.begins_with("arrive") and step.count(",") == 1:
			step += ",0"  # shots are filmed in any order: never on the level of the one before
		var why: String = await _step(step)
		if not why.is_empty():
			return why
	if shot.ui:  # what setting the scene said is not part of it
		for line: Node in world.messages._rows.get_children():
			line.free()
		for notice: Node in world.notices._stack.get_children():
			notice.queue_free()
	_scene = shot
	_ahead = 0.0
	_turning = {}
	for flying: Array in world._horizon._crossing.slice(0, world._horizon.DRONES) + world._horizon._bats:
		(flying[0] as Node3D).visible = not shot.clear
	for lanes: Node in world.find_children("*", "MultiMeshInstance3D", true, false):
		if lanes.get_parent().get_script() == SkyLanes:
			lanes.visible = not shot.clear or lanes.multimesh.mesh.resource_path.contains("barge")
	world._env.tonemap_exposure = _exposure * shot.light
	var folder := "%s/%s" % [out, shot.name]
	DirAccess.make_dir_recursive_absolute(folder)
	for old in DirAccess.get_files_at(folder):
		DirAccess.remove_absolute(folder.path_join(old))
	_star = -1
	if not shot.star.is_empty():
		var near := _things(shot.star).filter(func(t: Dictionary) -> bool: return t.kind == "npc")
		if near.is_empty():
			return "no %s here" % shot.star
		_star = near[0].id
		_star_at = world.views[_star].position
		_star_to = (world.views[conn.own_id()].position - _star_at).normalized()
	# Stand at the first key until everything in view is built and the light has settled.
	_clock = 0.0
	await _wait(1.2)
	await _until(func() -> bool: return world.map.prepared_left() == 0, 20.0)
	await _wait(0.8)
	var todo: Array = shot.at.duplicate()
	_taken = 0
	var frames := int(shot.seconds * RATE)
	var began := Time.get_ticks_usec()
	_due = began
	# Looking for the place, there is no need to sit through a shot in which nothing is asked for.
	var steps: Array = range(frames)
	if _stills and todo.is_empty():
		steps = [0, 1, frames / 2 - 2, frames / 2 - 1, frames / 2, frames - 4, frames - 3, frames - 2]
	for i: int in steps:
		_clock = float(i) / RATE
		while not todo.is_empty() and todo[0].at <= _clock:
			_act(todo.pop_front().step)
		await get_tree().process_frame
		if _stills and i not in [1, frames / 2, frames - 2]:
			continue
		await RenderingServer.frame_post_draw
		var picture := get_viewport().get_texture().get_image()
		var path := "%s/%05d.jpg" % [folder, _taken]
		_taken += 1
		_saving.append(WorkerThreadPool.add_task(func() -> void: picture.save_jpg(path, 0.95)))
		while _saving.size() > MOST_SAVING:  # each holds a whole picture in memory
			WorkerThreadPool.wait_for_task_completion(_saving.pop_front())
	var late := (Time.get_ticks_usec() - began) / 1000000.0
	print("FILM_SHOT %s %d frames, %.1f s of game took %.1f s" % [shot.name, _taken, shot.seconds, late])
	_clock = -1.0
	_scene = {}
	return ""

## A step in the middle of a shot. What would be clicked is asked for directly: there is no pointer in a film.
func _act(step: String) -> void:
	var why := ""
	if step.begins_with("do "):
		why = _ask_for(step.trim_prefix("do "))
	elif step.begins_with("face "):
		_face(deg_to_rad(float(step.get_slice(" ", 1))))
	elif step.begins_with("walk ") or step.begins_with("run "):
		var to := _tile(step.get_slice(" ", 1))
		conn.walk_to(to.x, to.y, step.begins_with("run"))
	else:
		why = await _step(step)
	if not why.is_empty():
		print("FILM_PROBLEM `%s`: %s" % [step, why])

## The steps only a film has, before those of the play bot.
func _step(step: String) -> String:
	var words := step.split(" ", false)
	match words[0]:
		"ahead":
			_ahead = float(words[1])
		"turn", "orbit":
			_turning = {"left": float(words[2]), "speed": deg_to_rad(float(words[1])) / maxf(float(words[2]), 0.01), "body": words[0] == "turn"}
			if _turning.body:
				_face(-world.rig.yaw)
		_:
			return await super(step)
	return ""

var _ahead := 0.0  # seconds left to run
var _turning := {}

## The way we face, as (east, north).
func _way() -> Vector2:
	var facing: float = PI - world.views[conn.own_id()].facing()
	return Vector2(sin(facing), cos(facing))

func _face(heading: float) -> void:
	world.steering.heading = heading
	conn.steer_to(conn.entity_position(conn.own_id()), heading)

func _lead(delta: float) -> void:
	if not _turning.is_empty():
		var share := minf(delta, _turning.left)
		_turning.left -= delta
		world.rig.set_angles(world.rig.yaw - _turning.speed * share, world.rig.pitch)
		if _turning.body:
			_face(-world.rig.yaw)
		if _turning.left <= 0.0:
			_turning = {}
	var heading: float = world.steering.heading
	world.steering.led = Vector2(sin(heading), cos(heading)) * float(conn.steering_rules().run) if _ahead > 0.0 else Vector2.ZERO
	_ahead -= delta

## Equip, or eat, without opening the bag.
func _bag(option: String, name: String) -> String:
	var bag: Control = world.slot_panels.inventory
	for slot: int in bag.items:
		if option == "Equip" and bag.info(slot).name == name:
			conn.equip(slot)
			await _wait(0.5)
			return ""
	return "no %s to %s" % [name, option]

func _do(words: String) -> String:
	return _ask_for(words)

func _ask_for(words: String) -> String:
	for cut in range(1, words.get_slice_count(" ")):
		var option := " ".join(words.split(" ").slice(0, cut))
		for thing: Dictionary in _things(words.trim_prefix(option + " ")):
			var which: int = Array(thing.options).find(option)
			if which < 0:
				continue
			if thing.kind == "npc":
				conn.interact_npc(thing.id, which, true)
			else:
				conn.interact_object(thing.id, thing.x, thing.y, which, true)
			return ""
	return "nothing here for `%s`" % words

func _process(delta: float) -> void:
	if world == null or _clock < 0.0:
		return
	_lead(delta)
	if _scene.ui:
		if _scene.bare:
			_put_away()
		_keep_time()
		return
	_put_away()
	var own: int = conn.own_id()
	if world.views.has(own):
		world.views[own].visible = not _scene.hide
	if world.views.has(_star) and world.views.has(own):
		_star_at = _star_at.lerp(world.views[_star].position, 1.0 - exp(-4.0 * delta))
		var away: Vector3 = world.views[own].position - _star_at
		if away.length() > 0.5:
			_star_to = _star_to.lerp(away.normalized(), 1.0 - exp(-2.0 * delta)).normalized()
	var camera: Camera3D = world.rig.camera
	var pose := _pose(_clock)
	camera.fov = _scene.lens
	camera.near = 0.05  # the game leaves out what hangs right before its lens; a film comes close on purpose
	camera.look_at_from_position(pose[0], pose[1])
	camera.rotate_object_local(Vector3.BACK, deg_to_rad(lerpf(_scene.roll[0], _scene.roll[1], _clock / _scene.seconds)))
	if _scene.handheld > 0.0:
		var wander: float = deg_to_rad(_scene.handheld)
		for axis in 3:
			camera.rotate_object_local([Vector3.RIGHT, Vector3.UP, Vector3.BACK][axis],
					_shaking.get_noise_2d(_clock * 45.0, axis * 100.0) * wander * (1.0 if axis < 2 else 0.6))
	if _scene.blur > 0.0:
		_focus(camera, pose[0].distance_to(pose[1]))
	_keep_time()

## Sharp at what the camera looks at, soft before and behind it.
func _focus(camera: Camera3D, away: float) -> void:
	if camera.attributes == null:
		camera.attributes = CameraAttributesPractical.new()
	var lens: CameraAttributesPractical = camera.attributes
	lens.dof_blur_far_enabled = true
	lens.dof_blur_near_enabled = away > 1.5
	lens.dof_blur_far_distance = away * 1.35
	lens.dof_blur_far_transition = away * 1.6
	lens.dof_blur_near_distance = away * 0.6
	lens.dof_blur_near_transition = away * 0.5
	lens.dof_blur_amount = _scene.blur

func _keep_time() -> void:
	# The server keeps real time, so the film does too: people walk at their own pace however fast this draws.
	if _taken > 0:
		_due += 1000000 / RATE
		var early := _due - Time.get_ticks_usec()
		if early > 0:
			OS.delay_usec(early)
		elif early < -200000:
			_due = Time.get_ticks_usec()

func _pose(at: float) -> Array:
	var keys: Array = _scene.keys
	var i := 0
	while i < keys.size() - 2 and keys[i + 1].at <= at:
		i += 1
	if keys.size() == 1:
		return [_point(keys[0].eye), _point(keys[0].look)]
	var span: float = keys[i + 1].at - keys[i].at
	var share := clampf((at - keys[i].at) / span, 0.0, 1.0)
	var found := []
	for part: String in ["eye", "look"]:
		var a := _point(keys[i][part])
		var b := _point(keys[i + 1][part])
		var pace := (b - a) / span
		var out_of := pace
		var into := pace
		if i > 0:
			out_of = _between((a - _point(keys[i - 1][part])) / (keys[i].at - keys[i - 1].at), pace)
		if i + 2 < keys.size():
			into = _between(pace, (_point(keys[i + 2][part]) - b) / (keys[i + 2].at - keys[i + 1].at))
		found.append(a.bezier_interpolate(a + out_of * span / 3.0, b - into * span / 3.0, b, share))
	return found

## The pace at a key between two stretches: never so much that the camera swings past the key and back.
func _between(before: Vector3, after: Vector3) -> Vector3:
	var pace := Vector3.ZERO
	for axis in 3:
		if before[axis] * after[axis] > 0.0:
			pace[axis] = 2.0 * before[axis] * after[axis] / (before[axis] + after[axis])
	return pace

func _point(text: String) -> Vector3:
	var v := text.trim_prefix("@").trim_prefix("&").split_floats(",")
	if text.begins_with("@"):
		return world.views[conn.own_id()].position + Vector3(v[0], v[2], -v[1])
	if text.begins_with("&"):
		return _star_at + _star_to * v[0] + _star_to.cross(Vector3.UP) * v[1] + Vector3.UP * v[2]
	return Vector3(v[0] + 0.5, v[2], -(v[1] + 0.5))

var _layers := {}  # what is drawn over the world -> whether it was showing

func _show_interface(on: bool) -> void:
	world.see_through = on
	# The player can still be steered; the camera is set after the game has had its say.
	world.rig.locked = false
	world.rig.camera.attributes = null
	world.rig.camera.fov = 60.0
	world.rig.camera.transform = Transform3D.IDENTITY
	world.rig._apply()
	for layer: CanvasLayer in _layers:
		if on and is_instance_valid(layer):
			layer.visible = _layers[layer]
	if on:
		_layers.clear()
		world.dev_view.visible = false
		world._ui_layer.visible = true

## Everything that is drawn over the world, and what is only there to help a player.
func _put_away() -> void:
	for node in world.find_children("*", "CanvasLayer", true, false):
		if not _layers.has(node):
			_layers[node] = (node as CanvasLayer).visible
		(node as CanvasLayer).visible = false
	for node: Node3D in [world.destination_marker, world.target_marker]:
		node.visible = false
	for label in world.find_children("*", "Label3D", true, false):  # names of what lies on the ground
		(label as Label3D).visible = false
	for node in world.guide.find_children("*", "Node3D", true, false):
		(node as Node3D).visible = false
	for view: Node3D in world.views.values():
		if _scene.get("marks", false):
			continue
		if view._bar != null:
			view._bar.visible = false
		if view._ring != null:
			view._ring.visible = false
		for label in view.find_children("*", "Label3D", true, false):
			(label as Label3D).visible = false
		for badge in view.find_children("*", "Sprite3D", true, false):
			(badge as Sprite3D).visible = false
		for part in view.find_children("*", "GeometryInstance3D", true, false):
			(part as GeometryInstance3D).material_overlay = null
