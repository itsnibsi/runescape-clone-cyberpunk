extends Node3D
## Walking about in a set on the workbench, to try a place with the game's camera before any of it is in the game.
## A set offers it with `"walk": {"start": [east, south], "size": [w, d], "blocked": [[x0, z0, x1, z1], ...]}`.
## It may also give how the camera starts (`yaw` in degrees, `distance`), how far up it looks when zoomed in
## (`look_up_pitch` in degrees, `look_up_height` in metres) and `keep`, the items the cutaway never sinks.
## Left click walks there; W A S D, the arrows or a middle or right drag turn the camera; scroll zooms. Two ideas can be
## switched off to compare: the cutaway (X) and tilting up as you zoom in (T). R walks or runs.

const CameraRig := preload("res://scripts/camera_rig.gd")
const WholeCutaway := preload("res://scripts/whole_cutaway.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## Metres a second: the game's tile every beat, and running at twice that.
const WALK_SPEED := 1.67
const RUN_SPEED := 3.33
## Zoomed right in, the camera drops to near the street and looks up; by this distance it is back to the player's tilt.
const LOOK_UP_PITCH := -0.25
const LOOK_UP_BY := 16.0
var yaw := 0.0
var pitch := deg_to_rad(52.0)
var distance := 14.0
var cutaway := true
var look_up := true
var running := true
var _up_pitch := LOOK_UP_PITCH
var _up_height := 2.4

var _camera: Camera3D
var _hero: Node3D
var _animation: AnimationPlayer
var _grid := AStarGrid2D.new()
var _path: Array[Vector2] = []
var _cut := WholeCutaway.new()
var _marker := MeshInstance3D.new()
var _label := Label.new()

## `set_data` is the set's `walk` entry; `subject` is what stands on the bench; `hero` is the figure that walks.
func start(camera: Camera3D, subject: Node3D, hero: Node3D, set_data: Dictionary) -> void:
	_camera = camera
	_hero = hero
	var found := hero.find_children("*", "AnimationPlayer", true, false)
	_animation = found[0] if not found.is_empty() else null
	var size: Array = set_data.get("size", [64, 64])
	_grid.region = Rect2i(0, 0, int(size[0]), int(size[1]))
	_grid.diagonal_mode = AStarGrid2D.DIAGONAL_MODE_ONLY_IF_NO_OBSTACLES
	_grid.update()
	for box: Array in set_data.get("blocked", []):
		var rect := Rect2(box[0], box[1], box[2] - box[0], box[3] - box[1]).grow(0.3)
		for x in range(floori(rect.position.x), ceili(rect.end.x)):
			for z in range(floori(rect.position.y), ceili(rect.end.y)):
				var cell := Vector2i(x, z)
				if _grid.region.has_point(cell) and rect.has_point(Vector2(x + 0.5, z + 0.5)):
					_grid.set_point_solid(cell)
	var begin: Array = set_data.get("start", [1, 1])
	_hero.position = Vector3(begin[0], 0.15, begin[1])
	yaw = deg_to_rad(set_data.get("yaw", 0.0))
	distance = set_data.get("distance", distance)
	_up_pitch = deg_to_rad(set_data.get("look_up_pitch", rad_to_deg(LOOK_UP_PITCH)))
	_up_height = set_data.get("look_up_height", _up_height)
	var keep: Array = set_data.get("keep", [])
	var parts := subject.get_children()
	for index in parts.size():
		if not keep.has(float(index)):
			_cut.dress(parts[index], Rect2(0, 0, size[0], size[1]).grow(WholeCutaway.NEAR))
	_mark()
	_play("Idle")

## Give the set its own materials back.
func stop() -> void:
	_cut.undress()
	queue_free()

## Walk to a point on the ground, round what is in the way; as near as can be if it cannot be stood on.
func go(to: Vector2) -> void:
	var from := Vector2i(floori(_hero.position.x), floori(_hero.position.z))
	var goal := Vector2i(floori(to.x), floori(to.y))
	if not _grid.region.has_point(from) or not _grid.region.has_point(goal):
		return
	_path.clear()
	for cell: Vector2i in _grid.get_id_path(from, goal, true):
		_path.append(Vector2(cell) + Vector2(0.5, 0.5))
	if not _path.is_empty():
		_path.remove_at(0)
	_marker.visible = not _path.is_empty()
	if _marker.visible:
		_marker.position = Vector3(_path[-1].x, 0.2, _path[-1].y)

func where() -> Vector2:
	return Vector2(_hero.position.x, _hero.position.z)

func _process(delta: float) -> void:
	_step(delta)
	_cut.lower(delta, _camera.position, _hero.position + Vector3.UP * 1.2, cutaway)
	var turn := float(Input.is_physical_key_pressed(KEY_D) or Input.is_physical_key_pressed(KEY_RIGHT)) \
			- float(Input.is_physical_key_pressed(KEY_A) or Input.is_physical_key_pressed(KEY_LEFT))
	var tilt := float(Input.is_physical_key_pressed(KEY_W) or Input.is_physical_key_pressed(KEY_UP)) \
			- float(Input.is_physical_key_pressed(KEY_S) or Input.is_physical_key_pressed(KEY_DOWN))
	yaw += turn * CameraRig.KEY_YAW_SPEED * delta
	pitch = clampf(pitch + tilt * CameraRig.KEY_PITCH_SPEED * delta, CameraRig.MIN_PITCH, CameraRig.MAX_PITCH)
	_aim()

func _step(delta: float) -> void:
	if _path.is_empty():
		return
	var left := (RUN_SPEED if running else WALK_SPEED) * delta
	var at := where()
	var heading := Vector2.ZERO
	while left > 0.0 and not _path.is_empty():
		var next := _path[0]
		var span := at.distance_to(next)
		if span > 0.001:
			heading = next - at
		if span <= left:
			at = next
			left -= span
			_path.remove_at(0)
		else:
			at = at.move_toward(next, left)
			left = 0.0
	_hero.position = Vector3(at.x, 0.15, at.y)
	if heading != Vector2.ZERO:
		_hero.rotation.y = atan2(heading.x, heading.y)
	if _path.is_empty():
		_marker.visible = false
		_play("Idle")
	else:
		_play("Run" if running else "Walk")

func _aim() -> void:
	var share := smoothstep(CameraRig.MIN_DISTANCE, LOOK_UP_BY, distance) if look_up else 1.0
	var angle := lerpf(_up_pitch, pitch, share)
	var pivot := _hero.position + Vector3.UP * lerpf(_up_height, 1.2, share)
	var basis := Basis.from_euler(Vector3(-angle, yaw, 0.0))
	_camera.transform = Transform3D(basis, pivot + basis * Vector3(0.0, 0.0, distance))
	_label.text = "Click to walk. WASD turns, scroll zooms.\nX cutaway: %s    T tilt up close: %s    R %s    V leave\n%d fps" % [
		"on" if cutaway else "off", "on" if look_up else "off", "running" if running else "walking",
		Engine.get_frames_per_second()]

## Whether this point of the world has been cut away with something lowered.
func lowered_at(point: Vector3) -> bool:
	return _cut.lowered_at(point)

func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed:
		match event.button_index:
			MOUSE_BUTTON_WHEEL_UP:
				distance = maxf(distance * 0.9, CameraRig.MIN_DISTANCE)
			MOUSE_BUTTON_WHEEL_DOWN:
				distance = minf(distance * 1.1, CameraRig.MAX_DISTANCE)
			MOUSE_BUTTON_LEFT:
				_click(event.position)
	elif event is InputEventMouseMotion and event.button_mask & (MOUSE_BUTTON_MASK_RIGHT | MOUSE_BUTTON_MASK_MIDDLE):
		yaw -= event.relative.x * CameraRig.MOUSE_SENSITIVITY
		pitch = clampf(pitch + event.relative.y * CameraRig.MOUSE_SENSITIVITY, CameraRig.MIN_PITCH, CameraRig.MAX_PITCH)
	elif event is InputEventKey and event.pressed and not event.echo:
		match event.keycode:
			KEY_X: cutaway = not cutaway
			KEY_T: look_up = not look_up
			KEY_R: running = not running

func _click(at: Vector2) -> void:
	var from := _camera.project_ray_origin(at)
	var way := _camera.project_ray_normal(at)
	var hit: Variant = Plane(Vector3.UP, 0.15).intersects_ray(from, way)
	if hit != null and from.distance_to(hit) < 80.0:
		go(Vector2((hit as Vector3).x, (hit as Vector3).z))

func _play(clip: String) -> void:
	if _animation != null and _animation.has_animation(clip) and _animation.current_animation != clip:
		_animation.get_animation(clip).loop_mode = Animation.LOOP_LINEAR
		_animation.play(clip, 0.15)

func _mark() -> void:
	var ring := TorusMesh.new()
	ring.inner_radius = 0.28
	ring.outer_radius = 0.38
	var paint := StandardMaterial3D.new()
	paint.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	paint.albedo_color = Color(0.95, 0.66, 0.26)
	ring.material = paint
	_marker.mesh = ring
	_marker.visible = false
	add_child(_marker)
	var layer := CanvasLayer.new()
	add_child(layer)
	_label.theme = UiTheme.theme()
	_label.position = Vector2(UiTheme.PAD, UiTheme.PAD)
	_label.add_theme_color_override("font_outline_color", Color.BLACK)
	_label.add_theme_constant_override("outline_size", 4)
	layer.add_child(_label)
