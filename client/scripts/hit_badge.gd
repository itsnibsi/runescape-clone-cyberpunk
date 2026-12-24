extends RefCounted
## The backing of a number that rises from a blow: a flat badge whose shape and colour say what kind of blow it was, so
## colour is never the only cue. Drawn once per kind into a small texture and kept.

const SIDE := 56
const EDGE := Color(0.07, 0.05, 0.04)

## Fill colours by kind; no two share one.
const FILLS := {
	"hit": Color(0.78, 0.16, 0.12),
	"miss": Color(0.36, 0.46, 0.58),
	"guarded": Color(0.18, 0.46, 0.86),
	"sure": Color(0.86, 0.58, 0.08),
	"over_time": Color(0.36, 0.62, 0.20),
	"parried": Color(0.80, 0.78, 0.70),
}

static var _made := {}

static func fill(kind: String) -> Color:
	return FILLS.get(kind, FILLS.hit)

## The outline of a kind's shape in a unit square centred on the origin: a hit is an octagon, a miss a circle, a guarded
## blow a shield, a sure one a diamond, one over time a hexagon and a parried one a star.
static func shape(kind: String) -> PackedVector2Array:
	var out := PackedVector2Array()
	match kind:
		"miss":
			for i in 24:
				out.append(Vector2.from_angle(TAU * i / 24.0) * 0.5)
		"guarded":
			out = PackedVector2Array([Vector2(-0.46, -0.44), Vector2(0.46, -0.44), Vector2(0.46, 0.06),
				Vector2(0.0, 0.5), Vector2(-0.46, 0.06)])
		"sure":
			out = PackedVector2Array([Vector2(0.0, -0.52), Vector2(0.52, 0.0), Vector2(0.0, 0.52), Vector2(-0.52, 0.0)])
		"parried":
			for i in 16:
				out.append(Vector2.from_angle(TAU * i / 16.0) * (0.54 if i % 2 == 0 else 0.38))
		"over_time":
			for i in 6:
				out.append(Vector2.from_angle(TAU * (i + 0.5) / 6.0) * 0.52)
		_:
			for i in 8:
				out.append(Vector2.from_angle(TAU * (i + 0.5) / 8.0) * 0.52)
	return out

## Let go of the drawn textures (on the way out, so the renderer is not left holding them).
static func release() -> void:
	_made.clear()

static func texture(kind: String) -> Texture2D:
	if not _made.has(kind):
		_made[kind] = _draw(kind)
	return _made[kind]

static func _draw(kind: String) -> Texture2D:
	var outer := shape(kind)
	var inner := PackedVector2Array()
	for point in outer:
		inner.append(point * 0.84)
	var image := Image.create(SIDE, SIDE, false, Image.FORMAT_RGBA8)
	var colour := fill(kind)
	for y in SIDE:
		for x in SIDE:
			var covered := 0.0
			var inside := 0.0
			for sample in 4:
				var p := (Vector2(x, y) + Vector2(0.25 + 0.5 * (sample % 2), 0.25 + 0.5 * (sample / 2))) / SIDE - Vector2(0.5, 0.5)
				if Geometry2D.is_point_in_polygon(p, outer):
					covered += 0.25
					if Geometry2D.is_point_in_polygon(p, inner):
						inside += 0.25
			if covered > 0.0:
				var mixed := EDGE.lerp(colour, inside / covered)
				image.set_pixel(x, y, Color(mixed, covered * 0.96))
	return ImageTexture.create_from_image(image)
