extends Node3D
## The content workbench (`workbench.tscn`, F6): one model, body or set on an empty floor, to be judged before it goes
## into the game. It only looks. What is shown reloads by itself when its files change. Docs: `docs/tech/godot-tools.md`.

## Where the worn models are, under `models/`.
const WORN := "neon/items/"
const Loader := preload("res://scripts/workbench/loader.gd")
const Walk := preload("res://scripts/workbench/walk.gd")
const Life := preload("res://scripts/district/life.gd")
const Builders := preload("res://scripts/workbench/builders.gd")
const Atmosphere := preload("res://scripts/atmosphere.gd")
const CameraRig := preload("res://scripts/camera_rig.gd")
const Character := preload("res://scripts/character.gd")
const Departure := preload("res://scripts/departure_effect.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

enum View { GAME, GREY, SILHOUETTE, WIREFRAME }
const VIEW_NAMES := ["Game light", "Blank grey", "Silhouette", "Wireframe"]
const WireMaterial := preload("res://scripts/wire_material.gd")
const PLAYER_MODEL := "characters/traveller.tscn"
## Writing a subject's path (under `models/`, or a set's file name) into this file puts it on the bench.
const SHOW_FILE := "res://workbench_sets/show.txt"
const POLL_SECONDS := 0.4
const LEAVE_SECONDS := 1.8
## Flying, in metres a second for each metre the camera is from its pivot, and how much faster with Shift.
const FLY_SPEED := 0.9
const FLY_FAST := 3.0

var loader := Loader.new()
var path := ""
## What is on the bench: the subject, or the row of copies of it.
var subject: Node3D
var view := View.GAME
var game_camera := false
var copies := Vector2i.ONE
var spacing := Vector2.ONE
## What went wrong last, shown in red; the last good model stays up.
var problem := ""

var _stage := Node3D.new()
var _camera := Camera3D.new()
var _env: Environment
var _plain_env := Environment.new()
var _sun: DirectionalLight3D
var _plain_sun := DirectionalLight3D.new()
var _world_env := WorldEnvironment.new()
## A set with `"look": "night"` is judged after dark: cold sky, wet ground, only its own lamps warm.
var _night_env := Environment.new()
var _night_moon := DirectionalLight3D.new()
var _grid := MeshInstance3D.new()
var _player: Node3D
var _builders := Builders.new()
var _departure: Node = Departure.new()
var _fingerprint := ""
var _show_text := ""
## Someone walking about in the set, or null.
var _walk: Walk
## What moves in the set, or null.
var _life: Life
var _panel := CanvasLayer.new()
var _poll := 0.0
var _loop_time := 0.0
var _materials := {}
var _wire: ShaderMaterial
var _yaw := 0.6
var _pitch := 0.45
var _distance := 6.0
var _target := Vector3(0, 0.8, 0)

var _list := ItemList.new()
var _filter := LineEdit.new()
var _status := Label.new()
var _view_pick := OptionButton.new()
var _camera_box := CheckBox.new()
var _player_box := CheckBox.new()
var _grid_box := CheckBox.new()
var _body_tools := VBoxContainer.new()
var _clip_pick := OptionButton.new()
var _pause_box := CheckBox.new()
var _scrub := HSlider.new()
var _worn := ItemList.new()
var _loop_box := CheckBox.new()

func _ready() -> void:
	add_child(_stage)
	add_child(_camera)
	_camera.fov = 60.0
	_camera.current = true
	var light: Array = Atmosphere.build()
	_env = light[0]
	_sun = light[1]
	add_child(_sun)
	add_child(_plain_sun)
	_plain_sun.rotation_degrees = Vector3(-48.0, -35.0, 0.0)
	_plain_sun.shadow_enabled = true
	_plain_env.background_mode = Environment.BG_COLOR
	_plain_env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	_plain_env.ambient_light_color = Color.WHITE
	_plain_env.ambient_light_energy = 0.45
	_plain_env.ssao_enabled = true
	add_child(_world_env)
	_build_night()
	var floor_mesh := MeshInstance3D.new()
	var plane := PlaneMesh.new()
	plane.size = Vector2(400, 400)
	var floor_paint := StandardMaterial3D.new()
	floor_paint.albedo_color = Color(0.30, 0.29, 0.28)
	floor_paint.roughness = 1.0
	plane.material = floor_paint
	floor_mesh.mesh = plane
	floor_mesh.position.y = -0.01
	floor_mesh.name = "Floor"
	add_child(floor_mesh)
	add_child(_grid)
	add_child(_departure)
	_player = Character.new()
	_player.setup(PLAYER_MODEL)
	add_child(_player)
	add_child(_builders)
	_builders.started.connect(func(what: String) -> void: _say("Building %s..." % what))
	_builders.finished.connect(_on_built)
	_build_panel()
	set_view(View.GAME)
	_show_text = FileAccess.get_file_as_string(SHOW_FILE)
	var first := _named(_show_text)
	if first.is_empty() and not Loader.subjects().is_empty():
		first = Loader.subjects()[0]
	if not first.is_empty():
		show_subject(first)
	_from_command_line()

## Look without a hand on the mouse: `-- --set=megacity.json [--view=east,south,yaw,pitch,distance] [--up=metres]
## [--shot=<absolute.png>] [--after=<seconds>]`. With `--shot` the panel is put away, a frame is saved and the bench closes.
func _from_command_line() -> void:
	var shot := ""
	var view_from: PackedFloat64Array = []
	var up := 0.0
	var walking := false
	var walk_to := PackedFloat64Array()
	var after := 0.0
	for arg: String in OS.get_cmdline_user_args():
		if arg == "--walk":
			walking = true
		if arg.begins_with("--walk-to="):
			walk_to = arg.trim_prefix("--walk-to=").split_floats(",")
		if arg.begins_with("--set="):
			var wanted := _named(arg.trim_prefix("--set="))
			if not wanted.is_empty():
				show_subject(wanted)
		if arg.begins_with("--view="):
			view_from = arg.trim_prefix("--view=").split_floats(",")
		if arg.begins_with("--up="):
			up = arg.trim_prefix("--up=").to_float()
		if arg.begins_with("--shot="):
			shot = arg.trim_prefix("--shot=")
		if arg.begins_with("--after="):
			after = arg.trim_prefix("--after=").to_float()
	if view_from.size() == 5:
		_target = Vector3(view_from[0], up, view_from[1])
		_yaw = deg_to_rad(view_from[2])
		_pitch = deg_to_rad(view_from[3])
		_distance = view_from[4]
	if walking:
		set_walking(true)
		if _walk != null and view_from.size() == 5:
			_walk.yaw = _yaw
			_walk.pitch = _pitch
			_walk.distance = _distance
		if _walk != null and walk_to.size() == 2:
			_walk.go(Vector2(walk_to[0], walk_to[1]))
	if not shot.is_empty():
		_shoot(shot, maxf(after, 7.0 if walk_to.size() == 2 else 2.5))

## Set the set moving, if it says what moves in it.
func _enliven() -> void:
	if _life != null:
		_life.queue_free()
		_life = null
	if path.get_extension() != "json":
		return
	var data: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	if not data is Dictionary or not data.get("life") is Dictionary:
		return
	_life = Life.new()
	_stage.add_child(_life)
	_life.start(data.life, func(model: String) -> Node3D:
		return loader.build(Loader.MODELS + "city/%s.glb" % model), _camera)

## Walk in the set on the bench, if it says where one may (see `walk.gd`), or stop walking.
func set_walking(on: bool) -> void:
	if _walk != null:
		_walk.stop()
		_walk = null
		if _life != null:
			_life.people = Callable()
			_life.hidden_at = Callable()
		_player.visible = _player_box.button_pressed
		_grid.visible = _grid_box.button_pressed
		_panel.visible = true
	if not on or subject == null or path.get_extension() != "json":
		return
	var data: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	if not data is Dictionary or not data.get("walk") is Dictionary:
		_say("This set has nowhere to walk")
		return
	get_viewport().gui_release_focus()
	_panel.visible = false
	_grid.visible = false
	_player.visible = true
	_walk = Walk.new()
	add_child(_walk)
	_walk.start(_camera, subject, _player, data.walk)
	if _life != null:
		_life.people = func() -> Array: return [_player.position]
		_life.hidden_at = _walk.lowered_at

func _shoot(to: String, after: float) -> void:
	for child: Node in get_children():
		if child is CanvasLayer:
			child.visible = false
	_player.visible = _walk != null
	_grid.visible = false
	await get_tree().create_timer(after).timeout
	if _walk != null:
		print("WORKBENCH_WALK:at %s, %d fps" % [_walk.where(), Engine.get_frames_per_second()])
	await RenderingServer.frame_post_draw
	var error := get_viewport().get_texture().get_image().save_png(to)
	print("WORKBENCH_SHOT:%s %s" % [to, error_string(error)])
	get_tree().quit(0 if error == OK else 1)

func _exit_tree() -> void:
	Engine.time_scale = 1.0

## Put `subject_path` on the bench. False (and `problem` says why) if it cannot be built; what was there stays.
func show_subject(subject_path: String, keep_camera := false) -> bool:
	var made: Node3D
	if copies == Vector2i.ONE or subject_path != path:
		if subject_path != path:
			copies = Vector2i.ONE
		made = loader.build(subject_path)
	else:
		made = Node3D.new()
		for x in copies.x:
			for z in copies.y:
				var copy := loader.build(subject_path)
				if copy == null:
					made.free()
					made = null
					break
				copy.position = Vector3(x * spacing.x, 0.0, -z * spacing.y)
				made.add_child(copy)
			if made == null:
				break
	var changed := subject_path != path
	path = subject_path
	_fingerprint = _fingerprint_of(path)
	if made == null:
		problem = loader.error
		_say(problem)
		return false
	problem = ""
	_departure.cancel()
	set_walking(false)
	if subject != null:
		_stage.remove_child(subject)
		subject.queue_free()
	subject = made
	_stage.add_child(subject)
	_enliven()
	_materials.clear()
	set_view(view)
	_paint()
	var box := bounds()
	_player.position = Vector3(box.position.x - 0.9, 0.0, box.end.z)
	_draw_grid(box)
	if not keep_camera:
		frame()
	if changed:
		_fill_body_tools()
	else:
		_dress()
		play_clip(_clip_pick.selected)
	_say(path.trim_prefix("res://"))
	return true

## Stand `x` by `z` copies of the subject, `step` metres apart.
func set_copies(count: Vector2i, step: Vector2) -> void:
	copies = count
	spacing = step
	show_subject(path)

func _build_night() -> void:
	_night_env.background_mode = Environment.BG_COLOR
	_night_env.background_color = Color.html("#1B2530")
	_night_env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	_night_env.ambient_light_color = Color.html("#5a6f8c")
	_night_env.ambient_light_energy = 0.75
	_night_env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	_night_env.ssao_enabled = true
	_night_env.ssr_enabled = true
	_night_env.glow_enabled = true
	_night_env.glow_intensity = 0.9
	_night_env.glow_hdr_threshold = 0.9
	_night_env.fog_enabled = true
	_night_env.fog_mode = Environment.FOG_MODE_DEPTH
	_night_env.fog_light_color = Color.html("#2E3B47")
	_night_env.fog_depth_begin = 120.0
	_night_env.fog_depth_end = 650.0
	_night_env.fog_density = 0.85
	add_child(_night_moon)
	_night_moon.rotation_degrees = Vector3(-52.0, -30.0, 0.0)
	_night_moon.light_color = Color.html("#9fb4d6")
	_night_moon.light_energy = 0.5
	_night_moon.shadow_enabled = true

func _is_night() -> bool:
	if path.get_extension() != "json":
		return false
	var data: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	return data is Dictionary and data.get("look", "") == "night"

func set_view(which: View) -> void:
	view = which
	_view_pick.select(which)
	var game := which == View.GAME
	var night := game and _is_night()
	_world_env.environment = _night_env if night else (_env if game else _plain_env)
	_sun.visible = game and not night
	_night_moon.visible = night
	_plain_sun.visible = not game
	_plain_env.background_color = Color(0.82, 0.80, 0.76) if which == View.SILHOUETTE else Color(0.20, 0.20, 0.21)
	get_node("Floor").visible = which != View.SILHOUETTE and not night
	_paint()

## The space the subject's meshes take up.
func bounds() -> AABB:
	var box := AABB()
	var first := true
	if subject == null:
		return box
	for mesh: MeshInstance3D in subject.find_children("*", "MeshInstance3D", true, false):
		if mesh.mesh == null or not mesh.is_visible_in_tree():
			continue
		var part: AABB = mesh.global_transform * mesh.get_aabb()
		box = part if first else box.merge(part)
		first = false
	return box

func frame() -> void:
	var box := bounds()
	_target = box.get_center()
	var opening := _opening_view()
	if opening.size() == 5 and not game_camera:
		_target = Vector3(opening[0], 0.0, opening[1])
		_yaw = deg_to_rad(opening[2])
		_pitch = deg_to_rad(opening[3])
		_distance = opening[4]
		return
	if game_camera:
		_target.y = 0.0
		_pitch = deg_to_rad(52.0)
		_distance = 14.0
	else:
		_distance = maxf(box.size.length() * 1.3, 2.5)

## Where a set asks to be seen from, as `"view": [east, south, yaw, pitch, distance]`, or nothing.
func _opening_view() -> Array:
	if path.get_extension() != "json":
		return []
	var data: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	var wanted: Variant = data.get("view", []) if data is Dictionary else []
	return wanted if wanted is Array else []

## Look for changed files once. Called on a timer; the smoke test calls it directly.
func poll() -> void:
	_builders.poll()
	var text := FileAccess.get_file_as_string(SHOW_FILE)
	if text != _show_text:
		_show_text = text
		var wanted := _named(text)
		if not wanted.is_empty():
			show_subject(wanted)
			_fill_list()
			return
	if not path.is_empty() and _fingerprint_of(path) != _fingerprint:
		show_subject(path, true)

func _named(text: String) -> String:
	var name := text.strip_edges()
	if name.is_empty():
		return ""
	for found in Loader.subjects():
		if found == name or found == Loader.MODELS + name or found == Loader.SETS + name:
			return found
	return ""

func _fingerprint_of(subject_path: String) -> String:
	var parts := PackedStringArray()
	for file in Loader.files_of(subject_path):
		parts.append(FileAccess.get_md5(file) if FileAccess.file_exists(file) else "gone")
	return "|".join(parts)

func _on_built(what: String, error: String) -> void:
	if error.is_empty():
		_say("Built %s" % what)
		_fill_list()
	else:
		problem = "%s failed, showing the last good one:\n%s" % [what, error]
		_say(problem)

func _paint() -> void:
	if subject == null:
		return
	var roots: Array[Node] = [subject, _player]
	for root in roots:
		for mesh: MeshInstance3D in root.find_children("*", "MeshInstance3D", true, false):
			if not _materials.has(mesh):
				_materials[mesh] = mesh.material_override
			match view:
				View.GAME: mesh.material_override = _materials[mesh]
				View.GREY: mesh.material_override = _flat(Color(0.62, 0.62, 0.60), false)
				View.SILHOUETTE: mesh.material_override = _flat(Color(0.06, 0.06, 0.06), true)
				View.WIREFRAME: mesh.material_override = _wireframe()
		for particles: Node in root.find_children("*", "CPUParticles3D", true, false):
			(particles as Node3D).visible = view == View.GAME

func _wireframe() -> ShaderMaterial:
	if _wire == null:
		_wire = WireMaterial.make()
	return _wire

func _flat(colour: Color, unshaded: bool) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.albedo_color = colour
	material.roughness = 0.95
	if unshaded:
		material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	return material

## Tile lines around the subject, with the tiles it covers outlined in amber. A tile's middle is on whole metres.
func _draw_grid(box: AABB) -> void:
	var lines := ImmediateMesh.new()
	var x0 := floorf(box.position.x + 0.5) - 0.5
	var x1 := ceilf(box.end.x - 0.5) + 0.5
	var z0 := floorf(box.position.z + 0.5) - 0.5
	var z1 := ceilf(box.end.z - 0.5) + 0.5
	lines.surface_begin(Mesh.PRIMITIVE_LINES)
	var add := func(a: Vector2, b: Vector2, colour: Color) -> void:
		lines.surface_set_color(colour)
		lines.surface_add_vertex(Vector3(a.x, 0.005, a.y))
		lines.surface_set_color(colour)
		lines.surface_add_vertex(Vector3(b.x, 0.005, b.y))
	var faint := Color(0.5, 0.5, 0.5, 0.35)
	for i in range(-6, int(x1 - x0) + 7):
		add.call(Vector2(x0 + i, z0 - 6), Vector2(x0 + i, z1 + 6), faint)
	for i in range(-6, int(z1 - z0) + 7):
		add.call(Vector2(x0 - 6, z0 + i), Vector2(x1 + 6, z0 + i), faint)
	var amber := Color(0.95, 0.66, 0.26)
	var corners := [Vector2(x0, z0), Vector2(x1, z0), Vector2(x1, z1), Vector2(x0, z1)]
	for i in 4:
		add.call(corners[i], corners[(i + 1) % 4], amber)
	lines.surface_end()
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.vertex_color_use_as_albedo = true
	material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	_grid.mesh = lines
	_grid.material_override = material

func _process(delta: float) -> void:
	_poll += delta / Engine.time_scale
	# Not while walking: reading a big set's files over again would be felt in the step.
	if _poll >= POLL_SECONDS and _walk == null:
		_poll = 0.0
		poll()
	if _walk == null:
		_fly(delta / Engine.time_scale)
		var tilt := Basis.from_euler(Vector3(-_pitch, _yaw, 0.0))
		_camera.transform = Transform3D(tilt, _target + tilt * Vector3(0.0, 0.0, _distance))
	var player := _animation_player()
	if player != null and not _pause_box.button_pressed and player.current_animation_length > 0.0:
		_scrub.set_value_no_signal(player.current_animation_position / player.current_animation_length)
	if _loop_box.button_pressed and subject != null:
		var before := _loop_time
		_loop_time = fmod(_loop_time + delta, LEAVE_SECONDS + 2.2)
		if _loop_time < before or before == 0.0:
			leave()
		elif before < LEAVE_SECONDS + 0.6 and _loop_time >= LEAVE_SECONDS + 0.6:
			arrive()

## W A S D fly the way the camera looks, E and Q go up and down. The orbit's pivot comes along.
func _fly(seconds: float) -> void:
	var focused := get_viewport().gui_get_focus_owner()
	if focused is LineEdit or Input.is_key_pressed(KEY_CTRL):
		return
	var held := func(key: Key) -> float: return float(Input.is_physical_key_pressed(key))
	var move := Vector3(held.call(KEY_D) - held.call(KEY_A), 0.0, held.call(KEY_S) - held.call(KEY_W))
	var lift: float = held.call(KEY_E) - held.call(KEY_Q)
	if move == Vector3.ZERO and lift == 0.0:
		return
	var way: Vector3 = Basis.from_euler(Vector3(-_pitch, _yaw, 0.0)) * move + Vector3.UP * lift
	var fast := FLY_FAST if Input.is_key_pressed(KEY_SHIFT) else 1.0
	_target += way.limit_length(1.0) * maxf(_distance, 3.0) * FLY_SPEED * fast * seconds

func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo and event.keycode == KEY_V:
		set_walking(_walk == null)
		return
	if _walk != null:
		return
	if event is InputEventMouseButton and event.pressed:
		get_viewport().gui_release_focus()
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			_distance = maxf(_distance * 0.9, 0.5)
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			_distance = minf(_distance * 1.1, 500.0)
	elif event is InputEventMouseMotion:
		if event.button_mask & MOUSE_BUTTON_MASK_LEFT:
			_yaw -= event.relative.x * 0.006
			var low := CameraRig.MIN_PITCH if game_camera else -0.1
			var high := CameraRig.MAX_PITCH if game_camera else 1.5
			_pitch = clampf(_pitch + event.relative.y * 0.006, low, high)
		elif event.button_mask & (MOUSE_BUTTON_MASK_RIGHT | MOUSE_BUTTON_MASK_MIDDLE):
			var basis := _camera.global_transform.basis
			_target += (-basis.x * event.relative.x + basis.y * event.relative.y) * _distance * 0.0016
	elif event is InputEventKey and event.pressed and not event.echo:
		match event.keycode:
			KEY_1: set_view(View.GAME)
			KEY_2: set_view(View.GREY)
			KEY_3: set_view(View.SILHOUETTE)
			KEY_4: set_view(View.WIREFRAME)
			KEY_F: frame()
			KEY_C: _camera_box.button_pressed = not _camera_box.button_pressed
			KEY_P: _player_box.button_pressed = not _player_box.button_pressed
			KEY_G: _grid_box.button_pressed = not _grid_box.button_pressed

# Bodies: clips and what they wear.

func _animation_player() -> AnimationPlayer:
	if subject == null or not subject is Character:
		return null
	var found := subject.find_children("*", "AnimationPlayer", true, false)
	return found[0] if not found.is_empty() else null

## The clips the subject can play: a person's animations, or a creature's three gaits.
func clips() -> PackedStringArray:
	var player := _animation_player()
	if player != null:
		return player.get_animation_list()
	if subject is Character and not subject.still:
		return PackedStringArray(Character.CLIPS)
	return PackedStringArray()

func play_clip(index: int) -> void:
	var names := clips()
	if index < 0 or index >= names.size():
		return
	var player := _animation_player()
	if player == null:
		subject.play(index)
		return
	player.get_animation(names[index]).loop_mode = Animation.LOOP_LINEAR
	player.play(names[index])
	if _pause_box.button_pressed:
		player.pause()

func _fill_body_tools() -> void:
	_body_tools.visible = subject is Character
	_clip_pick.clear()
	for clip in clips():
		_clip_pick.add_item(clip)
	var idle := clips().find("Idle")
	if idle >= 0:
		_clip_pick.select(idle)
	_worn.deselect_all()
	_worn.visible = _animation_player() != null

func _dress() -> void:
	if _animation_player() == null:
		return
	var models: Array = []
	for index in _worn.get_selected_items():
		models.append(WORN + _worn.get_item_text(index))
	subject.wear(models)
	_materials.clear()
	_paint()

# Effects.

func leave() -> void:
	if subject != null:
		_departure.start(subject, _env, LEAVE_SECONDS)

func arrive() -> void:
	if subject != null:
		_departure.arrive(subject)

# The panel.

func _build_panel() -> void:
	add_child(_panel)
	var frame_box := PanelContainer.new()
	frame_box.theme = UiTheme.theme()
	frame_box.anchor_bottom = 1.0
	frame_box.offset_right = 330.0
	_panel.add_child(frame_box)
	var column := VBoxContainer.new()
	frame_box.add_child(column)
	_filter.placeholder_text = "Find a model..."
	_filter.text_changed.connect(func(_text: String) -> void: _fill_list())
	column.add_child(_filter)
	_list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_list.allow_search = false  # or W, A, S and D would jump to another model
	_list.item_selected.connect(func(index: int) -> void: show_subject(_list.get_item_metadata(index)))
	column.add_child(_list)
	_fill_list()

	for name: String in VIEW_NAMES:
		_view_pick.add_item(name)
	_view_pick.item_selected.connect(func(index: int) -> void: set_view(index as View))
	column.add_child(_view_pick)
	_check(column, _camera_box, "Game camera  (C)", false, func(on: bool) -> void:
		game_camera = on
		frame())
	_check(column, _player_box, "Player for scale  (P)", true, func(on: bool) -> void: _player.visible = on)
	_check(column, _grid_box, "Tiles  (G)", true, func(on: bool) -> void: _grid.visible = on)

	_heading(column, "Copies: across, deep, metres apart")
	var row := HBoxContainer.new()
	column.add_child(row)
	var fields: Array[SpinBox] = []
	for spec: Array in [[1, 60, 1, 1], [1, 60, 1, 1], [0.25, 40, 0.25, 1]]:
		var field := SpinBox.new()
		field.min_value = spec[0]
		field.max_value = spec[1]
		field.step = spec[2]
		field.value = spec[3]
		field.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(field)
		fields.append(field)
	for field in fields:
		field.value_changed.connect(func(_value: float) -> void:
			set_copies(Vector2i(int(fields[0].value), int(fields[1].value)), Vector2.ONE * fields[2].value))

	column.add_child(_body_tools)
	_heading(_body_tools, "Animation")
	_clip_pick.item_selected.connect(play_clip)
	_body_tools.add_child(_clip_pick)
	_check(_body_tools, _pause_box, "Pause, to scrub", false, func(on: bool) -> void:
		var player := _animation_player()
		if player == null:
			return
		if on:
			player.pause()
		else:
			player.play())
	_scrub.max_value = 1.0
	_scrub.step = 0.001
	_scrub.value_changed.connect(func(value: float) -> void:
		var player := _animation_player()
		if player != null and not player.assigned_animation.is_empty():
			_pause_box.button_pressed = true
			player.seek(value * player.get_animation(player.assigned_animation).length, true))
	_body_tools.add_child(_scrub)
	_worn.select_mode = ItemList.SELECT_TOGGLE
	_worn.allow_search = false
	_worn.custom_minimum_size.y = 110.0
	for file in DirAccess.get_files_at(Loader.MODELS + WORN):
		if file.begins_with("worn_") and file.get_extension() == "tscn":
			_worn.add_item(file)
	_worn.multi_selected.connect(func(_index: int, _on: bool) -> void: _dress())
	_body_tools.add_child(_worn)
	_body_tools.visible = false

	_heading(column, "Speed")
	var speed := HSlider.new()
	speed.min_value = 0.1
	speed.max_value = 2.0
	speed.step = 0.05
	speed.value = 1.0
	speed.value_changed.connect(func(value: float) -> void: Engine.time_scale = value)
	column.add_child(speed)
	_heading(column, "Departure effect")
	var effects := HBoxContainer.new()
	column.add_child(effects)
	for entry: Array in [["Leave", leave], ["Arrive", arrive]]:
		var button := Button.new()
		button.text = entry[0]
		button.pressed.connect(entry[1])
		effects.add_child(button)
	_check(effects, _loop_box, "Loop", false, func(on: bool) -> void:
		_loop_time = 0.0
		if not on:
			_departure.cancel())

	_status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_status.custom_minimum_size = Vector2(300, 60)
	column.add_child(_status)
	var hint := Label.new()
	hint.text = "WASD to fly, E and Q up and down, Shift faster. Drag to orbit, right-drag to move, scroll to zoom, F to frame. V walks in a set that allows it."
	hint.theme_type_variation = &"Note"
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.custom_minimum_size.x = 300
	column.add_child(hint)

func _check(parent: Node, box: CheckBox, text: String, on: bool, toggled: Callable) -> void:
	box.text = text
	box.button_pressed = on
	box.toggled.connect(toggled)
	parent.add_child(box)

func _heading(parent: Node, text: String) -> void:
	var label := Label.new()
	label.text = text
	label.theme_type_variation = &"Note"
	parent.add_child(label)

func _fill_list() -> void:
	_list.clear()
	var wanted := _filter.text.to_lower()
	for found in Loader.subjects():
		var label := found.trim_prefix(Loader.MODELS)
		if found.begins_with(Loader.SETS):
			label = "set: " + found.get_file().get_basename()
		if not wanted.is_empty() and not wanted in label.to_lower():
			continue
		var index := _list.add_item(label)
		_list.set_item_metadata(index, found)
		if found == path:
			_list.select(index)

func _say(text: String) -> void:
	_status.text = text
	_status.modulate = Color(1.0, 0.45, 0.4) if not problem.is_empty() else Color.WHITE
