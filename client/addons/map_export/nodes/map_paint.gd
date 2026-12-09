@tool
extends Node3D
## Ground painted tile by tile, for shapes rectangles cannot make: coastlines, worn edges, woodland floor. The node sits
## on its south-west corner. `rows` run north to south, one letter a tile west to east (`d` dirt, `g` gravel, `c`
## concrete, `m` grass, `w` water), `.` for none. Ground nodes after it paint over it.

const Snap := preload("res://addons/map_export/nodes/snap.gd")
const Surfaces := preload("res://scripts/surfaces.gd")

@export var rows := PackedStringArray():
	set(value):
		rows = value
		_rebuild()

var _mesh: MeshInstance3D

func _ready() -> void:
	_rebuild()
	Snap.watch(self)

func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSFORM_CHANGED:
		Snap.to_corner(self)

## A picture of the tiles on one flat quad, for the editor.
func _rebuild() -> void:
	if not is_inside_tree() or rows.is_empty() or rows[0].is_empty():
		return
	if _mesh == null:
		_mesh = MeshInstance3D.new()
		add_child(_mesh, false, Node.INTERNAL_MODE_BACK)
	var colours := {}
	for surface: String in Surfaces.ALL:
		colours[Surfaces.ALL[surface].letter] = Surfaces.ALL[surface].color
	var wide := rows[0].length()
	var image := Image.create_empty(wide, rows.size(), false, Image.FORMAT_RGBA8)
	for row in rows.size():
		for column in mini(rows[row].length(), wide):
			image.set_pixel(column, row, colours.get(rows[row][column], Color(0, 0, 0, 0)))
	var plane := PlaneMesh.new()
	plane.size = Vector2(wide, rows.size())
	var material := StandardMaterial3D.new()
	material.albedo_texture = ImageTexture.create_from_image(image)
	material.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST
	material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA_SCISSOR
	material.roughness = 1.0
	_mesh.mesh = plane
	_mesh.position = Vector3(wide / 2.0, 0.0, -rows.size() / 2.0)
	_mesh.material_override = material
