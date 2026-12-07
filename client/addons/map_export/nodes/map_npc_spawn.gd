@tool
extends Node3D
## Where an NPC lives. For one that gets about, set `wander` or give it `map_waypoint.gd` children as a route.

const Snap := preload("res://addons/map_export/nodes/snap.gd")
const Marker := preload("res://addons/map_export/nodes/marker.gd")

## Content key, e.g. `npc.dockhand_mara`.
@export var key := ""
## Strolls at random up to this many tiles from here (0 stays put).
@export_range(0, 16) var wander := 0

func _ready() -> void:
	Marker.add(self, key, Color(0.42, 0.55, 0.30))
	Snap.watch(self)

func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSFORM_CHANGED:
		Snap.to_centre(self)
