@tool
extends Node3D
## Where an NPC lives. Not shown in the game yet (NPCs appear with the interaction layer).

const Snap := preload("res://addons/map_export/nodes/snap.gd")
const Marker := preload("res://addons/map_export/nodes/marker.gd")

## Content key, e.g. `npc.dockhand_mara`.
@export var key := ""

func _ready() -> void:
	Marker.add(self, key, Color(0.42, 0.55, 0.30))
	Snap.watch(self)

func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSFORM_CHANGED:
		Snap.to_centre(self)
