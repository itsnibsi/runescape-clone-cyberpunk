extends RefCounted
## How a place looks beyond its ground: most of the world has the sky, the far skyline, the drifting embers and drones; the test
## arena is a plain studio, a flat grey floor on an even background, so what is being looked at is the only thing there. A table
## by map square for now; it moves to `regions.toml` (a look per region) when regions are data (`docs/world/world-plan.md`).

## Map squares (x, y) drawn as a studio.
const STUDIO := [Vector2i(0, 8)]
const STUDIO_BACKGROUND := Color(0.26, 0.27, 0.29)
const STUDIO_FLOOR := Color(0.46, 0.47, 0.49)
## An even, neutral fill, so nothing in a studio is tinted by the world's blue dusk.
const STUDIO_AMBIENT := Color(0.9, 0.9, 0.92)
const SQUARE := 64

static func square_of(tile: Vector2i) -> Vector2i:
	return Vector2i(floori(tile.x / float(SQUARE)), floori(tile.y / float(SQUARE)))

static func is_studio_square(square: Vector2i) -> bool:
	return STUDIO.has(square)

static func is_studio(tile: Vector2i) -> bool:
	return is_studio_square(square_of(tile))

## The floor of a studio square: one flat colour, nothing to read as texture.
static func floor_material() -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.albedo_color = STUDIO_FLOOR
	material.roughness = 1.0
	return material
