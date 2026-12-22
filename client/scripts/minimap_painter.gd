## The minimap's picture of one map square: ground colours, then what stands on it, north up.
##
## An object is drawn from its definition (shape, category, footprint), so a new one usually needs nothing here.
## Scenery without a name is left off, except walls.

const SQUARE := 64
const TILE := 4  # pixels

const GROUND := {
	"d": Color(0.36, 0.29, 0.21), "g": Color(0.43, 0.42, 0.39), "c": Color(0.55, 0.54, 0.50),
	"m": Color(0.27, 0.35, 0.18), "a": Color(0.24, 0.24, 0.27), "p": Color(0.46, 0.47, 0.50), "w": Color(0.14, 0.27, 0.36),
}
const VOID := Color(0.07, 0.07, 0.06)
const WALL := Color(0.86, 0.83, 0.74)
const SLEEPER := Color(0.24, 0.17, 0.11)
const RAIL := Color(0.72, 0.68, 0.62)
const BOARDS := Color(0.46, 0.33, 0.20)
const TREE := Color(0.14, 0.24, 0.11)
const DEAD_TREE := Color(0.30, 0.23, 0.17)
const THING := Color(0.20, 0.17, 0.15)
## Footprints filled as blocks; anything else is a small mark on its tiles.
const BLOCKS := {
	"buildings": Color(0.50, 0.34, 0.24), "cargo": Color(0.58, 0.46, 0.26),
	"vehicles": Color(0.38, 0.40, 0.40), "salvage": Color(0.62, 0.36, 0.16),
}

static func paint(square: Vector2i, data: Dictionary, library: RefCounted) -> Image:
	var image := Image.create_empty(SQUARE * TILE, SQUARE * TILE, false, Image.FORMAT_RGBA8)
	image.fill(VOID)
	var rows: PackedStringArray = data.rows
	for row in rows.size():
		for column in rows[row].length():
			image.fill_rect(Rect2i(column * TILE, row * TILE, TILE, TILE), GROUND.get(rows[row][column], VOID))
	# Flat things first, then what stands, then walls, with tree crowns over all of it.
	var layers: Array = [[], [], [], []]
	for placed: Dictionary in data.objects:
		var def: Dictionary = library.object(placed.key)
		if not library.is_there(placed):
			continue
		if def.is_empty() or (String(def.name).is_empty() and not def.wall):
			continue
		var layer := 1
		if placed.key in ["object.rail", "object.line_rail", "object.crossing_boards"]:
			layer = 0
		elif def.wall:
			layer = 2
		elif def.category == "plants":
			layer = 3
		layers[layer].append([placed, def])
	for layer: Array in layers:
		for entry: Array in layer:
			_object(image, square, entry[0], entry[1])
	return image

static func _object(image: Image, square: Vector2i, placed: Dictionary, def: Dictionary) -> void:
	for dx in int(def.width):
		for dy in int(def.length):
			# Turned counter-clockwise about the anchor, as `shared::map` does.
			var turned: Vector2i = [Vector2i(dx, dy), Vector2i(-dy, dx), Vector2i(-dx, -dy), Vector2i(dy, -dx)][placed.rot]
			var tile := Vector2i(placed.x, placed.y) + turned - square * SQUARE
			_tile(image, Vector2i(tile.x, SQUARE - 1 - tile.y) * TILE, placed, def)

## One tile of an object; `at` is its top-left pixel. Parts outside the picture are clipped by `fill_rect`.
static func _tile(image: Image, at: Vector2i, placed: Dictionary, def: Dictionary) -> void:
	if placed.key in ["object.rail", "object.line_rail"]:
		var along_x: bool = int(placed.rot) % 2 == 1
		for part: Array in [[Rect2i(0, 1, 4, 1), SLEEPER], [Rect2i(1, 0, 1, 4), RAIL], [Rect2i(3, 0, 1, 4), RAIL]]:
			var rect: Rect2i = part[0]
			if along_x:
				rect = Rect2i(rect.position.y, rect.position.x, rect.size.y, rect.size.x)
			image.fill_rect(Rect2i(at + rect.position, rect.size), part[1])
	elif placed.key == "object.crossing_boards":
		image.fill_rect(Rect2i(at, Vector2i(TILE, TILE)), BOARDS)
	elif def.wall:
		# The edge it blocks: north, west, south, east by rotation.
		var edge: Rect2i = [Rect2i(0, 0, 4, 1), Rect2i(0, 0, 1, 4), Rect2i(0, 3, 4, 1), Rect2i(3, 0, 1, 4)][placed.rot]
		image.fill_rect(Rect2i(at + edge.position, edge.size), WALL)
	elif def.category == "plants":
		var crown: Color = DEAD_TREE if placed.key == "object.dead_tree" else TREE
		image.fill_rect(Rect2i(at + Vector2i(-1, 0), Vector2i(6, 4)), crown)
		image.fill_rect(Rect2i(at + Vector2i(0, -1), Vector2i(4, 6)), crown)
	elif BLOCKS.has(def.category):
		image.fill_rect(Rect2i(at, Vector2i(TILE, TILE)), BLOCKS[def.category])
	else:
		image.fill_rect(Rect2i(at + Vector2i(1, 1), Vector2i(2, 2)), THING)
