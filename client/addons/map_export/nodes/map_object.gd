@tool
extends Node3D
## A placed object. The node sits on the middle of its anchor tile; a bigger footprint extends east and north of it
## and turns about it. A wall stands on the anchor's north edge before turning. The model comes from the catalogue.

const Snap := preload("res://addons/map_export/nodes/snap.gd")
const Catalogue := preload("res://addons/map_export/catalogue.gd")
const Models := preload("res://scripts/models.gd")

## Content key, e.g. `object.slag_heap`.
@export var key := "":
	set(value):
		key = value
		_rebuild()

## Drawn freely: drag, turn and scale it with the usual gizmos. It still belongs to the tile under it, shown in green,
## and that tile is all the game plays by. Not for walls.
@export var loose := false:
	set(value):
		loose = value
		_show_tile()
		if not loose and is_inside_tree():
			rotation = Vector3(0, roundf(rotation.y / (PI / 2.0)) * PI / 2.0, 0)
			scale = Vector3.ONE
			Snap.to_centre(self)

var _model: Node3D
var _tile: MeshInstance3D

func _show_tile() -> void:
	if not Engine.is_editor_hint() or not is_inside_tree():
		return
	if not loose:
		if _tile != null:
			_tile.free()
			_tile = null
		return
	if _tile == null:
		var quad := PlaneMesh.new()
		quad.size = Vector2.ONE
		var paint := StandardMaterial3D.new()
		paint.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		paint.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		paint.albedo_color = Color(0.4, 0.95, 0.2, 0.35)
		paint.no_depth_test = true
		quad.material = paint
		_tile = MeshInstance3D.new()
		_tile.mesh = quad
		add_child(_tile, false, Node.INTERNAL_MODE_BACK)
		_tile.top_level = true
	var at := global_position
	_tile.global_transform = Transform3D(Basis.IDENTITY, Vector3(floorf(at.x) + 0.5, at.y + 0.02, floorf(at.z) + 0.5))

func _ready() -> void:
	_rebuild()
	Snap.watch(self)
	_show_tile()

func _rebuild() -> void:
	if not is_inside_tree():
		return
	if _model != null:
		_model.free()
		_model = null
	if not key.is_empty():
		_model = Models.instance(Catalogue.model_of(key))
		# Internal: shown, but never saved into the area or exported.
		add_child(_model, false, Node.INTERNAL_MODE_BACK)

func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSFORM_CHANGED:
		if loose:
			_show_tile()
		else:
			Snap.to_centre(self)
