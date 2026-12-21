extends RefCounted
## Paths through a district, shared by everything that follows one: a list of points with the distance along it at
## each. Points are `[x, y, z]` (a path in the air) or `[x, z]` (on the ground, at the height given to `measure`).

static func measure(points: Array, up: float = 0.0) -> Dictionary:
	var at := PackedVector3Array()
	var along := PackedFloat32Array()
	var total := 0.0
	for p: Array in points:
		var point := Vector3(p[0], p[1], p[2]) if p.size() >= 3 else Vector3(p[0], up, p[1])
		if not at.is_empty():
			total += at[at.size() - 1].distance_to(point)
		at.append(point)
		along.append(total)
	return {"points": at, "at": along, "length": total}

## Where `s` metres along a closed path is, and which way it heads there: `[position, direction]`.
static func on(path: Dictionary, s: float) -> Array:
	var along: PackedFloat32Array = path.at
	var points: PackedVector3Array = path.points
	s = fposmod(s, path.length)
	var i := clampi(along.bsearch(s), 1, along.size() - 1)
	var span := maxf(along[i] - along[i - 1], 0.001)
	return [points[i - 1].lerp(points[i], (s - along[i - 1]) / span), points[i - 1].direction_to(points[i])]
