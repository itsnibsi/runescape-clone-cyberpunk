extends SceneTree
## Renders every item's model into `res://icons/<name>.png`, all from one angle with one light and a dark outline. Each is
## framed tight, dry (no rain on it), lit warm from the front left with a cool rim from behind.
## Needs a window (headless cannot draw):
## `godot --path client -s res://tools/render_item_icons.gd`, then `godot --headless --path client --import`.

const DIR := "res://icons/"
const SIZE := 64
const DRAWN := 256  # rendered large and shrunk, for smooth edges
const Models := preload("res://scripts/models.gd")
const OUTLINE := Color(0.03, 0.03, 0.035, 0.9)

func _initialize() -> void:
	_render()

func _render() -> void:
	await process_frame  # nothing is in the tree until the first frame
	DirAccess.make_dir_recursive_absolute(DIR)
	var library: RefCounted = ClassDB.instantiate("ContentLibrary")
	var content := ProjectSettings.globalize_path("res://").path_join("../content").simplify_path()
	if not library.load(content):
		printerr(library.last_error())
		quit(1)
		return
	var view := SubViewport.new()
	view.size = Vector2i(DRAWN, DRAWN)
	view.transparent_bg = true
	view.own_world_3d = true
	view.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	root.add_child(view)
	RenderingServer.global_shader_parameter_set("nk_wet", 0.0)
	RenderingServer.global_shader_parameter_set("nk_rain", 0.0)
	var env := Environment.new()
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color(0.72, 0.77, 0.88)
	env.ambient_light_energy = 0.85
	# Something for the metals to mirror; it is not drawn behind them.
	var sky := Sky.new()
	var sky_material := ProceduralSkyMaterial.new()
	sky_material.sky_top_color = Color(0.62, 0.70, 0.84)
	sky_material.sky_horizon_color = Color(0.85, 0.82, 0.78)
	sky_material.ground_horizon_color = Color(0.50, 0.45, 0.40)
	sky_material.ground_bottom_color = Color(0.22, 0.20, 0.19)
	sky.sky_material = sky_material
	env.sky = sky
	env.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	var world_env := WorldEnvironment.new()
	world_env.environment = env
	view.add_child(world_env)
	var key := DirectionalLight3D.new()
	key.rotation_degrees = Vector3(-52.0, -32.0, 0.0)
	key.light_color = Color(1.0, 0.93, 0.82)
	key.light_energy = 1.35
	view.add_child(key)
	var rim := DirectionalLight3D.new()
	rim.rotation_degrees = Vector3(-18.0, 140.0, 0.0)
	rim.light_color = Color(0.55, 0.75, 1.0)
	rim.light_energy = 0.9
	view.add_child(rim)
	var camera := Camera3D.new()
	camera.projection = Camera3D.PROJECTION_ORTHOGONAL
	view.add_child(camera)

	for id: int in library.item_ids():
		var def: Dictionary = library.item(id)
		var model := Models.instance(def.model)
		view.add_child(model)
		_frame(camera, model)
		for i in 3:
			await process_frame
		await RenderingServer.frame_post_draw
		var image := view.get_texture().get_image()
		image.convert(Image.FORMAT_RGBA8)
		image.resize(SIZE, SIZE, Image.INTERPOLATE_LANCZOS)
		var name := str(def.key).trim_prefix("item.")
		print(name, " ", error_string(_outlined(image).save_png(DIR + name + ".png")))
		model.free()
	quit()

## Looks down at `model` and takes it in with a little to spare, measured from its corners as the camera sees them.
func _frame(camera: Camera3D, model: Node3D) -> void:
	var from := Vector3(0.0, 1.15, 1.0).normalized()
	var seen := Basis.looking_at(-from)
	var low := Vector3.INF
	var high := -Vector3.INF
	for part: Node in model.find_children("*", "MeshInstance3D", true, false) + [model]:
		if not part is MeshInstance3D or part.mesh == null:
			continue
		for point: Vector3 in (part as MeshInstance3D).mesh.get_faces():
			var at: Vector3 = seen.inverse() * ((part as MeshInstance3D).global_transform * point)
			low = low.min(at)
			high = high.max(at)
	var middle := seen * ((low + high) / 2.0)
	camera.size = maxf(high.x - low.x, high.y - low.y) * 1.1
	camera.transform = Transform3D(seen, middle + from * 3.0)

## A dark rim around whatever was drawn, so an icon reads against any slot.
func _outlined(image: Image) -> Image:
	var out := image.duplicate() as Image
	for x in SIZE:
		for y in SIZE:
			if image.get_pixel(x, y).a > 0.5:
				continue
			var beside := false
			for step: Vector2i in [Vector2i(-1, 0), Vector2i(1, 0), Vector2i(0, -1), Vector2i(0, 1)]:
				var at := Vector2i(x, y) + step
				if at.x >= 0 and at.y >= 0 and at.x < SIZE and at.y < SIZE and image.get_pixelv(at).a > 0.5:
					beside = true
			if beside:
				out.set_pixel(x, y, OUTLINE)
	return out
