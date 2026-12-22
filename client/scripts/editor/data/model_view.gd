extends SubViewportContainer
## A model by itself, on a floor of tiles. Drag turns it, the wheel comes nearer.

const People := preload("res://scripts/editor/people.gd")
const Models := preload("res://scripts/models.gd")

var _view := SubViewport.new()
var _camera := Camera3D.new()
var _stage := Node3D.new()
var _model := ""
var _angle := 0.7
var _lift := 0.5
var _near := 1.0
var _middle := Vector3.ZERO
var _across := 2.0

func _init() -> void:
	stretch = true
	mouse_default_cursor_shape = Control.CURSOR_DRAG
	_view.own_world_3d = true
	_view.transparent_bg = true
	_view.msaa_3d = Viewport.MSAA_4X
	add_child(_view)
	var env := WorldEnvironment.new()
	env.environment = Environment.new()
	env.environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.environment.ambient_light_color = Color(0.72, 0.77, 0.88)
	env.environment.ambient_light_energy = 0.8
	_view.add_child(env)
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-50.0, -35.0, 0.0)
	sun.light_energy = 1.2
	_view.add_child(sun)
	_view.add_child(_stage)
	_camera.projection = Camera3D.PROJECTION_ORTHOGONAL
	_view.add_child(_camera)

func show_model(model: String, flipped := false) -> void:
	var wanted := model + (" flipped" if flipped else "")
	if wanted == _model:
		return
	_model = wanted
	_near = 1.0
	for old: Node in _stage.get_children():
		_stage.remove_child(old)
		old.queue_free()
	var scene := Models.scene(model)
	if scene == null:
		return
	var node: Node3D = People.make(model) if People.is_person(model) else scene.instantiate() as Node3D
	if node == null:
		return
	if flipped:
		Models.flip(node, 1)
	_stage.add_child(node)
	var box := AABB()
	for part: Node in node.find_children("*", "VisualInstance3D", true, false) + [node]:
		if part is GeometryInstance3D and part.is_visible_in_tree():
			var here: AABB = part.global_transform * part.get_aabb()
			box = here if box.size == Vector3.ZERO else box.merge(here)
	_middle = box.get_center()
	_across = maxf(box.size.length(), 0.2)
	_aim()

func _aim() -> void:
	var from := Vector3(sin(_angle) * cos(_lift), sin(_lift), cos(_angle) * cos(_lift))
	_camera.position = _middle + from * (_across + 4.0)
	_camera.look_at(_middle)
	_camera.size = _across * _near

func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion and event.button_mask & MOUSE_BUTTON_MASK_LEFT:
		_angle -= event.relative.x * 0.012
		_lift = clampf(_lift + event.relative.y * 0.01, -0.2, 1.5)
		_aim()
	elif event is InputEventMouseButton and event.pressed and event.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]:
		_near = clampf(_near * (0.88 if event.button_index == MOUSE_BUTTON_WHEEL_UP else 1.14), 0.1, 3.0)
		_aim()
		accept_event()
