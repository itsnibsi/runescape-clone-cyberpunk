extends SceneTree
## Paints the interface's 9-slice textures into `client/ui/`: thin bevelled steel with a little wear. Run after changing
## the look: `godot --headless --path client -s res://tools/make_ui_textures.gd`, then commit the PNGs.
## Our own art; the wear is seeded, so the same numbers give the same pictures.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const SIDE := 160
## Radius of the rounded corners.
const ROUND := 5
const OUTLINE := UiTheme.OUTLINE

func _initialize() -> void:
	var steel: Color = UiTheme.STEEL
	DirAccess.make_dir_recursive_absolute("res://ui")
	for texture: Array in [
		["panel", UiTheme.BEZEL_MID, UiTheme.BEZEL, true, true],
		["frame", Color(0.0, 0.0, 0.0, 0.0), UiTheme.BEZEL, true, true],
		["menu", UiTheme.BEZEL_MID, 3, false, true],
		["button", steel.darkened(0.05), 3, false, false],
		["button_hover", steel.lightened(0.10), 3, false, false],
		["button_pressed", steel.darkened(0.45), 3, false, false],
	]:
		var path := "res://ui/%s.png" % texture[0]
		var error := _paint(texture[1], texture[2], texture[3], texture[4]).save_png(path)
		print("%s %s" % [path, "ok" if error == OK else "FAILED %d" % error])
	quit()

## A bevelled frame `bezel` pixels wide round `face`, lit from the top left. `dark` makes the style tile's frame: a two
## pixel steel border round a bezel that darkens towards the bottom; otherwise the frame is steel throughout (buttons).
func _paint(face: Color, bezel: int, screws: bool, dark: bool) -> Image:
	var image := Image.create_empty(SIDE, SIDE, false, Image.FORMAT_RGBA8)
	var rng := RandomNumberGenerator.new()
	rng.seed = 11
	var noise := FastNoiseLite.new()
	noise.seed = 5
	noise.frequency = 0.09
	for y in SIDE:
		for x in SIDE:
			var depth := mini(mini(x, y), mini(SIDE - 1 - x, SIDE - 1 - y))
			# Rounded corners: the border follows the curve.
			var across := mini(x, SIDE - 1 - x)
			var down := mini(y, SIDE - 1 - y)
			var round_in := Vector2(ROUND - across - 0.5, ROUND - down - 0.5).length() if across < ROUND and down < ROUND else -1.0
			if round_in > ROUND:
				continue
			if round_in >= 0.0:
				depth = mini(depth, int(ROUND - round_in))
			var lit := mini(x, y) <= mini(SIDE - 1 - x, SIDE - 1 - y)  # the top and left sides
			var color: Color
			if depth == 0:
				color = OUTLINE
			elif depth < bezel and dark:
				color = UiTheme.BEZEL_TOP.lerp(UiTheme.BEZEL_BOTTOM, float(y) / SIDE) \
					.darkened(clampf(noise.get_noise_2d(x, y), 0.0, 1.0) * 0.12)
				if depth == 1:
					color = Color("5a534d") if lit else Color("3d3834")
				elif depth == 2:
					color = Color("4a4643") if lit else Color("34302c")
				if depth <= 2 and noise.get_noise_2d(x * 3.1 + 70.0, y * 3.1) > 0.58:
					color = UiTheme.STEEL.lightened(0.3)  # nicked down to bare metal
			elif depth < bezel:
				color = UiTheme.STEEL.darkened(rng.randf() * 0.05) \
					.darkened(clampf(noise.get_noise_2d(x, y), 0.0, 1.0) * 0.18)
				if depth == 1:
					color = color.lightened(0.26) if lit else color.darkened(0.35)
				elif depth == bezel - 1:
					color = color.darkened(0.42) if lit else color.lightened(0.14)
				if depth <= 2 and noise.get_noise_2d(x * 3.1 + 70.0, y * 3.1) > 0.50:
					color = UiTheme.HIGHLIGHT.lightened(0.25)  # nicked down to bright metal
			elif depth == bezel and not dark:
				color = OUTLINE
			else:
				color = face.darkened(clampf(noise.get_noise_2d(x * 0.5, y * 0.5), 0.0, 1.0) * 0.06)
				color.a = face.a
			image.set_pixel(x, y, color)
	if bezel >= 4:
		_scratch(image, rng, bezel)
	if screws:
		for centre: Vector2i in [Vector2i(7, 7), Vector2i(SIDE - 8, 7), Vector2i(7, SIDE - 8), Vector2i(SIDE - 8, SIDE - 8)]:
			_screw(image, centre)
	return image

## A few fine scratches along the frame, clear of the corners.
func _scratch(image: Image, rng: RandomNumberGenerator, bezel: int) -> void:
	for i in 14:
		var at := Vector2i(rng.randi_range(16, SIDE - 26), rng.randi_range(2, bezel - 2))
		var far_side := i % 2 == 1
		for step in rng.randi_range(3, 9):
			var p := at + Vector2i(step, step / 4)
			if far_side:
				p.y = SIDE - 1 - p.y
			if i % 4 >= 2:
				p = Vector2i(p.y, p.x)
			image.set_pixelv(p, image.get_pixelv(p).lightened(0.18))

func _screw(image: Image, centre: Vector2i) -> void:
	for dy in range(-2, 3):
		for dx in range(-2, 3):
			var reach := Vector2(dx, dy).length()
			if reach > 2.3:
				continue
			var color := UiTheme.HIGHLIGHT.lightened(0.2) if dx + dy < 0 else UiTheme.STEEL
			if reach > 1.7 or dx == dy:  # the rim and the slot
				color = UiTheme.OUTLINE
			image.set_pixelv(centre + Vector2i(dx, dy), color)
