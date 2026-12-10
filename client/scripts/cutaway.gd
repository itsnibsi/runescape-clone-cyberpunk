## Which walls to lower so the player can be seen indoors. A wall is an edge between tiles: `Vector3i(x, y, 0)` runs
## along the south side of tile (x, y), `Vector3i(x, y, 1)` along its west side, with y growing north.

## How far a wall may be and still be a side of the room the player is in.
const REACH := 12
## How much the camera must lean to a side before that side's walls come down.
const LEAN := 0.35

## The edge a wall piece stands on: `rot` quarter turns from the north side of its anchor tile.
static func edge(x: int, y: int, rot: int) -> Vector3i:
	match posmod(rot, 4):
		0:
			return Vector3i(x, y + 1, 0)
		1:
			return Vector3i(x, y, 1)
		2:
			return Vector3i(x, y, 0)
	return Vector3i(x + 1, y, 1)

## The edges of `walls` (a set of edges) to lower for a player on `tile` seen from the direction `to_camera` (x east,
## y north, from the player to the camera). Empty unless walls stand on at least three sides: out of doors nothing
## comes down.
static func lowered(walls: Dictionary, tile: Vector2i, to_camera: Vector2) -> Dictionary:
	var south := _hit(walls, Vector3i(tile.x, tile.y, 0), Vector3i(0, -1, 0), 0)
	var north := _hit(walls, Vector3i(tile.x, tile.y, 0), Vector3i(0, 1, 0), 1)
	var west := _hit(walls, Vector3i(tile.x, tile.y, 1), Vector3i(-1, 0, 0), 0)
	var east := _hit(walls, Vector3i(tile.x, tile.y, 1), Vector3i(1, 0, 0), 1)
	var sides := 0
	for found: int in [south, north, west, east]:
		sides += 1 if found >= 0 else 0
	var down := {}
	if sides < 3:
		return down
	var low := Vector2i(tile.x - (west if west >= 0 else REACH), tile.y - (south if south >= 0 else REACH))
	var high := Vector2i(tile.x + (east if east >= 0 else REACH), tile.y + (north if north >= 0 else REACH))
	var towards := to_camera.normalized()
	# Every wall inside the room's box on the camera's side of the player, partitions too.
	for x in range(low.x, high.x + 1):
		for y in range(low.y, high.y + 1):
			var along := Vector3i(x, y, 0)
			if walls.has(along) and x < high.x and ((towards.y < -LEAN and y <= tile.y) or (towards.y > LEAN and y > tile.y)):
				down[along] = true
			var across := Vector3i(x, y, 1)
			if walls.has(across) and y < high.y and ((towards.x < -LEAN and x <= tile.x) or (towards.x > LEAN and x > tile.x)):
				down[across] = true
	return down

## Tiles from `from` to the first wall going `step` by `step` (skipping the first `skip` edges, which lie behind), or -1.
static func _hit(walls: Dictionary, from: Vector3i, step: Vector3i, skip: int) -> int:
	for i in range(skip, REACH + skip):
		if walls.has(from + step * i):
			return i
	return -1
