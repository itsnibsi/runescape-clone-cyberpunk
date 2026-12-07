@tool
extends Node3D
## Where new characters start. Exactly one across all areas.

const Snap := preload("res://addons/map_export/nodes/snap.gd")
const Marker := preload("res://addons/map_export/nodes/marker.gd")

func _ready() -> void:
	Marker.add(self, "player spawn", Color(0.78, 0.42, 0.16))
	Snap.watch(self)

func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSFORM_CHANGED:
		Snap.to_centre(self)
