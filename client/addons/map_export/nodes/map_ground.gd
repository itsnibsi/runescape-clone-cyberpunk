@tool
extends Node3D
## A rectangle of ground. The node sits on its south-west corner; it extends east (+x) and north (-z).
## Later nodes paint over earlier ones. Tiles with no ground are outside the map.

const Snap := preload("res://addons/map_export/nodes/snap.gd")
const COLORS := {
	"dirt": Color(0.35, 0.28, 0.21),
	"gravel": Color(0.40, 0.39, 0.36),
	"concrete": Color(0.52, 0.51, 0.48),
	"grass": Color(0.30, 0.36, 0.20),
	"water": Color(0.19, 0.27, 0.27),
}

@export_enum("dirt", "gravel", "concrete", "grass", "water") var surface := "dirt":
	set(value):
		surface = value
		_rebuild()
@export var size := Vector2i(4, 4):
	set(value):
		size = value.max(Vector2i.ONE)
		_rebuild()

var _mesh: MeshInstance3D

func _ready() -> void:
	_rebuild()
	Snap.watch(self)

func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSFORM_CHANGED:
		Snap.to_corner(self)

func _rebuild() -> void:
	if not is_inside_tree():
		return
	if _mesh == null:
		_mesh = MeshInstance3D.new()
		add_child(_mesh, false, Node.INTERNAL_MODE_BACK)
	var plane := PlaneMesh.new()
	plane.size = Vector2(size)
	_mesh.mesh = plane
	# Each later sibling sits a hair higher, so it wins where they overlap.
	_mesh.position = Vector3(size.x / 2.0, get_index() * 0.001, -size.y / 2.0)
	var material := StandardMaterial3D.new()
	material.albedo_color = COLORS.get(surface, Color.MAGENTA)
	material.roughness = 0.15 if surface == "water" else 1.0
	_mesh.material_override = material
