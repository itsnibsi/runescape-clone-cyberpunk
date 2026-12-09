@tool
extends Node3D
## Root of an area scene. Keep it at the origin; `area` is the scene's file name. `plane` is the area's level: 0 the
## ground, below ground negative (a cellar, a tunnel, the metro), upper floors positive. One area may hold other levels
## too, under `map_level.gd` nodes.

@export var area := ""
@export var plane := 0
