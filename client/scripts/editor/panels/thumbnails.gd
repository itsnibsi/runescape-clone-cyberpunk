extends Node
## Pictures of models for the palette: rendered once in a `SubViewport`, a few a frame, and kept in
## `user://editor_thumbs/`, keyed by the model and when its file last changed. Without a renderer (headless) there are
## none and the palette shows names.

signal ready_for(model: String, texture: Texture2D)

const People := preload("res://scripts/editor/people.gd")
const Models := preload("res://scripts/models.gd")
const DIR := "user://editor_thumbs/"
const SIZE := 96
## The model is rendered larger and scaled down, which is the cheapest way to smooth its edges.
const RENDER := 192
const BLOCK := Color("9a8f7c")

var cache_dir := DIR
var _textures := {}  # model -> Texture2D, or null for one that cannot be pictured
var _queue: Array[String] = []
var _queued := {}
var _busy := false
var _view: SubViewport
var _camera: Camera3D
var _stage: Node3D

static func can_render() -> bool:
	return DisplayServer.get_name() != "headless"

## The picture of `model` if it is ready; else null, and `ready_for` follows.
func get_thumb(model: String) -> Texture2D:
	if _textures.has(model):
		return _textures[model]
	if model.is_empty() or _queued.has(model):
		return null
	var path := path_of(model)
	if FileAccess.file_exists(path):
		var image := Image.load_from_file(path)
		# One with nothing in it (a render that failed) is made again.
		if image != null and not image.is_invisible():
			_textures[model] = ImageTexture.create_from_image(image)
			return _textures[model]
	if can_render():
		_queued[model] = true
		_queue.append(model)
		set_process(true)
	return null

func path_of(model: String) -> String:
	var source := Models.DIR + model
	var stamp := FileAccess.get_modified_time(source) if FileAccess.file_exists(source) else 0
	return cache_dir + ("dressed_" if People.is_person(model) else "") + "%s_%d.png" % [model.get_basename().replace("/", "_"), stamp]

## Drop what is waiting, when the palette shows something else.
func forget_queue() -> void:
	_queue.clear()
	_queued.clear()

func pending() -> int:
	return _queue.size() + (1 if _busy else 0)

func _process(_delta: float) -> void:
	if _busy:
		return
	if _queue.is_empty():
		set_process(false)
		return
	_render(_queue.pop_front())

func _render(model: String) -> void:
	_busy = true
	_build()
	var scene := Models.scene(model)
	var node: Node3D = null
	if scene != null:
		node = People.make(model) if People.is_person(model) else scene.instantiate() as Node3D
	if node == null:
		_finish(model, null)
		return
	_stage.add_child(node)
	var box := _bounds(node, Transform3D.IDENTITY)
	if box.size == Vector3.ZERO:
		# A spot where the City's district stands holds only a hidden block of its size: picture that.
		_reveal(node)
		box = _bounds(node, Transform3D.IDENTITY)
	if box.size == Vector3.ZERO:
		# No mesh at all: the palette draws its footprint instead.
		_stage.remove_child(node)
		node.queue_free()
		_finish(model, null)
		return
	# Look down at it from the south-east, as the game's camera does, and fit its box in the picture.
	var from := Vector3(1.0, 0.9, 1.3).normalized()
	_camera.position = box.get_center() + from * (box.size.length() + 4.0)
	_camera.look_at(box.get_center())
	_camera.size = maxf(_extent(box, _camera.basis) * 1.08, 0.2)
	if People.is_person(model):
		# Head and shoulders, from the front: whole, they are all a stick with a head.
		var chest := Vector3(0.0, 1.42, 0.0)
		_camera.position = chest + Vector3(0.5, 0.25, 1.5) * 3.0
		_camera.look_at(chest)
		_camera.size = 1.05
	_view.render_target_update_mode = SubViewport.UPDATE_ONCE
	# One frame for what builds itself on entering the tree, one to draw.
	await RenderingServer.frame_post_draw
	_view.render_target_update_mode = SubViewport.UPDATE_ONCE
	await RenderingServer.frame_post_draw
	var image := _view.get_texture().get_image()
	_stage.remove_child(node)
	node.queue_free()
	if image.is_invisible():
		_finish(model, null)
		return
	image.resize(SIZE, SIZE, Image.INTERPOLATE_LANCZOS)
	DirAccess.make_dir_recursive_absolute(cache_dir)
	image.save_png(path_of(model))
	_finish(model, ImageTexture.create_from_image(image))

func _finish(model: String, texture: Texture2D) -> void:
	_textures[model] = texture
	_queued.erase(model)
	_busy = false
	if texture != null:
		ready_for.emit(model, texture)

static func _reveal(node: Node) -> void:
	if node is MeshInstance3D:
		var mesh := node as MeshInstance3D
		var block := StandardMaterial3D.new()
		block.albedo_color = BLOCK
		mesh.material_override = block
		mesh.visible = true
	for child in node.get_children():
		_reveal(child)

## The wider of the box's width and height as the camera sees it.
static func _extent(box: AABB, view: Basis) -> float:
	var low := Vector2.INF
	var high := -Vector2.INF
	for i in 8:
		var corner := box.get_endpoint(i)
		var seen := Vector2(corner.dot(view.x), corner.dot(view.y))
		low = low.min(seen)
		high = high.max(seen)
	return maxf(high.x - low.x, high.y - low.y)

static func _bounds(node: Node, at: Transform3D) -> AABB:
	var here := at
	if node is Node3D:
		if not (node as Node3D).visible:
			return AABB()
		here = at * (node as Node3D).transform
	var out := AABB()
	var mesh: MeshInstance3D = node as MeshInstance3D
	if mesh != null and mesh.mesh != null:
		out = here * mesh.get_aabb()
	for child in node.get_children():
		var inner := _bounds(child, here)
		if inner.size != Vector3.ZERO:
			out = inner if out.size == Vector3.ZERO else out.merge(inner)
	return out

func _build() -> void:
	if _view != null:
		return
	_view = SubViewport.new()
	_view.size = Vector2i(RENDER, RENDER)
	_view.own_world_3d = true
	_view.transparent_bg = true
	_view.render_target_update_mode = SubViewport.UPDATE_DISABLED
	add_child(_view)
	var environment := Environment.new()
	environment.background_mode = Environment.BG_COLOR
	environment.background_color = Color(0, 0, 0, 0)
	environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	environment.ambient_light_color = Color(0.75, 0.75, 0.8)
	environment.ambient_light_energy = 0.8
	var world := WorldEnvironment.new()
	world.environment = environment
	_view.add_child(world)
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-50.0, 20.0, 0.0)
	sun.light_energy = 1.3
	_view.add_child(sun)
	_camera = Camera3D.new()
	_camera.projection = Camera3D.PROJECTION_ORTHOGONAL
	_camera.near = 0.05
	_view.add_child(_camera)
	_stage = Node3D.new()
	_view.add_child(_stage)
