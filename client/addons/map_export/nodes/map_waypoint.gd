@tool
extends Node3D
## One stop of an NPC's route. Add it as a child of the NPC's spawn node; they are walked in the order of the children.

const Snap := preload("res://addons/map_export/nodes/snap.gd")
const Marker := preload("res://addons/map_export/nodes/marker.gd")

func _ready() -> void:
	Marker.add(self, "stop %d" % (get_index() + 1), Color(0.55, 0.45, 0.20))
	Snap.watch(self)

func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSFORM_CHANGED:
		Snap.to_centre(self)
