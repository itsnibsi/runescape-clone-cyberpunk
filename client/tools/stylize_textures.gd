extends SceneTree
## Turns freshly downloaded third-party textures into our painted look, in place. Run once after adding assets:
## `godot --headless --path client -s res://tools/stylize_textures.gd`
##
## Everything is shrunk to 256 px. Colour maps also lose their fine photographic grain and are snapped to a few tones,
## so surfaces read as painted patches. Files already 256 px or smaller are left alone, so running twice is harmless.

const ROOT := "res://assets/third_party"
const SIZE := 256
## Detail is blurred away by passing through this size.
const SOFT := 112
const TONES := 9.0

func _initialize() -> void:
	var changed := _walk(ROOT)
	print("STYLIZED:", changed)
	quit()

func _walk(dir: String) -> int:
	var changed := 0
	for sub in DirAccess.get_directories_at(dir):
		changed += _walk(dir.path_join(sub))
	for file in DirAccess.get_files_at(dir):
		if file.get_extension() in ["jpg", "png"] and _process_file(dir.path_join(file)):
			changed += 1
	return changed

func _process_file(path: String) -> bool:
	var image := Image.load_from_file(ProjectSettings.globalize_path(path))
	if image == null or maxi(image.get_width(), image.get_height()) <= SIZE:
		return false
	var name := path.get_file().to_lower()
	if name.contains("color") or name.contains("diff"):
		image.resize(SOFT, SOFT, Image.INTERPOLATE_LANCZOS)
		image.resize(SIZE, SIZE, Image.INTERPOLATE_CUBIC)
		_posterize(image)
	else:
		image.resize(SIZE, SIZE, Image.INTERPOLATE_LANCZOS)
	var target := ProjectSettings.globalize_path(path)
	var error := image.save_png(target) if path.ends_with(".png") else image.save_jpg(target, 0.92)
	if error != OK:
		push_error("cannot write %s" % path)
	return error == OK

## Snap brightness to a few steps, keeping the hue, and lift the colour a little.
func _posterize(image: Image) -> void:
	for y in image.get_height():
		for x in image.get_width():
			var c := image.get_pixel(x, y)
			var value := roundf(c.v * TONES) / TONES
			image.set_pixel(x, y, Color.from_hsv(c.h, minf(c.s * 1.15, 1.0), value, c.a))
