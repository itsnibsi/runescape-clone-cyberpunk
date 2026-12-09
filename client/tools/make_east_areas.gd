extends SceneTree
## Lays out the six squares east of the junction along the rail line (x 192..575, y 0..63) as area scenes:
## `godot --headless --path client -s res://tools/make_east_areas.gd [-- --force]`, then export the maps.
## A one-off starting point: the scenes are the source of truth afterwards, so an existing one is left alone.
##
## Lines that run through every square, continuing the outskirts: the canal (y 6..10, ending at the highway), the dirt
## road (y 31..33) and the rail (y 45).

const Scatter := preload("res://addons/map_export/scatter.gd")
const DIR := "res://areas/"

var force := false

func _initialize() -> void:
	force = "--force" in OS.get_cmdline_user_args()
	_wasteland()
	_cokeworks()
	_highway()
	_outer_suburb()
	_pleasant_acres()
	_end_of_road()
	quit()

## The shared ground and lines of square `sx` (3..8). `canal` is how far east the water still runs.
func _begin(area: String, sx: int, base: String, canal := true) -> RefCounted:
	var a := Scatter.new(area, 1000 + sx)
	var x := sx * 64
	a.ground(base, x, 0, 64, 64)
	a.ground("gravel", x, 43, 64, 5)
	a.ground("dirt", x, 31, 64, 3)
	if canal:
		a.ground("dirt", x, 11, 64, 3)
		a.ground("water", x, 6, 64, 5)
		a.reserve(x, 6, 64, 8)
	a.reserve(x, 30, 64, 5)
	a.reserve(x, 44, 64, 3)
	return a

func _rail(a: RefCounted, sx: int, from := 0, to := 64) -> void:
	for x in range(sx * 64 + from, sx * 64 + to):
		a.object("object.rail", x, 45)

## Woods along the north and south edges, so the end of the land is never a bare line.
func _treelines(a: RefCounted, sx: int) -> void:
	a.scatter("treeline", sx * 64, 0, 64, 4)
	a.scatter("treeline", sx * 64, 60, 64, 4)

func _done(a: RefCounted, path: String) -> void:
	a.save(DIR + path + ".tscn", force)
	a.root.free()

func _wasteland() -> void:
	var a := _begin("wasteland", 3, "gravel")
	_rail(a, 3)
	_treelines(a, 3)
	a.object("object.derailed_wagon", 214, 49)
	a.scatter("scrapyard", 192, 48, 40, 12)
	a.scatter("wasteland", 192, 14, 64, 16)
	a.scatter("wasteland", 192, 35, 64, 8)
	a.scatter("wasteland", 232, 48, 24, 12)
	_done(a, "rust_belt/wasteland")

func _cokeworks() -> void:
	var a := _begin("cokeworks", 4, "gravel")
	_rail(a, 4)
	a.ground("concrete", 264, 48, 48, 14)
	# The ovens in a row at the back, chimneys beside them, the waste heaps between them and the line.
	for x: int in [270, 274, 278, 282]:
		a.object("object.coke_oven", x, 56)
	a.object("object.chimney", 290, 57)
	a.object("object.chimney", 297, 57)
	for at: Vector2i in [Vector2i(268, 50), Vector2i(273, 49), Vector2i(279, 51), Vector2i(286, 49), Vector2i(292, 51),
			Vector2i(299, 49), Vector2i(304, 53)]:
		a.object("object.coke_slag", at.x, at.y)
	a.object("object.yard_lamp", 267, 55)
	a.object("object.yard_lamp", 296, 53)
	a.object("object.burn_barrel", 276, 53)
	a.scatter("scrapyard", 264, 48, 48, 12, 0.5)
	a.scatter("treeline", 256, 60, 8, 4)
	a.scatter("treeline", 312, 60, 8, 4)
	a.scatter("treeline", 256, 0, 64, 4)
	a.scatter("scrapyard", 256, 14, 64, 16, 0.6)
	a.scatter("wasteland", 256, 35, 64, 8)
	_done(a, "rust_belt/cokeworks")

func _highway() -> void:
	var a := _begin("dead_highway", 5, "dirt")
	a.ground("concrete", 348, 0, 10, 64)
	a.reserve(348, 0, 10, 64)
	_rail(a, 5)
	# Barriers along both sides, open where the road, the line and an old slip way cross.
	for y in range(0, 64):
		if y in range(15, 19) or y in range(29, 36) or y in range(42, 49):
			continue
		if y not in range(5, 15):
			a.object("object.road_barrier", 348, y, 1)
			a.object("object.road_barrier", 357, y, 3)
	for y: int in [2, 20, 38, 54]:
		a.object("object.overpass_pillar", 344, y)
		a.object("object.overpass_pillar", 360, y)
	for at: Array in [[350, 4, 0], [353, 22, 1], [350, 38, 0], [354, 52, 2], [351, 58, 1]]:
		a.object("object.covered_car", at[0], at[1], at[2])
	_treelines(a, 5)
	a.scatter("wasteland", 320, 14, 22, 16)
	a.scatter("wasteland", 364, 14, 20, 16)
	a.scatter("meadow", 364, 35, 20, 8)
	a.scatter("wasteland", 320, 48, 22, 12)
	a.scatter("meadow", 364, 48, 20, 12)
	_done(a, "cul_de_sacs/dead_highway")

## A house facing south (its back to the north) or north, on the 4 x 4 tiles whose south-west corner is `(x, y)`.
func _house(a: RefCounted, key: String, x: int, y: int, faces_south: bool) -> void:
	if faces_south:
		a.object(key, x, y)
	else:
		a.object(key, x + 3, y + 3, 2)

const HOUSES := ["object.house_beige", "object.house_green", "object.house_blue"]

func _outer_suburb() -> void:
	var a := _begin("outer_streets", 6, "grass", false)
	_rail(a, 6)
	a.ground("concrete", 392, 18, 52, 3)
	a.ground("concrete", 416, 12, 3, 22)
	a.reserve(392, 17, 52, 5)
	a.reserve(415, 12, 5, 22)
	var n := 0
	for x: int in [394, 402, 408, 422, 430, 438]:
		_house(a, HOUSES[n % 3], x, 22, true)
		_house(a, HOUSES[(n + 1) % 3], x, 12, false)
		a.object("object.mailbox", x + 4, 21)
		n += 1
	a.object("object.street_lamp", 414, 21)
	a.object("object.covered_car", 426, 16)
	_treelines(a, 6)
	a.scatter("meadow", 384, 4, 64, 8)
	a.scatter("meadow", 384, 26, 30, 4)
	a.scatter("meadow", 420, 26, 28, 4)
	a.scatter("meadow", 384, 35, 64, 8)
	a.scatter("meadow", 384, 48, 64, 12)
	_done(a, "cul_de_sacs/outer_streets")

func _pleasant_acres() -> void:
	var a := _begin("pleasant_acres", 7, "grass", false)
	_rail(a, 7)
	# Streets: one across the estate and one up through the gate to the road.
	a.ground("concrete", 458, 14, 44, 3)
	a.ground("concrete", 478, 14, 4, 17)
	a.reserve(456, 13, 48, 5)
	a.reserve(477, 13, 6, 18)
	# The hedge all round, open at the gate. A hedge stands on an edge: 0 north, 1 west, 2 south, 3 east.
	for x in range(454, 506):
		a.object("object.hedge", x, 2, 2)
		if x not in range(478, 482):
			a.object("object.hedge", x, 28, 0)
	for y in range(2, 29):
		a.object("object.hedge", 454, y, 1)
		a.object("object.hedge", 505, y, 3)
	a.object("object.estate_gate", 478, 28)
	var n := 0
	for x: int in [458, 465, 490, 497]:
		_house(a, HOUSES[n % 3], x, 19, true)
		_house(a, HOUSES[(n + 2) % 3], x, 8, false)
		a.object("object.mailbox", x + 4, 18)
		n += 1
	# The commissary and the strongroom face the street from a small square beside the gate.
	a.ground("concrete", 469, 18, 20, 7)
	a.reserve(469, 17, 20, 9)
	for x in range(470, 474):
		a.object("object.awning", x, 22)
	a.object("object.stall_counter", 472, 21)
	a.npc("npc.acres_grocer", 472, 22)
	a.object("object.crate", 470, 23)
	a.object("object.stall_counter", 485, 21)
	a.npc("npc.acres_teller", 485, 22)
	a.object("object.strongbox", 486, 23)
	a.object("object.bench", 475, 24)
	a.npc("npc.acres_chair", 476, 18)
	a.npc("npc.acres_guard", 477, 29)
	a.npc("npc.acres_resident", 464, 15, 3)
	a.npc("npc.acres_resident", 495, 15, 3)
	for at: Vector2i in [Vector2i(477, 24), Vector2i(482, 18), Vector2i(463, 18), Vector2i(496, 18)]:
		a.object("object.street_lamp", at.x, at.y)
	a.scatter("lawn", 456, 4, 48, 8)
	_treelines(a, 7)
	a.scatter("meadow", 448, 14, 5, 16)
	a.scatter("meadow", 507, 14, 5, 16)
	a.scatter("meadow", 448, 35, 64, 8)
	a.scatter("meadow", 448, 48, 64, 12)
	_done(a, "cul_de_sacs/pleasant_acres")

func _end_of_road() -> void:
	var a := _begin("end_of_road", 8, "grass", false)
	_rail(a, 8, 0, 56)
	# Where the milestone stops: a washed-out channel across everything, with the road and line ending at it.
	a.ground("water", 566, 0, 10, 64)
	a.reserve(562, 0, 14, 64)
	a.object("object.derailed_wagon", 560, 45)
	for y in range(30, 35):
		a.object("object.road_barrier", 563, y, 3)
	a.object("object.covered_car", 558, 31, 1)
	_treelines(a, 8)
	a.scatter("meadow", 512, 4, 50, 26)
	a.scatter("meadow", 512, 35, 50, 8)
	a.scatter("meadow", 512, 48, 50, 12)
	_done(a, "cul_de_sacs/end_of_road")
