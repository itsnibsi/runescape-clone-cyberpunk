extends Node3D
## A Line departures board: a post and a lit panel that says LINE and the name of the stop.

const Blocks := preload("res://scripts/models/blocks.gd")

@export var stop_name := ""

func _ready() -> void:
	Blocks.box(self, Vector3(0.0, 0.9, 0.0), Vector3(0.12, 1.8, 0.12), Color(0.24, 0.23, 0.22))
	Blocks.box(self, Vector3(0.0, 1.7, 0.0), Vector3(1.2, 0.8, 0.1), Color(0.10, 0.11, 0.12))
	Blocks.box(self, Vector3(0.0, 2.15, 0.0), Vector3(1.2, 0.06, 0.12), Color(1.0, 0.72, 0.38), true)
	Blocks.words(self, Vector3(0.0, 1.9, 0.06), "LINE", 0.012, Color(1.0, 0.75, 0.42))
	Blocks.words(self, Vector3(0.0, 1.62, 0.06), stop_name, 0.0065, Color(0.86, 0.84, 0.78))
	Blocks.words(self, Vector3(0.0, 1.4, 0.06), "Departures", 0.0045, Color(0.55, 0.62, 0.64))
