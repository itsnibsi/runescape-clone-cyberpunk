extends SceneTree
## Renders every item's model into `res://icons/<name>.png`, all from one angle with one light and a dark outline.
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
	var env := Environment.new()
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color(0.75, 0.78, 0.85)
	env.ambient_light_energy = 0.7
	var world_env := WorldEnvironment.new()
	world_env.environment = env
	view.add_child(world_env)
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-50.0, -30.0, 0.0)
	view.add_child(sun)
	var camera := Camera3D.new()
	camera.projection = Camera3D.PROJECTION_ORTHOGONAL
	view.add_child(camera)

	for id: int in library.item_ids():
		var def: Dictionary = library.item(id)
		var model := Models.instance(def.model)
		view.add_child(model)
		var box := AABB()
		var first := true
		for part: MeshInstance3D in model.find_children("*", "MeshInstance3D", true, false):
			var bounds: AABB = part.global_transform * part.get_aabb()
			box = bounds if first else box.merge(bounds)
			first = false
		var from := Vector3(0.0, 0.85, 1.0).normalized()
		camera.size = box.size.length() * 0.92
		camera.position = box.get_center() + from * 3.0
		camera.look_at(box.get_center())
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
