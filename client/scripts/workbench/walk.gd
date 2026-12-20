extends Node3D
## Walking about in a set on the workbench, to try a place with the game's camera before any of it is in the game.
## A set offers it with `"walk": {"start": [east, south], "size": [w, d], "blocked": [[x0, z0, x1, z1], ...]}`.
## Left click walks there; W A S D, the arrows or a middle or right drag turn the camera; scroll zooms. Two ideas can be
## switched off to compare: the cutaway (X) and tilting up as you zoom in (T). R walks or runs.

const CameraRig := preload("res://scripts/camera_rig.gd")
const Cutaway := preload("res://scripts/workbench/walk_cutaway.gdshader")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## Metres a second: the game's tile every beat, and running at twice that.
const WALK_SPEED := 1.67
const RUN_SPEED := 3.33
## Zoomed right in, the camera drops to near the street and looks up; by this distance it is back to the player's tilt.
const LOOK_UP_PITCH := -0.25
const LOOK_UP_BY := 16.0
## What is left standing of something in the way: the street level, with its shops.
const LOWERED := 4.5
## How far round the line of sight things are in the way, and how fast they go down and come back.
const CLEAR_ROUND := 5.0
const CUT_SPEED := 7.0
## Only what stands within this of the walkable ground can ever be in the way; the skyline keeps its own materials.
## (It also keeps the renderer's per-object values within its limit.)
const NEAR := 40.0

var yaw := 0.0
var pitch := deg_to_rad(52.0)
var distance := 14.0
var cutaway := true
var look_up := true
var running := true

var _camera: Camera3D
var _hero: Node3D
var _animation: AnimationPlayer
var _grid := AStarGrid2D.new()
var _path: Array[Vector2] = []
var _materials := {}
var _dressed: Array[MeshInstance3D] = []
## One entry for each object of the set that reaches above the street level: its box, its meshes, its cut height.
var _tall: Array[Dictionary] = []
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
	_dress(subject, Rect2(0, 0, size[0], size[1]).grow(NEAR))
	_mark()
	_play("Idle")

## Give the set its own materials back.
func stop() -> void:
	for mesh in _dressed:
		if is_instance_valid(mesh):
			for surface in mesh.mesh.get_surface_count():
				mesh.set_surface_override_material(surface, null)
	_dressed.clear()
	_tall.clear()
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
	_lower(delta)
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
	var angle := lerpf(LOOK_UP_PITCH, pitch, share)
	var pivot := _hero.position + Vector3.UP * lerpf(2.4, 1.2, share)
	var basis := Basis.from_euler(Vector3(-angle, yaw, 0.0))
	_camera.transform = Transform3D(basis, pivot + basis * Vector3(0.0, 0.0, distance))
	for material: ShaderMaterial in _materials.values():
		material.set_shader_parameter("hero", _hero.position + Vector3.UP * 1.2)
		material.set_shader_parameter("cut", cutaway)
	_label.text = "Click to walk. WASD turns, scroll zooms.\nX cutaway: %s    T tilt up close: %s    R %s    V leave\n%d fps" % [
		"on" if cutaway else "off", "on" if look_up else "off", "running" if running else "walking",
		Engine.get_frames_per_second()]

## Whether this point of the world has been cut away with something lowered.
func lowered_at(point: Vector3) -> bool:
	for object: Dictionary in _tall:
		var box: AABB = object.box
		if object.height < point.y and box.grow(0.5).has_point(point):
			return true
	return false

## Lower what stands between the camera and the walker, whole objects at a time, and raise what no longer does.
func _lower(delta: float) -> void:
	var eye := _camera.position
	var chest := _hero.position + Vector3.UP * 1.2
	var across := Vector2(eye.x - chest.x, eye.z - chest.z).orthogonal().normalized() * CLEAR_ROUND
	# Looking along the street (camera near the ground) the buildings are the view and stay.
	var wanted := cutaway and eye.y > 7.0
	var share := 1.0 - exp(-CUT_SPEED * delta)
	for object: Dictionary in _tall:
		var box: AABB = object.box
		var blocks := false
		if wanted:
			for aside: float in [-1.0, -0.5, 0.0, 0.5, 1.0]:
				var shift := Vector3(across.x, 0.0, across.y) * aside
				if box.intersects_segment(chest + shift, eye + shift) != null:
					blocks = true
					break
			blocks = blocks or box.has_point(eye)
		var goal: float = LOWERED if blocks else box.end.y + 1.0
		var height: float = lerpf(object.height, goal, share)
		if absf(height - object.height) < 0.001:
			continue
		object.height = height
		for mesh: MeshInstance3D in object.meshes:
			mesh.set_instance_shader_parameter("cut_height", height if height < box.end.y + 0.5 else 1000.0)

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

## Swap the surfaces near the walk for the cutaway shader, one material for each look (models of a kit share their
## names), and note which objects are tall enough to hide someone. The ground and the wires run the length of the set and
## are never in the way.
func _dress(subject: Node3D, near: Rect2) -> void:
	for part: Node in subject.get_children():
		var meshes := part.find_children("*", "MeshInstance3D", true, false)
		var box := AABB()
		for i in meshes.size():
			var mesh := meshes[i] as MeshInstance3D
			var own: AABB = mesh.global_transform * mesh.get_aabb()
			box = own if i == 0 else box.merge(own)
		if meshes.is_empty() or not near.intersects(Rect2(box.position.x, box.position.z, box.size.x, box.size.z)):
			continue
		for mesh: MeshInstance3D in meshes:
			if mesh.mesh == null:
				continue
			for surface in mesh.mesh.get_surface_count():
				var source := mesh.get_active_material(surface) as BaseMaterial3D
				if source == null:
					continue
				var key := source.resource_name if not source.resource_name.is_empty() else str(source.get_instance_id())
				if not _materials.has(key):
					_materials[key] = _cutaway_of(source)
				mesh.set_surface_override_material(surface, _materials[key])
			_dressed.append(mesh)
		if box.end.y <= LOWERED + 0.5 or (box.size.x > 100.0 and box.size.z > 80.0):
			continue
		for mesh: MeshInstance3D in meshes:
			mesh.set_instance_shader_parameter("whole_height", box.end.y)
		_tall.append({"box": box, "meshes": meshes, "height": box.end.y + 1.0})

func _cutaway_of(source: BaseMaterial3D) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = Cutaway
	material.set_shader_parameter("tint", source.albedo_color)
	material.set_shader_parameter("rough", source.roughness)
	if source.albedo_texture != null:
		material.set_shader_parameter("albedo_map", source.albedo_texture)
	if source.emission_enabled:
		material.set_shader_parameter("glow", source.emission_energy_multiplier)
		var textured := source.emission_texture != null
		# A glTF light map is multiplied by its colour; a map with no colour of its own shines as painted.
		var colour := source.emission
		if textured and colour.get_luminance() < 0.01:
			colour = Color.WHITE
		material.set_shader_parameter("glow_colour", colour)
		if textured:
			material.set_shader_parameter("light_map", source.emission_texture)
	return material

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
