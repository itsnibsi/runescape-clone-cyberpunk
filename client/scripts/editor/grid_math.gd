## Tile arithmetic the editor's tools and views share. Tiles are world tiles, y north; turns are quarter turns
## anticlockwise, as `shared/src/map.rs` has them. A wall's turn names its edge: 0 north, 1 west, 2 south, 3 east.

const EDGE_STEP: Array[Vector2i] = [Vector2i(0, 1), Vector2i(-1, 0), Vector2i(0, -1), Vector2i(1, 0)]

static func turned(offset: Vector2i, turns: int) -> Vector2i:
	match posmod(turns, 4):
		1: return Vector2i(-offset.y, offset.x)
		2: return Vector2i(-offset.x, -offset.y)
		3: return Vector2i(offset.y, -offset.x)
	return offset

## The tiles a `width` x `length` thing anchored on `tile` covers.
static func footprint(width: int, length: int, tile: Vector2i, rot: int) -> Array[Vector2i]:
	var tiles: Array[Vector2i] = []
	for dx in width:
		for dy in length:
			tiles.append(tile + turned(Vector2i(dx, dy), rot))
	return tiles

## The smallest rectangle of tiles holding all of `tiles`.
static func bounds(tiles: Array) -> Rect2i:
	if tiles.is_empty():
		return Rect2i()
	var low: Vector2i = tiles[0]
	var high: Vector2i = tiles[0]
	for tile: Vector2i in tiles:
		low = low.min(tile)
		high = high.max(tile)
	return Rect2i(low, high - low + Vector2i.ONE)

## The rectangle with `a` and `b` at opposite corners, both inside it.
static func rect_between(a: Vector2i, b: Vector2i) -> Rect2i:
	return Rect2i(a.min(b), (a - b).abs() + Vector2i.ONE)

static func rect_tiles(rect: Rect2i) -> Array[Vector2i]:
	var tiles: Array[Vector2i] = []
	for y in range(rect.position.y, rect.end.y):
		for x in range(rect.position.x, rect.end.x):
			tiles.append(Vector2i(x, y))
	return tiles

## Every `spacing`th tile of the straight line from `a` to `b`, both ends included when they fall on a step.
static func line(a: Vector2i, b: Vector2i, spacing := 1) -> Array[Vector2i]:
	var tiles: Array[Vector2i] = []
	var d := b - a
	var length := maxi(absi(d.x), absi(d.y))
	if length == 0:
		return [a]
	for i in range(0, length + 1, maxi(spacing, 1)):
		var at := Vector2(a) + Vector2(d) * (float(i) / length)
		tiles.append(Vector2i(roundi(at.x), roundi(at.y)))
	return tiles

## The square brush of side `size` around `tile`.
static func brush(tile: Vector2i, size: int) -> Array[Vector2i]:
	return rect_tiles(Rect2i(tile - Vector2i.ONE * ((size - 1) / 2), Vector2i.ONE * size))

## The straight, axis-aligned run of corners nearest to what was dragged from `a` to `b`.
static func axis_end(a: Vector2i, b: Vector2i) -> Vector2i:
	return Vector2i(b.x, a.y) if absi(b.x - a.x) >= absi(b.y - a.y) else Vector2i(a.x, b.y)

static func square_of(tile: Vector2i, level: int) -> Vector3i:
	return Vector3i(floori(tile.x / 64.0), floori(tile.y / 64.0), level)

## The twin of an entry's `tile` and `rot` across a mirror: `axis` 1 east-west, 2 north-south, `axis2` doubled.
## `width` x `length` keeps the footprint the exact reflection.
static func mirror_placement(tile: Vector2i, rot: int, width: int, length: int, wall: bool, axis: int, axis2: Vector2i) -> Array:
	var new_rot := rot
	if (axis == 1 and rot % 2 == 1) or (axis == 2 and rot % 2 == 0):
		new_rot = (rot + 2) % 4
	if wall:
		return [mirror_tile(tile, axis, axis2), new_rot]
	var target: Array = footprint(width, length, tile, rot).map(func(t: Vector2i) -> Vector2i: return mirror_tile(t, axis, axis2))
	var offsets := footprint(width, length, Vector2i.ZERO, new_rot)
	return [bounds(target).position - bounds(offsets).position, new_rot]

static func mirror_tile(tile: Vector2i, axis: int, axis2: Vector2i) -> Vector2i:
	return Vector2i(axis2.x - tile.x - 1, tile.y) if axis == 1 else Vector2i(tile.x, axis2.y - tile.y - 1)

static func mirror_corner(corner: Vector2i, axis: int, axis2: Vector2i) -> Vector2i:
	return Vector2i(axis2.x - corner.x, corner.y) if axis == 1 else Vector2i(corner.x, axis2.y - corner.y)

## The tiles of a drag from `a` to `b`: a line `width` wide when the drag is one tile thin, else the rectangle, filled or
## as a ring `width` thick.
static func area(a: Vector2i, b: Vector2i, filled: bool, width: int) -> Array[Vector2i]:
	if a == b:
		return brush(a, width)
	var rect := rect_between(a, b)
	if rect.size.x == 1:
		return rect_tiles(Rect2i(rect.position.x - (width - 1) / 2, rect.position.y, width, rect.size.y))
	if rect.size.y == 1:
		return rect_tiles(Rect2i(rect.position.x, rect.position.y - (width - 1) / 2, rect.size.x, width))
	var tiles := rect_tiles(rect)
	if not filled:
		var inner := rect.grow(-width)
		if inner.size.x > 0 and inner.size.y > 0:
			tiles.assign(tiles.filter(func(t: Vector2i) -> bool: return not inner.has_point(t)))
	return tiles

## The tiles whose middle lies in the polygon of grid corners, or those of them within `width` of its sides.
static func polygon(corners: Array, filled: bool, width: int) -> Array[Vector2i]:
	var tiles: Array[Vector2i] = []
	if corners.size() < 3:
		return tiles
	var points := PackedVector2Array()
	for corner: Vector2i in corners:
		points.append(Vector2(corner))
	var around := bounds(corners)
	for tile: Vector2i in rect_tiles(Rect2i(around.position, around.size - Vector2i.ONE)):
		var middle := Vector2(tile) + Vector2(0.5, 0.5)
		if not Geometry2D.is_point_in_polygon(middle, points):
			continue
		var near := filled
		for i in points.size():
			if near:
				break
			near = middle.distance_to(Geometry2D.get_closest_point_to_segment(middle, points[i], points[(i + 1) % points.size()])) < width
		if near:
			tiles.append(tile)
	return tiles

## The wall edges, as `[tile, rot]`, of a run between two grid corners or round a rectangle of them.
static func wall_edges(from: Vector2i, to: Vector2i) -> Array:
	var edges := []
	var low := from.min(to)
	var high := from.max(to)
	if low.y == high.y:
		for x in range(low.x, high.x):
			edges.append([Vector2i(x, low.y), 2])
	elif low.x == high.x:
		for y in range(low.y, high.y):
			edges.append([Vector2i(low.x, y), 1])
	else:
		for x in range(low.x, high.x):
			edges.append([Vector2i(x, high.y - 1), 0])
			edges.append([Vector2i(x, low.y), 2])
		for y in range(low.y, high.y):
			edges.append([Vector2i(low.x, y), 1])
			edges.append([Vector2i(high.x - 1, y), 3])
	return edges

## The edge of the tile under `point` (in tiles) that the point is nearest to, as `[tile, rot]`.
static func nearest_edge(point: Vector2) -> Array:
	var tile := Vector2i(point.floor())
	var within := point - Vector2(tile)
	var away := [1.0 - within.y, within.x, within.y, 1.0 - within.x]
	return [tile, away.find(away.min())]
