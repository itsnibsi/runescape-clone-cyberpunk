## Our own pointer, drawn in code: a plain arrow, with a small picture beside it for what a left click would do.

const SkillBook := preload("res://scripts/ui/skill_book.gd")
const SIZE := 32
const FILL := Color(0.93, 0.89, 0.80)
const EDGE := Color(0.10, 0.08, 0.07)
const ARROW := [Vector2(1, 1), Vector2(1, 21), Vector2(6, 16), Vector2(10, 24), Vector2(14, 22), Vector2(10, 15), Vector2(17, 15)]
## What each verb shows. A skill's gather or make option shows "work"; any other verb gets the plain arrow.
const VERBS := {
	"Attack": "fight",
	"Talk to": "talk", "Trade": "talk", "Buy": "talk",
	"Pick up": "take", "Take": "take",
	"Pry": "work", "Rip": "work", "Search": "work", "Use": "work", "Bank": "work",
}
## The pictures: polygons and their colours, drawn low and to the right of the arrow.
const BADGES := {
	"fight": [
		[[Vector2(30, 13), Vector2(31, 17), Vector2(21, 27), Vector2(18, 24), Vector2(28, 14)], Color(0.86, 0.30, 0.22)],
		[[Vector2(15, 24), Vector2(17, 22), Vector2(23, 28), Vector2(21, 30)], Color(0.55, 0.42, 0.26)],
	],
	"talk": [
		[[Vector2(15, 16), Vector2(31, 16), Vector2(31, 27), Vector2(22, 27), Vector2(17, 31), Vector2(18, 27), Vector2(15, 27)], Color(0.95, 0.80, 0.42)],
	],
	"take": [
		[[Vector2(20, 14), Vector2(26, 14), Vector2(26, 22), Vector2(31, 22), Vector2(23, 31), Vector2(15, 22), Vector2(20, 22)], Color(0.91, 0.62, 0.22)],
	],
	"work": [
		[[Vector2(16, 14), Vector2(31, 14), Vector2(31, 21), Vector2(16, 21)], Color(0.62, 0.65, 0.66)],
		[[Vector2(21, 20), Vector2(26, 20), Vector2(26, 31), Vector2(21, 31)], Color(0.55, 0.42, 0.26)],
	],
}

static var _images := {}  # kind -> Image
static var _shown := "?"

static func kind_of(verb: String) -> String:
	return VERBS.get(verb, "work" if SkillBook.is_work(verb) else "")

static func use() -> void:
	_shown = "?"
	point("")

## Show the pointer for `verb`, what a left click would do ("" for nothing in particular).
static func point(verb: String) -> void:
	var kind := kind_of(verb)
	if kind == _shown:
		return
	_shown = kind
	Input.set_custom_mouse_cursor(picture(kind), Input.CURSOR_ARROW, Vector2(1, 1))

static func picture(kind: String) -> Image:
	if not _images.has(kind):
		var image := Image.create_empty(SIZE, SIZE, false, Image.FORMAT_RGBA8)
		for badge: Array in BADGES.get(kind, []):
			_shape(image, PackedVector2Array(badge[0]), badge[1])
		_shape(image, PackedVector2Array(ARROW), FILL)
		_images[kind] = image
	return _images[kind]

## A filled polygon with a one pixel dark edge.
static func _shape(image: Image, points: PackedVector2Array, fill: Color) -> void:
	var inside := func(x: int, y: int) -> bool:
		return Geometry2D.is_point_in_polygon(Vector2(x + 0.5, y + 0.5), points)
	for y in SIZE:
		for x in SIZE:
			if inside.call(x, y):
				var edge: bool = not (inside.call(x - 1, y) and inside.call(x + 1, y) and inside.call(x, y - 1) and inside.call(x, y + 1))
				image.set_pixel(x, y, EDGE if edge else fill)
