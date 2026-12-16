extends Node3D
## A Line platform, `long` tiles long and 2 wide, built from its style: a slab with a painted edge on the rail side, a
## canopy on posts, lamps, two benches and a bin. It stands with its first tile at the model's origin.

const Blocks := preload("res://scripts/models/blocks.gd")

## "rust", "soot" or "clean": the paint and the wear.
@export var style := "rust"
## Tiles from end to end. The object's `width` in `line.toml` must say the same.
@export var long := 10

const WIDE := 2.0
## Brakeman's Cross has a loading dock instead of a slab. The ground under it is raised; the model brings the walls.
const Dock := preload("res://models/line/dock.glb")
const Canopy := preload("res://models/cross/platform_canopy.tscn")

func _ready() -> void:
	var look: Dictionary = {
		"rust": {"slab": Color(0.36, 0.34, 0.31), "roof": Color(0.40, 0.25, 0.17), "post": Color(0.30, 0.27, 0.24),
			"edge": Color(0.62, 0.50, 0.20), "bench": Color(0.35, 0.25, 0.16)},
		"soot": {"slab": Color(0.16, 0.15, 0.15), "roof": Color(0.14, 0.14, 0.15), "post": Color(0.20, 0.19, 0.19),
			"edge": Color(0.38, 0.32, 0.16), "bench": Color(0.22, 0.20, 0.18)},
		"clean": {"slab": Color(0.58, 0.57, 0.54), "roof": Color(0.30, 0.46, 0.40), "post": Color(0.78, 0.78, 0.74),
			"edge": Color(0.85, 0.70, 0.18), "bench": Color(0.45, 0.32, 0.18)},
	}[style]
	var length := float(long)
	var middle := (length - 1.0) / 2.0
	# The rail is on the -z side: a tile row further than the platform's far edge.
	var near := -WIDE + 0.5
	if style == "rust":
		add_child(Dock.instantiate())
		add_child(Canopy.instantiate())
		return
	else:
		Blocks.box(self, Vector3(middle, 0.03, -0.5), Vector3(length, 0.06, WIDE), look.slab)
		Blocks.box(self, Vector3(middle, 0.07, near + 0.06), Vector3(length, 0.02, 0.16), look.edge)
	var posts := roundi((length - 1.0) / 3.0) + 1
	for i in posts:
		var x := 0.5 + float(i) * (length - 1.0) / float(posts - 1)
		Blocks.box(self, Vector3(x, 1.2, 0.35), Vector3(0.1, 2.4, 0.1), look.post)
	Blocks.box(self, Vector3(middle, 2.45, -0.3), Vector3(length, 0.1, 1.6), look.roof, false, true)
	var lamps := maxi(2, roundi(length / 3.5))
	for i in lamps:
		var x := 1.5 + float(i) * (length - 3.0) / float(lamps - 1)
		Blocks.box(self, Vector3(x, 2.3, -0.1), Vector3(0.3, 0.08, 0.2), Color(1.0, 0.72, 0.38), true)
	for i in long / 5:
		var x := 2.5 + float(i) * 5.0
		Blocks.box(self, Vector3(x, 0.4, 0.2), Vector3(1.4, 0.08, 0.4), look.bench)
		Blocks.box(self, Vector3(x, 0.2, 0.2), Vector3(1.3, 0.2, 0.3), look.post)
	Blocks.tube(self, Vector3(length - 0.9, 0.4, 0.2), 0.2, 0.8, look.post)
