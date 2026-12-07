## The one place that knows how server tiles sit in the Godot world. A tile is one metre; +x is east and -z is north,
## so the default camera (looking down -z) has north up and east right.

## The centre of tile `tile` (fractions allowed, for interpolation).
static func to_world(tile: Vector2, height := 0.0) -> Vector3:
	return Vector3(tile.x + 0.5, height, -(tile.y + 0.5))

## The tile containing a world position.
static func to_tile(world: Vector3) -> Vector2i:
	return Vector2i(floori(world.x), floori(-world.z))
