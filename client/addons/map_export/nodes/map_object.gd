@tool
extends Node3D
## A placed object: the root of a piece scene. The node sits on the middle of its anchor tile; a bigger footprint
## extends east and north of it and turns about it. A wall stands on the anchor's north edge before turning.

const Snap := preload("res://addons/map_export/nodes/snap.gd")

## Content key, e.g. `object.slag_heap`.
@export var key := ""

func _ready() -> void:
	Snap.watch(self)

func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSFORM_CHANGED:
		Snap.to_centre(self)
