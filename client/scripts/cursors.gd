## Our own pointer: a plain arrow, drawn in code until there are real cursor pictures. The tooltip says what a click does.

const SIZE := 32
const FILL := Color(0.93, 0.89, 0.80)
const EDGE := Color(0.10, 0.08, 0.07)

static func use() -> void:
	var image := Image.create_empty(SIZE, SIZE, false, Image.FORMAT_RGBA8)
	_shape(image, PackedVector2Array([Vector2(1, 1), Vector2(1, 21), Vector2(6, 16), Vector2(10, 24),
		Vector2(14, 22), Vector2(10, 15), Vector2(17, 15)]), FILL)
	Input.set_custom_mouse_cursor(image, Input.CURSOR_ARROW, Vector2(1, 1))

## A filled polygon with a one pixel dark edge.
static func _shape(image: Image, points: PackedVector2Array, fill: Color) -> void:
	var inside := func(x: int, y: int) -> bool:
		return Geometry2D.is_point_in_polygon(Vector2(x + 0.5, y + 0.5), points)
	for y in SIZE:
		for x in SIZE:
			if inside.call(x, y):
				var edge: bool = not (inside.call(x - 1, y) and inside.call(x + 1, y) and inside.call(x, y - 1) and inside.call(x, y + 1))
				image.set_pixel(x, y, EDGE if edge else fill)
