extends Node3D
## A Line tram car, 2 tiles wide and 6 long, nose towards +z: the kit's body (`works/tram_body`), its two sliding doors and
## a lamp inside, so a tram that comes in lights the platform.

const Body := preload("res://models/neon/works/tram_body.glb")
const Door := preload("res://models/neon/works/tram_door.glb")
## Where a door hangs, and how far it slides along the car.
const DOOR_AT := Vector3(0.93, 1.27, 0.0)
const SLIDE := 1.0

var _doors: Array[Node3D] = []

func _ready() -> void:
	add_child(Body.instantiate())
	for side: float in [-1.0, 1.0]:
		var door: Node3D = Door.instantiate()
		door.position = DOOR_AT * Vector3(side, 1.0, 1.0)
		if side < 0.0:
			door.rotation.y = PI
		add_child(door)
		_doors.append(door)
	var lamp := OmniLight3D.new()
	lamp.position = Vector3(0.0, 1.9, 0.0)
	lamp.light_color = Color(1.0, 0.80, 0.55)
	lamp.light_energy = 1.6
	lamp.omni_range = 7.0
	lamp.distance_fade_enabled = true
	lamp.distance_fade_begin = 45.0
	lamp.distance_fade_length = 15.0
	add_child(lamp)

## 0 closed to 1 open.
func open_doors(amount: float) -> void:
	for door in _doors:
		door.position.z = amount * SLIDE
