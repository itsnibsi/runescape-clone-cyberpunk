extends SceneTree
## Renders every item's model into `res://icons/<name>.png` (`scripts/editor/data/icon_maker.gd`), dry: no rain on it.
## Needs a window (headless cannot draw):
## `godot --path client -s res://tools/render_item_icons.gd`, then `godot --headless --path client --import`.

const IconMaker := preload("res://scripts/editor/data/icon_maker.gd")

func _initialize() -> void:
	_render()

func _render() -> void:
	await process_frame  # nothing is in the tree until the first frame
	DirAccess.make_dir_recursive_absolute(IconMaker.DIR)
	var library: RefCounted = ClassDB.instantiate("ContentLibrary")
	var content := ProjectSettings.globalize_path("res://").path_join("../content").simplify_path()
	if not library.load(content):
		printerr(library.last_error())
		quit(1)
		return
	RenderingServer.global_shader_parameter_set("nk_wet", 0.0)
	RenderingServer.global_shader_parameter_set("nk_rain", 0.0)
	var stage := IconMaker.make_stage(root)
	for id: int in library.item_ids():
		var def: Dictionary = library.item(id)
		var name := str(def.key).trim_prefix("item.")
		var image: Image = await IconMaker.picture(stage, def.model)
		print(name, " ", error_string(image.save_png(IconMaker.DIR + name + ".png")))
	quit()
