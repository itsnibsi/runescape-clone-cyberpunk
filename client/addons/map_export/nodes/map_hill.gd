@tool
extends Node3D
## Shapes the ground; the node sits on a tile corner. Heights are kept in quarter metres, and a tile that climbs more
## than a metre cannot be walked on, so a short slope makes a cliff.
##
## - `raise` adds `height` metres (negative digs). Hills add up.
## - `flatten` pulls the ground to `height`, whatever the hills under it do.
## - `ramp` (a rectangle only) runs from `height` at its south or west end to `end_height` at the other.
##
## A circle (`size` zero) is centred on the node: full effect out to `top` tiles, fading to nothing at `radius`. A
## rectangle has the node at its south-west corner, is `size` tiles east and north, and fades over `skirt` tiles
## outside it (0 leaves a cliff or a step). Flatten and ramp are applied after every hill, in scene order.

const Snap := preload("res://addons/map_export/nodes/snap.gd")

@export_enum("raise", "flatten", "ramp") var mode := "raise"
@export var height := 2.0
@export_group("Circle")
@export var radius := 8.0
@export var top := 2.0
@export_group("Rectangle")
@export var size := Vector2i.ZERO
@export var skirt := 0.0
@export var end_height := 0.0
@export_enum("east", "north") var along := "east"

func _ready() -> void:
	Snap.watch(self)
	if Engine.is_editor_hint():
		_outline()

func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSFORM_CHANGED:
		Snap.to_corner(self)

## The area it covers, drawn in the editor as it was when the scene was opened.
func _outline() -> void:
	var lines := ImmediateMesh.new()
	var points := PackedVector3Array()
	if size == Vector2i.ZERO:
		for i in 33:
			var turn := TAU * i / 32.0
			points.append(Vector3(cos(turn) * radius, 0.3, sin(turn) * radius))
	else:
		for corner: Vector2i in [Vector2i.ZERO, Vector2i(size.x, 0), size, Vector2i(0, size.y), Vector2i.ZERO]:
			points.append(Vector3(corner.x, 0.3, -corner.y))
	lines.surface_begin(Mesh.PRIMITIVE_LINE_STRIP)
	for point in points:
		lines.surface_add_vertex(point)
	lines.surface_end()
	var drawn := MeshInstance3D.new()
	drawn.mesh = lines
	var material := StandardMaterial3D.new()
	material.albedo_color = Color(0.9, 0.6, 0.2)
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	drawn.material_override = material
	add_child(drawn, false, Node.INTERNAL_MODE_BACK)
