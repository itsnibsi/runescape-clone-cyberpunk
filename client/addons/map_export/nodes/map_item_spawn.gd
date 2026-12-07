@tool
extends Node3D
## Where an item lies, coming back a while after someone picks it up.

const Snap := preload("res://addons/map_export/nodes/snap.gd")
const Marker := preload("res://addons/map_export/nodes/marker.gd")

## Content key, e.g. `item.scrap_steel`.
@export var key := ""

func _ready() -> void:
	Marker.add(self, key, Color(0.78, 0.55, 0.18))
	Snap.watch(self)

func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSFORM_CHANGED:
		Snap.to_centre(self)
