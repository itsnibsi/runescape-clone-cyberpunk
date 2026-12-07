## Our own pointers: an arrow, with a badge when a left click would talk to or use something. Drawn in code.

const SIZE := 32
const FILL := Color(0.93, 0.89, 0.80)
const EDGE := Color(0.10, 0.08, 0.07)
const BADGE := Color(0.88, 0.55, 0.18)

static var _images := {}
static var _current := ""

## "arrow", "talk" or "use".
static func show(kind: String) -> void:
	if kind == _current:
		return
	_current = kind
	if not _images.has(kind):
		_images[kind] = _draw(kind)  # a plain Image: a cached texture would outlive the renderer
	Input.set_custom_mouse_cursor(_images[kind], Input.CURSOR_ARROW, Vector2(1, 1))

static func _draw(kind: String) -> Image:
	var image := Image.create_empty(SIZE, SIZE, false, Image.FORMAT_RGBA8)
	var arrow := PackedVector2Array([Vector2(1, 1), Vector2(1, 21), Vector2(6, 16), Vector2(10, 24),
		Vector2(14, 22), Vector2(10, 15), Vector2(17, 15)])
	_shape(image, arrow, FILL)
	if kind == "talk":
		# A speech bubble.
		_shape(image, PackedVector2Array([Vector2(16, 17), Vector2(31, 17), Vector2(31, 27), Vector2(23, 27),
			Vector2(18, 31), Vector2(19, 27), Vector2(16, 27)]), BADGE)
	elif kind == "use":
		# A wrench.
		_shape(image, PackedVector2Array([Vector2(17, 19), Vector2(20, 16), Vector2(20, 20), Vector2(23, 20),
			Vector2(24, 17), Vector2(27, 20), Vector2(25, 23), Vector2(31, 29), Vector2(28, 31), Vector2(22, 25),
			Vector2(18, 24)]), BADGE)
	return image

## A filled polygon with a one pixel dark edge.
static func _shape(image: Image, points: PackedVector2Array, fill: Color) -> void:
	var inside := func(x: int, y: int) -> bool:
		return Geometry2D.is_point_in_polygon(Vector2(x + 0.5, y + 0.5), points)
	for y in SIZE:
		for x in SIZE:
			if inside.call(x, y):
				var edge: bool = not (inside.call(x - 1, y) and inside.call(x + 1, y) and inside.call(x, y - 1) and inside.call(x, y + 1))
				image.set_pixel(x, y, EDGE if edge else fill)
