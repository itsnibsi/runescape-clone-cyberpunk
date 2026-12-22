extends MeshInstance3D
## Where the walls of one square stand, as strips on their edges, to be read from straight above, where a wall itself
## shows only its thin top. A solid wall is a whole strip, a doorway (one walked through) only its two ends, a fence or
## rail a dashed one. A child of the square's root, so it is shown and freed with the square.

const TileSpace := preload("res://scripts/tile_space.gd")

## Unlike the grid, the selection, the mirror, zones and routes.
const COLOR := Color("c43cff")
const EDGE := Color(0.05, 0.02, 0.08, 0.85)
const LIFT := 0.06
## `[width, the stretches of the edge drawn, from 0 to 1]`.
const STYLES := {
	"solid": [0.14, [Vector2(0.0, 1.0)]],
	"door": [0.14, [Vector2(0.0, 0.22), Vector2(0.78, 1.0)]],
	"fence": [0.09, [Vector2(0.04, 0.2), Vector2(0.3, 0.45), Vector2(0.55, 0.7), Vector2(0.8, 0.96)]],
}
## The ends of the edge `rot` of a tile, from its south-west corner: north, west, south, east.
const ENDS := [[Vector2(0, 1), Vector2(1, 1)], [Vector2(0, 0), Vector2(0, 1)], [Vector2(0, 0), Vector2(1, 0)],
	[Vector2(1, 0), Vector2(1, 1)]]

## What is drawn: `Vector3i(x, y, rot) -> style`.
var edges := {}
## Each wall's strips, kept: a full square has hundreds, and few change at a time.
## `Vector3i(x, y, rot) -> [style, strength, rim points, rim colors, points, colors]`.
var _made := {}

## The style of a wall's definition. The definitions say whether a wall is walked through but not whether it is seen
## through, so a fence is told by its key.
static func style_of(key: String, def: Dictionary) -> String:
	if not def.get("blocks_walk", true):
		return "door"
	return "fence" if key.contains("fence") or key.contains("rail") else "solid"

## `walls` is `[Vector2i tile, rot, style, strength]` each.
func draw(walls: Array, level: int) -> void:
	edges.clear()
	var under := PackedVector3Array()
	var under_colors := PackedColorArray()
	var over := PackedVector3Array()
	var over_colors := PackedColorArray()
	for wall: Array in walls:
		var at := Vector3i(wall[0].x, wall[0].y, wall[1])
		edges[at] = wall[2]
		var made: Array = _made.get(at, [])
		if made.is_empty() or made[0] != wall[2] or made[1] != wall[3]:
			made = _make(wall[0], wall[1], wall[2], wall[3], level)
			_made[at] = made
		under.append_array(made[2])
		under_colors.append_array(made[3])
		over.append_array(made[4])
		over_colors.append_array(made[5])
	var built := mesh as ArrayMesh
	built.clear_surfaces()
	if over.is_empty():
		return
	# The dark rims first, so that no strip's rim lies over its neighbour.
	under.append_array(over)
	under_colors.append_array(over_colors)
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = under
	arrays[Mesh.ARRAY_COLOR] = under_colors
	built.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)

## Drop what is kept of the walls on `tiles`, whose ground moved. True if there were any.
func forget(tiles: Dictionary) -> bool:
	var any := false
	for at: Vector3i in _made.keys():
		if tiles.has(Vector2i(at.x, at.y)):
			_made.erase(at)
			any = true
	return any

static func _make(tile: Vector2i, rot: int, style_name: String, strength: float, level: int) -> Array:
	var under := PackedVector3Array()
	var under_colors := PackedColorArray()
	var over := PackedVector3Array()
	var over_colors := PackedColorArray()
	var from: Vector2 = Vector2(tile) + ENDS[rot][0]
	var to: Vector2 = Vector2(tile) + ENDS[rot][1]
	var along := to - from
	var style: Array = STYLES[style_name]
	var half: float = style[0] / 2.0
	for stretch: Vector2 in style[1]:
		var a := from + along * stretch.x
		var b := from + along * stretch.y
		_strip(under, under_colors, a - along * 0.04, b + along * 0.04, half + 0.04, Color(EDGE, EDGE.a * strength), level)
		_strip(over, over_colors, a, b, half, Color(COLOR, strength), level)
	return [style_name, strength, under, under_colors, over, over_colors]

static func _strip(points: PackedVector3Array, colors: PackedColorArray, from: Vector2, to: Vector2, half: float, color: Color,
		level: int) -> void:
	var side := (to - from).orthogonal().normalized() * half
	var ground_from := 0.0 if level < 0 else TileSpace.ground(from)
	var ground_to := 0.0 if level < 0 else TileSpace.ground(to)
	var corners: Array[Vector3] = []
	for corner: Array in [[from + side, ground_from], [to + side, ground_to], [to - side, ground_to], [from - side, ground_from]]:
		var at: Vector2 = corner[0]
		# Relative to the square's root, which stands at its level's height.
		corners.append(Vector3(at.x, corner[1] + LIFT, -at.y))
	for i: int in [0, 1, 2, 0, 2, 3]:
		points.append(corners[i])
		colors.append(color)

static func material() -> StandardMaterial3D:
	var made := StandardMaterial3D.new()
	made.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	made.vertex_color_use_as_albedo = true
	made.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	made.cull_mode = BaseMaterial3D.CULL_DISABLED
	made.no_depth_test = true
	# Under the grid and what the tools draw.
	made.render_priority = 0
	return made
