## Where things sit on the minimap. A *point* is in tiles, `x` east and `y` north (tile `(i, j)` covers `i..i+1`);
## `here` is the point in the middle of a map `size` pixels big. `yaw` is the camera's, so what is ahead is up, and
## `scale` is pixels per tile.

static func to_screen(point: Vector2, here: Vector2, yaw: float, scale: float, size: Vector2) -> Vector2:
	var offset := point - here
	return size / 2.0 + Vector2(offset.x, -offset.y).rotated(yaw) * scale

static func to_point(screen: Vector2, here: Vector2, yaw: float, scale: float, size: Vector2) -> Vector2:
	var offset := ((screen - size / 2.0) / scale).rotated(-yaw)
	return here + Vector2(offset.x, -offset.y)
