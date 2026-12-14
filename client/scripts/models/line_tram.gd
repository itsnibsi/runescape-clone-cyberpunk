extends Node3D
## A Line tram car: 2 tiles wide and 6 long, nose towards +z. Patched panels in three paints, a skirt and roof pillars
## with the windows left open between them (so a rider shows), lit panes, a headlamp, doors and a number on the nose.

const Blocks := preload("res://scripts/models/blocks.gd")

const LONG := 6.0
const WIDE := 1.9
const RUST := Color(0.46, 0.27, 0.18)
const OCHRE := Color(0.66, 0.50, 0.20)
const MOSS := Color(0.30, 0.38, 0.30)
const STEEL := Color(0.30, 0.30, 0.31)

## The doors slide open while the tram stands at a stop.
var _doors: Array[Node3D] = []

func _ready() -> void:
	var half := LONG / 2.0
	Blocks.box(self, Vector3(0.0, 0.42, 0.0), Vector3(WIDE, 0.12, LONG), STEEL)
	for side: float in [-1.0, 1.0]:
		var x := side * (WIDE / 2.0 - 0.04)
		# The skirt, in patches of three paints.
		for i in 3:
			var z := -half + 1.0 + float(i) * 2.0
			Blocks.box(self, Vector3(x, 0.8, z), Vector3(0.08, 0.64, 1.94), [RUST, OCHRE, MOSS][(i + int(side > 0.0)) % 3])
		# Pillars between the windows, and the lit panes in the middle of each bay.
		for i in 4:
			var z := -half + 0.05 + float(i) * 1.97
			Blocks.box(self, Vector3(x, 1.5, z), Vector3(0.1, 1.5, 0.12), STEEL)
		for i in 3:
			var z := -half + 1.0 + float(i) * 2.0
			Blocks.box(self, Vector3(x, 2.15, z), Vector3(0.06, 0.18, 1.7), Color(1.0, 0.82, 0.5), true)
		# A door in the middle bay.
		var door := Blocks.box(self, Vector3(x, 1.05, 0.0), Vector3(0.12, 1.4, 0.9), STEEL)
		_doors.append(door)
	Blocks.box(self, Vector3(0.0, 2.34, 0.0), Vector3(WIDE + 0.1, 0.12, LONG), RUST)
	Blocks.box(self, Vector3(0.0, 2.42, -0.4), Vector3(0.9, 0.12, 1.4), STEEL)
	# Ends: a nose with a headlamp, a tail with a lamp, and a number.
	Blocks.box(self, Vector3(0.0, 1.4, half - 0.05), Vector3(WIDE, 1.9, 0.1), OCHRE)
	Blocks.box(self, Vector3(0.0, 1.0, half + 0.02), Vector3(0.5, 0.2, 0.06), Color(1.0, 0.9, 0.6), true)
	Blocks.words(self, Vector3(0.0, 1.8, half + 0.01), "LINE 4", 0.006, Color(0.12, 0.11, 0.1))
	Blocks.box(self, Vector3(0.0, 1.4, -half + 0.05), Vector3(WIDE, 1.9, 0.1), RUST)
	Blocks.box(self, Vector3(0.6, 1.0, -half - 0.02), Vector3(0.2, 0.15, 0.06), Color(0.9, 0.2, 0.15), true)
	for z: float in [-2.0, 2.0]:
		for x: float in [-0.7, 0.7]:
			Blocks.tube(self, Vector3(x, 0.2, z), 0.2, 0.12, STEEL, true)

## 0 closed to 1 open.
func open_doors(amount: float) -> void:
	for i in _doors.size():
		_doors[i].position.z = amount * 0.9
