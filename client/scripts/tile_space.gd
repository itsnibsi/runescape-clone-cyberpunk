## The one place that knows how server tiles sit in the Godot world. A tile is one metre; +x is east and -z is north,
## so the default camera (looking down -z) has north up and east right.

## Metres between one level (`plane`) and the next.
const STOREY := 3.0

## Height of the level the player stands on. The server only sends what is on that level, so everything it places
## stands at this height (`world_view.gd` sets it).
static var floor_y := 0.0

const SQUARE := 64

## The ground's corner heights in metres by map square, for squares that are not flat: 64 x 64, index `y * 64 + x`
## being the south-west corner of tile (x, y) of the square.
static var heights := {}
## The player is below ground, which is flat.
static var below := false
## Whether any ground read so far rises or falls.
static var hilly := false
## The lowest the ground goes, 0 or less: what lies under the world must stay under this.
static var lowest := 0.0
## Counts the times the heights have been replaced, for whoever keeps a height it looked up.
static var revision := 0

## Take the ground's heights from `hills`, as `ContentLibrary.hills()` gives them.
static func set_hills(hills: Array) -> void:
	heights.clear()
	revision += 1
	lowest = 0.0
	for hill: Dictionary in hills:
		heights[hill.square] = hill.heights
		for height: float in hill.heights:
			lowest = minf(lowest, height)
	hilly = not heights.is_empty()

static func corner(x: int, y: int) -> float:
	var square := Vector2i(floori(x / float(SQUARE)), floori(y / float(SQUARE)))
	var known: Variant = heights.get(square)
	return 0.0 if known == null else known[posmod(y, SQUARE) * SQUARE + posmod(x, SQUARE)]

## The height of the ground at a point, in tiles east and north (a whole number is a corner). Each tile is two
## triangles split from its north-west to its south-east corner, as `map_view.gd` draws them.
static func ground(at: Vector2) -> float:
	var x := floori(at.x)
	var y := floori(at.y)
	var east := at.x - x
	var north := at.y - y
	var se := corner(x + 1, y)
	var nw := corner(x, y + 1)
	if east + north <= 1.0:
		var sw := corner(x, y)
		return sw + (se - sw) * east + (nw - sw) * north
	var ne := corner(x + 1, y + 1)
	return ne + (nw - ne) * (1.0 - east) + (se - ne) * (1.0 - north)

## The ground under the middle of `tile`, on the player's level.
static func ground_under(tile: Vector2) -> float:
	return 0.0 if below else ground(tile + Vector2(0.5, 0.5))

## The height of what is stood on at world `(x, z)`, on the player's level.
static func surface(x: float, z: float) -> float:
	return floor_y + (0.0 if below else ground(Vector2(x, -z)))

## Height at which level `plane` is drawn. Below ground only the player's own level is drawn, at the ground's height.
static func plane_y(plane: int) -> float:
	return maxf(plane, 0) * STOREY

## The centre of tile `tile` (fractions allowed, for interpolation), on the player's level.
static func to_world(tile: Vector2, height := 0.0) -> Vector3:
	return Vector3(tile.x + 0.5, floor_y + ground_under(tile) + height, -(tile.y + 0.5))

## The same, ignoring levels: for things that place themselves (map squares).
static func to_flat(tile: Vector2, height := 0.0) -> Vector3:
	return Vector3(tile.x + 0.5, height, -(tile.y + 0.5))

## The tile containing a world position.
static func to_tile(world: Vector3) -> Vector2i:
	return Vector2i(floori(world.x), floori(-world.z))
