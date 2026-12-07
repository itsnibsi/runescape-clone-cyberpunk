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

var _model: Node3D

func _ready() -> void:
	_rebuild()
	Snap.watch(self)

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
		Snap.to_centre(self)
