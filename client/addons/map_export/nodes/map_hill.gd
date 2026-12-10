@tool
extends Node3D
## Raises the ground (or digs it, with a negative `height`) in a circle round the tile corner the node sits on: level at
## `height` metres out to `top` tiles, then sloping to nothing at `radius`. Hills add up. Heights are kept in quarter
## metres, and a tile that climbs more than a metre cannot be walked on, so a short slope makes a cliff.

const Snap := preload("res://addons/map_export/nodes/snap.gd")

@export var radius := 8.0
@export var top := 2.0
@export var height := 2.0

func _ready() -> void:
	Snap.watch(self)

func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSFORM_CHANGED:
		Snap.to_corner(self)
