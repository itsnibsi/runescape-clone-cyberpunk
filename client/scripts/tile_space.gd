## The one place that knows how server tiles sit in the Godot world. A tile is one metre; +x is east and -z is north,
## so the default camera (looking down -z) has north up and east right.

## Metres between one level (`plane`) and the next.
const STOREY := 3.0

## Height of the level the player stands on. The server only sends what is on that level, so everything it places
## stands at this height (`world_view.gd` sets it).
static var floor_y := 0.0

## Height at which level `plane` is drawn. Below ground only the player's own level is drawn, at the ground's height.
static func plane_y(plane: int) -> float:
	return maxf(plane, 0) * STOREY

## The centre of tile `tile` (fractions allowed, for interpolation), on the player's level.
static func to_world(tile: Vector2, height := 0.0) -> Vector3:
	return Vector3(tile.x + 0.5, floor_y + height, -(tile.y + 0.5))

## The same, ignoring levels: for things that place themselves (map squares).
static func to_flat(tile: Vector2, height := 0.0) -> Vector3:
	return Vector3(tile.x + 0.5, height, -(tile.y + 0.5))

## The tile containing a world position.
static func to_tile(world: Vector3) -> Vector2i:
	return Vector2i(floori(world.x), floori(-world.z))
