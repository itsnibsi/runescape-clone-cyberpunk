extends SceneTree
## Draws the land around the junction as one piece, x -64..575 and y -64..127, and writes it as area scenes:
## `godot --headless --path client -s res://tools/make_world.gd [-- --force]`, then export the maps.
## A one-off starting point: the scenes are the source of truth afterwards, so an existing one is left alone.
##
## In order: the ground by biome (borders warped by noise, never straight), the lines that cross everything (roads,
## rail, canal, river), the places stamped on them, the plants and litter, in groves and clearings, and last the relief:
## hills and hollows wherever nothing needs level ground. The junction (x 0..95, y 0..63) is hand-made and left alone.

const Scatter := preload("res://addons/map_export/scatter.gd")
const Catalogue := preload("res://addons/map_export/catalogue.gd")
const DIR := "res://areas/"

const WEST := -64
const EAST := 576
const SOUTH := -64
const NORTH := 128
const WIDE := EAST - WEST
const TALL := NORTH - SOUTH
const JUNCTION := Rect2i(0, 0, 96, 64)

## Scene path -> the x range it holds.
const AREAS := [
	["rust_belt/outskirts", -64, 192], ["rust_belt/wasteland", 192, 256], ["rust_belt/cokeworks", 256, 320],
	["cul_de_sacs/dead_highway", 320, 384], ["cul_de_sacs/outer_streets", 384, 448],
	["cul_de_sacs/pleasant_acres", 448, 512], ["cul_de_sacs/end_of_road", 512, 576],
]

## Where each kind of country is centred; a tile takes the nearest, measured through noise so borders wander.
const BIOMES := [
	[-30, 100, "forest"], [45, 112, "forest"], [130, 112, "forest"], [215, 118, "forest"], [-45, -40, "forest"],
	[20, -48, "forest"], [300, 112, "forest"], [545, 105, "forest"], [330, -50, "forest"], [560, -45, "forest"],
	[-35, 35, "fields"], [-35, -2, "fields"], [75, -35, "fields"], [140, -48, "fields"], [200, -50, "fields"],
	[40, 30, "meadow"], [40, 82, "meadow"], [96, 90, "meadow"], [375, 95, "meadow"], [525, 20, "meadow"],
	[535, 70, "meadow"], [525, -15, "meadow"], [390, -5, "meadow"],
	[128, 22, "scrap"], [135, 74, "scrap"], [112, -10, "scrap"],
	[190, 25, "waste"], [232, 30, "waste"], [215, 80, "waste"], [250, -20, "waste"], [335, 35, "waste"],
	[320, -15, "waste"], [170, -22, "waste"], [345, 90, "waste"],
	[272, 55, "industrial"], [300, 52, "industrial"], [290, 18, "industrial"], [292, -8, "industrial"],
	[420, 20, "suburb"], [480, 18, "suburb"], [420, 78, "suburb"], [425, -30, "suburb"], [475, 75, "suburb"],
	[480, -30, "suburb"],
]

## The dirt road's course; it holds y 32 where the places along it expect it.
const ROAD := [[-64, 22], [-44, 26], [-20, 29], [0, 29], [96, 32], [124, 32], [152, 28], [186, 32], [228, 35],
	[262, 31], [296, 34], [330, 32], [360, 32], [392, 31], [440, 32], [466, 32], [492, 32], [520, 35], [545, 31],
	[563, 32]]
## The old concrete road south of everything, ending on the highway.
const OLD_ROAD := [[-64, -20], [-20, -24], [40, -19], [110, -23], [170, -15], [230, -26], [292, -31], [352, -21]]
## North out of the junction, into the woods.
const TRAIL := [[73, 63], [74, 78], [68, 92], [78, 108], [74, 127]]
## The canal runs dead straight past the junction, then turns south and leaves the map.
const CANAL := [[-64, 8], [361, 8], [368, 5], [373, -3], [373, -28], [367, -45], [370, -64]]

## Footbridges over the canal: the west column of each, three tiles wide. The one at 37 is in the junction scene.
const BRIDGES := [-32, 128, 226, 300]

## How the ground of each biome rolls: [chance of a rise or hollow, lowest, highest metres].
const RELIEF := {
	"forest": [0.75, -1.0, 2.5], "meadow": [0.6, -1.0, 2.0], "fields": [0.35, -0.5, 1.0], "scrap": [0.6, -1.5, 2.0],
	"waste": [0.8, -2.0, 2.5], "industrial": [0.45, -1.5, 2.0], "suburb": [0.3, -0.5, 1.0],
}
## Spoil heaps and knuckles of rock too steep to climb: [x, y, radius, top, metres].
const CRAGS := [
	[163, -45, 5, 3, 3.5], [248, 97, 6, 4, 4.0], [322, -50, 5, 3, 3.5], [92, 114, 6, 3, 4.5], [-50, 76, 5, 3, 3.5],
]
## The old quarry in the waste south of the road: a pit with cliffs for sides, and the one ramp down into it from the east.
const QUARRY := Rect2i(236, -57, 18, 12)
const QUARRY_RAMP := Rect2i(253, -53, 12, 4)
const QUARRY_DEPTH := 3.0

const HOUSES := ["object.house_beige", "object.house_green", "object.house_blue"]

var force := false
var _decks := {}  # bridge west column -> Vector2i(southmost, northmost) water row
var rng := RandomNumberGenerator.new()
var _ground := PackedByteArray()
var _areas := []  # [scatter, paint node, path, x0, x1]
var _taken := {}  # Vector2i -> true: kept clear of the dressing
var _level := {}  # Vector2i corner -> true: the ground stays at height 0 here
var _warp := _noise(11, 0.016)
var _patch := _noise(23, 0.037)
var _grove := _noise(37, 0.045)
var _fine := _noise(41, 0.19)

func _initialize() -> void:
	force = "--force" in OS.get_cmdline_user_args()
	rng.seed = 2026
	_ground.resize(WIDE * TALL)
	for entry: Array in AREAS:
		var scatter := Scatter.new(String(entry[0]).get_file(), 1)
		var paint: Node3D = scatter.paint(entry[1], SOUTH)
		_areas.append([scatter, paint, entry[0], entry[1], entry[2]])
	_land()
	_lines()
	_places()
	_dress()
	_relief()
	_save()
	_rail_yard()
	quit()

func _noise(seed_value: int, frequency: float) -> FastNoiseLite:
	var noise := FastNoiseLite.new()
	noise.seed = seed_value
	noise.frequency = frequency
	return noise

# ---- the grid ----

func _inside(x: int, y: int) -> bool:
	return x >= WEST and x < EAST and y >= SOUTH and y < NORTH

func _at(x: int, y: int) -> String:
	if not _inside(x, y):
		return ""
	var code := _ground[(y - SOUTH) * WIDE + x - WEST]
	return "" if code == 0 else String.chr(code)

func _lay(x: int, y: int, letter: String) -> void:
	if _inside(x, y) and not JUNCTION.has_point(Vector2i(x, y)):
		_ground[(y - SOUTH) * WIDE + x - WEST] = letter.unicode_at(0)

func _fill(x: int, y: int, width: int, length: int, letter: String) -> void:
	for tx in range(x, x + width):
		for ty in range(y, y + length):
			_lay(tx, ty, letter)

## An ellipse with a ragged edge.
func _blob(cx: int, cy: int, rx: float, ry: float, letter: String) -> void:
	for x in range(int(cx - rx * 1.3), int(cx + rx * 1.3) + 1):
		for y in range(int(cy - ry * 1.3), int(cy + ry * 1.3) + 1):
			var out := Vector2((x - cx) / rx, (y - cy) / ry).length()
			if out + _fine.get_noise_2d(x, y) * 0.35 <= 1.0:
				_lay(x, y, letter)

func _reserve(x: int, y: int, width: int, length: int) -> void:
	for tx in range(x, x + width):
		for ty in range(y, y + length):
			_taken[Vector2i(tx, ty)] = true

# ---- the ground ----

func _biome(x: int, y: int) -> String:
	var px := x + _warp.get_noise_2d(x, y) * 26.0
	var py := y + _warp.get_noise_2d(x + 977, y + 313) * 26.0
	var best := ""
	var nearest := INF
	for entry: Array in BIOMES:
		var d := Vector2(px - entry[0], py - entry[1]).length_squared()
		if d < nearest:
			nearest = d
			best = entry[2]
	return best

## How far outside the junction.
func _from_junction(x: int, y: int) -> float:
	var dx := maxi(maxi(-x, x - 95), 0)
	var dy := maxi(maxi(-y, y - 63), 0)
	return Vector2(dx, dy).length()

func _surface_of(biome: String, p: float) -> String:
	match biome:
		"forest":
			return "d" if p > 0.38 else "m"
		"fields":
			return "d" if p > 0.15 else "m"
		"meadow", "suburb":
			return "d" if p > 0.45 else "m"
		"scrap":
			return "g" if p > 0.15 else "d"
		"waste":
			if p < -0.32:
				return "m"
			return "g" if p > 0.22 else "d"
		_:
			return "c" if p > 0.34 else "g"

func _land() -> void:
	for x in range(WEST, EAST):
		for y in range(SOUTH, NORTH):
			var p := _patch.get_noise_2d(x, y)
			if _from_junction(x, y) < 10.0 + p * 8.0:
				_lay(x, y, "d" if p > 0.45 else "m")  # the junction's own grass carries on
			else:
				_lay(x, y, _surface_of(_biome(x, y), p))

# ---- the lines across everything ----

## The y of a course given as [x, y] points, eased between them.
func _course(points: Array, x: float) -> float:
	for i in points.size() - 1:
		var a: Array = points[i]
		var b: Array = points[i + 1]
		if x >= a[0] and x <= b[0]:
			return lerpf(a[1], b[1], smoothstep(0.0, 1.0, (x - a[0]) / float(b[0] - a[0])))
	return points[points.size() - 1][1]

## Every tile within `half` of the polyline `points`, with a ragged edge of `jag` tiles, gets `letter`.
func _stroke(points: Array, half: float, letter: String, jag := 0.0, keep := 0.0) -> void:
	for i in points.size() - 1:
		var a := Vector2(points[i][0], points[i][1])
		var b := Vector2(points[i + 1][0], points[i + 1][1])
		var steps := int(a.distance_to(b) * 2.0) + 1
		for s in steps + 1:
			var at := a.lerp(b, s / float(steps))
			var r := int(half + jag) + 1
			for x in range(int(at.x) - r, int(at.x) + r + 1):
				for y in range(int(at.y) - r, int(at.y) + r + 1):
					var reach := half + (_fine.get_noise_2d(x, y) * jag if jag > 0.0 else 0.0)
					if Vector2(x, y).distance_to(at) <= reach and (letter == "w" or _at(x, y) != "w"):
						_lay(x, y, letter)
						if keep > 0.0:
							_taken[Vector2i(x, y)] = true

func _lines() -> void:
	_stroke(OLD_ROAD, 2.6, "c", 1.0, 1.0)
	for x in range(WEST, 353):
		for y in range(-40, -6):
			if _at(x, y) == "c" and _fine.get_noise_2d(x * 0.6, y * 0.6) > 0.42:
				_lay(x, y, "d")  # broken through
	_stroke(TRAIL, 1.4, "d", 0.8, 1.0)
	for x in range(WEST, 564):
		var y := roundi(_course(ROAD, x))
		for dy in range(-2, 3):
			if absi(dy) < 2 or _fine.get_noise_2d(x, y + dy) > 0.25:
				_lay(x, y + dy, "d")
			_taken[Vector2i(x, y + dy)] = true
	for x in range(WEST, 564):
		for y in range(42, 49):
			if (y >= 43 and y <= 47) or _fine.get_noise_2d(x, y) > 0.15:
				_lay(x, y, "g")
			_taken[Vector2i(x, y)] = true
	_stroke(CANAL, 4.6, "d", 1.6, 1.0)
	_stroke(CANAL, 2.4, "w", 0.0, 1.0)
	for west: int in BRIDGES:
		_deck(west)
	# The river that closes the east end: straight through the middle, wandering outside it.
	for y in range(SOUTH, NORTH):
		var out := clampf(maxf(-y, y - 63) / 22.0, 0.0, 1.0)
		var west := 566 + roundi(out * (sin(y / 19.0) * 9.0 + _patch.get_noise_2d(0, y) * 4.0))
		for x in range(west - 4, EAST):
			if x >= west:
				_lay(x, y, "w")
			elif _at(x, y) != "w" and x >= west - 3 + int(_fine.get_noise_2d(x, y) * 2.0):
				_lay(x, y, "d")
		_reserve(west - 4, y, EAST - west + 4, 1)
	# The highway, north to south over everything, broken where nobody goes.
	for y in range(SOUTH, NORTH):
		for x in range(345, 361):
			if x >= 348 and x <= 357:
				var broken := (y < -8 or y > 70) and _fine.get_noise_2d(x * 0.5, y * 0.5) > 0.3
				_lay(x, y, "d" if broken else "c")
			elif _fine.get_noise_2d(x, y) > -0.1:
				_lay(x, y, "d")
			_taken[Vector2i(x, y)] = true

## Pave over the canal at columns `west`..`west + 2` and keep the ends clear; `_bridges` puts the rails on later.
func _deck(west: int) -> void:
	var low := 99
	var high := -99
	for x in range(west, west + 3):
		for y in range(0, 18):
			if _at(x, y) == "w":
				low = mini(low, y)
				high = maxi(high, y)
	_decks[west] = Vector2i(low, high)
	for x in range(west, west + 3):
		for y in range(low - 4, high + 5):
			_lay(x, y, "c" if y >= low - 1 and y <= high + 1 else "d")
	_reserve(west - 1, low - 4, 5, high - low + 9)

func _bridges() -> void:
	for west: int in _decks:
		var water: Vector2i = _decks[west]
		for y in range(water.x, water.y + 1):
			_put("object.bridge_rail", west, y, 1)
			_put("object.bridge_rail", west + 2, y, 3)

# ---- objects ----

## The scatter that holds column `x`.
func _area(x: int) -> RefCounted:
	for entry: Array in _areas:
		if x >= entry[3] and x < entry[4]:
			return entry[0]
	return _areas[0][0]

func _put(key: String, x: int, y: int, rot := 0) -> void:
	var area := _area(x)
	area.object(key, x, y, rot)
	for tile: Vector2i in area.tiles_of(key, x, y, rot):
		_taken[tile] = true

## `_put`, only where every tile is free, dry ground outside the junction.
func _try(key: String, x: int, y: int, rot := 0) -> bool:
	for tile: Vector2i in _area(x).tiles_of(key, x, y, rot):
		var under := _at(tile.x, tile.y)
		if _taken.has(tile) or under == "" or under == "w" or JUNCTION.has_point(tile):
			return false
	_put(key, x, y, rot)
	return true

## A creature on `(x, y)`, or on the nearest tile with nothing on it.
func _npc(key: String, x: int, y: int, wander := 0) -> void:
	for reach in 5:
		for dx in range(-reach, reach + 1):
			for dy in range(-reach, reach + 1):
				var under := _at(x + dx, y + dy)
				if under != "" and under != "w" and _area(x + dx).is_free(x + dx, y + dy):
					_area(x + dx).npc(key, x + dx, y + dy, wander)
					_taken[Vector2i(x + dx, y + dy)] = true
					return
	push_error("nowhere to stand for %s at %d, %d" % [key, x, y])

# ---- places ----

func _places() -> void:
	_rail_line()
	_bridges()
	_west()
	_camp()
	_scrapyards()
	_yard_head()
	_cokeworks()
	_highway()
	_streets()
	_pleasant_acres()
	_end_of_road()
	_tech()
	_wild()

func _rail_line() -> void:
	for x in range(WEST, 560):
		if x < JUNCTION.position.x or x >= JUNCTION.end.x:
			_put("object.rail", x, 45)

## A fence round a paddock, most of it still up.
func _paddock(x: int, y: int, width: int, length: int) -> void:
	_blob(x + width / 2, y + length / 2, width * 0.55, length * 0.55, "d")
	var edges := []
	for tx in range(x, x + width):
		edges.append([tx, y + length - 1, 0])
		edges.append([tx, y, 2])
	for ty in range(y, y + length):
		edges.append([x, ty, 1])
		edges.append([x + width - 1, ty, 3])
	for edge: Array in edges:
		if _grove.get_noise_2d(edge[0] * 3, edge[1] * 3) > -0.22 and not _taken.has(Vector2i(edge[0], edge[1])):
			_area(edge[0]).object("object.chain_fence", edge[0], edge[1], edge[2])
	_reserve(x + 1, y + 1, width - 2, length - 2)
	for i in width * length / 14:
		var at := Vector2i(x + rng.randi_range(1, width - 2), y + rng.randi_range(1, length - 2))
		if _area(at.x).is_free(at.x, at.y):
			_area(at.x).object("object.grass_tuft", at.x, at.y)

## What is left of a shed: some walls, a crate or two.
func _ruin(x: int, y: int, width: int, length: int) -> void:
	_blob(x + width / 2, y + length / 2, width * 0.8, length * 0.8, "d")
	for tx in range(x, x + width):
		for side: Array in [[y + length - 1, 0], [y, 2]]:
			if rng.randf() < 0.6:
				_area(tx).object("object.shed_wall", tx, side[0], side[1])
	for ty in range(y, y + length):
		for side: Array in [[x, 1], [x + width - 1, 3]]:
			if rng.randf() < 0.55:
				_area(side[0]).object("object.shed_wall", side[0], ty, side[1])
	_reserve(x, y, width, length)
	for entry: Array in [["object.crate", x + 1, y + 1], ["object.rusty_drum", x + width - 2, y + length - 2]]:
		if _area(entry[1]).is_free(entry[1], entry[2]):
			_put(entry[0], entry[1], entry[2], rng.randi_range(0, 3))

func _pond(cx: int, cy: int, rx: float, ry: float) -> void:
	_blob(cx, cy, rx + 3.0, ry + 3.0, "d")
	_blob(cx, cy, rx, ry, "w")

func _west() -> void:
	_paddock(-52, 14, 22, 10)
	_paddock(-27, 14, 20, 10)
	_paddock(-48, 52, 26, 12)
	_paddock(-40, -12, 24, 9)
	_ruin(-18, 36, 7, 5)
	_ruin(-56, 36, 5, 4)
	_put("object.covered_car", -10, 24, 1)
	_pond(-36, 92, 8, 6)
	_pond(26, 106, 10, 7)
	_pond(232, 108, 12, 7)
	_pond(186, -46, 8, 5)
	_pond(510, 102, 11, 8)
	_pond(418, -50, 9, 6)

func _camp() -> void:
	_blob(57, 81, 10, 7, "d")
	_put("object.burn_barrel", 56, 81)
	_put("object.cot", 53, 83)
	_put("object.cot", 59, 84, 1)
	_put("object.crate", 51, 79)
	_put("object.crate", 62, 78, 1)
	_put("object.jerrycan", 58, 79)
	_put("object.fallen_log", 54, 77)
	_put("object.yard_lamp", 50, 85)
	_reserve(50, 76, 14, 11)

## Wrecks and heaps in loose rows, with lanes between.
func _scrap_rows(x: int, y: int, width: int, rows: int) -> void:
	var things := ["object.covered_car", "object.cargo_stack", "object.tyre_stack", "object.rusty_drum",
		"object.cable_spool", "object.oil_drum", "object.crate"]
	for row in rows:
		var tx := x + rng.randi_range(0, 3)
		while tx < x + width:
			_try(things[rng.randi_range(0, things.size() - 1)], tx, y + row * 5 + rng.randi_range(0, 1), rng.randi_range(0, 3))
			if rng.randf() < 0.5:
				_try("object.rusty_drum", tx + 1, y + row * 5 + 2)
			tx += rng.randi_range(3, 6)

func _scrapyards() -> void:
	_blob(128, 21, 30, 10, "d")
	_scrap_rows(104, 16, 50, 3)
	for x: int in [104, 130, 154]:
		_try("object.yard_lamp", x, 26)
	_blob(136, 73, 32, 15, "d")
	_scrap_rows(112, 64, 48, 5)
	_ruin(116, 66, 8, 6)
	_ruin(144, 82, 7, 5)
	_ruin(122, -36, 7, 5)
	_ruin(240, -38, 8, 5)
	_ruin(300, 86, 7, 6)
	_ruin(162, 66, 6, 5)

## The wasteland over the rail yard: the manhole down, and what was left lying.
func _yard_head() -> void:
	_blob(207, 55, 12, 7, "g")
	_put("object.manhole", 206, 52)
	_reserve(204, 49, 5, 5)
	_put("object.derailed_wagon", 214, 49)
	_put("object.derailed_wagon", 238, 39, 1)
	_put("object.derailed_wagon", 252, 50)
	_put("object.signal_box", 195, 55)
	_put("object.burn_barrel", 210, 56)
	_put("object.crate", 211, 55)
	_scrap_rows(196, 17, 44, 2)

func _cokeworks() -> void:
	_blob(288, 55, 32, 12, "g")
	_fill(264, 48, 48, 14, "c")
	_reserve(264, 48, 48, 14)
	# The ovens in a row at the back, chimneys beside them, the waste heaps between them and the line.
	for x: int in [270, 274, 278, 282]:
		_put("object.coke_oven", x, 56)
	_put("object.chimney", 290, 57)
	_put("object.chimney", 297, 57)
	for at: Vector2i in [Vector2i(268, 50), Vector2i(273, 49), Vector2i(279, 51), Vector2i(286, 49), Vector2i(292, 51),
			Vector2i(299, 49), Vector2i(304, 53)]:
		_put("object.coke_slag", at.x, at.y)
	_put("object.yard_lamp", 267, 55)
	_put("object.yard_lamp", 296, 53)
	_put("object.burn_barrel", 276, 53)
	for at: Vector2i in [Vector2i(271, 47), Vector2i(283, 52), Vector2i(295, 47), Vector2i(302, 52)]:
		_npc("npc.slag_rat", at.x, at.y, 4)
	# The old tip across the road, still smouldering.
	_blob(290, -4, 22, 9, "g")
	for i in 14:
		_try("object.coke_slag", rng.randi_range(272, 308), rng.randi_range(-10, 0), rng.randi_range(0, 3))
	_scrap_rows(266, 16, 52, 2)

func _highway() -> void:
	# Barriers along both sides, open where the roads, the line and the canal cross; gappy where nobody mends them.
	for y in range(SOUTH, NORTH):
		if y in range(-27, -13) or y in range(4, 19) or y in range(28, 37) or y in range(40, 50):
			continue
		var tended := y >= -8 and y <= 70
		for side: Array in [[348, 1], [357, 3]]:
			if tended or _grove.get_noise_2d(side[0] * 2, y * 2) > 0.05:
				_put("object.road_barrier", side[0], y, side[1])
	for y: int in [-52, -34, -4, 20, 38, 54, 78, 100]:
		_put("object.overpass_pillar", 344, y)
		_put("object.overpass_pillar", 360, y)
	for at: Array in [[350, -48, 0], [353, -30, 3], [350, 4, 0], [353, 22, 1], [350, 38, 0], [354, 52, 2], [351, 58, 1],
			[353, 76, 0], [350, 96, 1], [354, 114, 2]]:
		_put("object.covered_car", at[0], at[1], at[2])
	_put("object.crossbuck", 346, 49)
	_put("object.crossbuck", 359, 40)
	for at: Vector2i in [Vector2i(353, 12), Vector2i(352, 54), Vector2i(354, 88), Vector2i(351, -40)]:
		_npc("npc.scavenger", at.x, at.y, 4)

## A house facing south (its back to the north) or north, on the 6 x 6 tiles whose south-west corner is `(x, y)`.
func _house(key: String, x: int, y: int, faces_south: bool) -> void:
	if faces_south:
		_put(key, x, y)
	else:
		_put(key, x + 5, y + 5, 2)

func _streets() -> void:
	# The street you walk through.
	_fill(392, 18, 52, 3, "c")
	_fill(416, 12, 3, 22, "c")
	_reserve(392, 17, 52, 5)
	_reserve(415, 12, 5, 22)
	var n := 0
	for x: int in [393, 401, 408, 422, 430, 438]:
		_house(HOUSES[n % 3], x, 22, true)
		_house(HOUSES[(n + 1) % 3], x, 12, false)
		_put("object.mailbox", x + 6, 21)
		n += 1
	_put("object.street_lamp", 420, 17)
	_put("object.covered_car", 443, 19, 1)
	# Further out the estate thins: some houses, more footings.
	_stroke([[417, 48], [419, 62], [416, 75]], 1.4, "d", 0.6, 1.0)
	_fill(394, 75, 56, 3, "c")
	_reserve(394, 74, 56, 5)
	for at: Array in [[398, 0], [408, 1], [430, 2], [440, 0]]:
		_house(HOUSES[at[1]], at[0], 79, true)
		_put("object.mailbox", at[0] + 6, 78)
	_ruin(421, 79, 6, 5)
	_ruin(400, 68, 6, 5)
	_ruin(436, 68, 7, 5)
	_fill(398, -30, 50, 3, "c")
	_reserve(398, -31, 50, 5)
	for at: Array in [[404, 2], [428, 0], [438, 1]]:
		_house(HOUSES[at[1]], at[0], -26, true)
	_ruin(414, -26, 6, 5)
	_ruin(404, -37, 6, 5)
	_ruin(470, 68, 7, 6)
	_ruin(486, -30, 6, 5)

func _pleasant_acres() -> void:
	var a: RefCounted = _area(448)
	_blob(480, 15, 34, 20, "m")
	# Streets: one across the estate and one up through the gate to the road.
	_fill(458, 14, 44, 3, "c")
	_fill(478, 14, 4, 17, "c")
	_reserve(455, 2, 51, 28)
	_reserve(477, 28, 6, 6)
	# The hedge all round, open at the gate. A hedge stands on an edge: 0 north, 1 west, 2 south, 3 east.
	for x in range(454, 506):
		_put("object.hedge", x, 2, 2)
		if x not in range(478, 482):
			_put("object.hedge", x, 28, 0)
	for y in range(2, 29):
		_put("object.hedge", 454, y, 1)
		_put("object.hedge", 505, y, 3)
	_put("object.estate_gate", 478, 28)
	var n := 0
	for x: int in [456, 463, 491, 498]:
		_house(HOUSES[n % 3], x, 19, true)
		_house(HOUSES[(n + 2) % 3], x, 7, false)
		_put("object.mailbox", x + 6, 18)
		n += 1
	# The commissary faces the street from a small square beside the gate. An awning hangs from a wall, so it is a
	# lean-to: a back and two ends.
	_fill(469, 18, 20, 7, "c")
	for x in range(470, 474):
		_put("object.house_wall", x, 22, 0)
		_put("object.awning", x, 22)
	_put("object.house_wall", 470, 22, 1)
	_put("object.house_wall", 473, 22, 3)
	_put("object.stall_counter", 472, 21)
	_npc("npc.acres_grocer", 472, 22)
	_put("object.crate", 470, 22)
	_put("object.bench", 475, 24)
	_npc("npc.acres_chair", 476, 18)
	_npc("npc.acres_guard", 477, 29)
	_npc("npc.acres_resident", 464, 15, 3)
	_npc("npc.acres_resident", 495, 15, 3)
	for at: Vector2i in [Vector2i(477, 24), Vector2i(482, 18), Vector2i(463, 18), Vector2i(496, 18)]:
		_put("object.street_lamp", at.x, at.y)
	_clubhouse(a)
	for i in 130:
		_try("object.grass_tuft", rng.randi_range(456, 503), rng.randi_range(4, 12))

## The residents' clubhouse: a hall downstairs, the archive upstairs.
func _clubhouse(a: RefCounted) -> void:
	var door := [Vector3i(478, 11, 0), Vector3i(479, 11, 0)]
	_fill(472, 3, 14, 9, "c")
	_fill(478, 12, 2, 2, "c")
	a.walls("object.house_wall", 472, 3, 14, 9, door, "object.house_window")
	a.object("object.stairs_up", 473, 5)
	a.object("object.desk", 482, 5)
	a.object("object.bench", 481, 9)
	a.object("object.timetable", 476, 4)
	a.on_level(1)
	# The floor, left open over the flight (x 473..474, y 5..7) so the stairs below are seen.
	a.ground("concrete", 472, 3, 14, 2)
	a.ground("concrete", 472, 5, 1, 3)
	a.ground("concrete", 475, 5, 11, 3)
	a.ground("concrete", 472, 8, 14, 4)
	a.walls("object.house_wall", 472, 3, 14, 9, [], "object.house_window")
	a.object("object.stairs_down", 473, 5)
	for x in range(478, 484):
		a.object("object.filing_cabinet", x, 11)
	a.object("object.desk", 481, 7)
	a.object("object.crate", 484, 10)
	a.on_level(0)

## Where the milestone stops: a river across everything, with the road and line ending at it.
func _end_of_road() -> void:
	_put("object.derailed_wagon", 560, 45)
	for y in range(30, 35):
		_put("object.road_barrier", 563, y, 3)
	_put("object.covered_car", 558, 31, 1)

## Working tech, patched and still switched on: what makes this a district of the City's time and not only its ruins.
## Terminals and vending machines stand where people stop, cameras watch the better addresses, and relay masts and
## adverts line the way.
func _tech() -> void:
	var placed := {
		"object.terminal": [[203, 54], [263, 46], [343, 27], [418, 21], [552, 33]],
		"object.vending_machine": [[60, 82], [263, 51], [362, 33], [411, 21]],
		"object.ad_screen": [[-12, 35], [110, 37], [232, 39], [335, 38], [378, 38], [395, 30], [521, 37]],
		"object.relay_mast": [[-34, 54], [146, 62], [322, 60], [430, 102], [534, 62]],
		"object.camera_pole": [[346, 38], [395, 17], [421, 21], [476, 31], [483, 31], [556, 36]],
		"object.cable_cabinet": [[-26, 38], [128, 38], [208, 40], [252, 40], [312, 38], [388, 25], [446, 36]],
		"object.solar_array": [[-30, 42], [50, 76], [63, 81], [457, 5], [466, 5], [494, 5]],
		"object.drone": [[-8, -18], [118, 52], [244, 21], [403, 41], [524, 24]],
	}
	for key: String in placed:
		for at: Array in placed[key]:
			_near(key, at[0], at[1])

	# Inside the estate and the works the ground is spoken for, so these are put exactly.
	for at: Array in [["object.terminal", 473, 25], ["object.vending_machine", 500, 17], ["object.camera_pole", 465, 17],
			["object.camera_pole", 498, 17], ["object.solar_array", 292, 53]]:
		_put(at[0], at[1], at[2])

## `_try` on `(x, y)`, or on the nearest tile where it fits.
func _near(key: String, x: int, y: int) -> void:
	for reach in 6:
		for dx in range(-reach, reach + 1):
			for dy in range(-reach, reach + 1):
				if _try(key, x + dx, y + dy):
					return
	push_error("nowhere to put %s at %d, %d" % [key, x, y])

## The power line, and what has moved into the empty country.
func _wild() -> void:
	# Its wires span 24 tiles to the next one east, so it keeps to a straight line; where it cannot stand it is broken.
	var x := -56
	while x <= 536:
		if _try("object.pylon", x, 70):
			_reserve(x - 1, 69, 4, 4)
		x += 24
	for at: Vector2i in [Vector2i(-30, 100), Vector2i(176, 104), Vector2i(298, 108), Vector2i(104, -42),
			Vector2i(540, 92)]:
		_npc("npc.feral_dog", at.x, at.y, 5)
		_npc("npc.feral_dog", at.x + 3, at.y - 2, 5)
	_npc("npc.slag_rat", 120, 70, 4)
	_npc("npc.slag_rat", 148, 80, 4)

# ---- plants and litter ----

## `[key, chance per tile]` for country of this kind; `g` is the grove noise there, high in a clump.
func _dressing(biome: String, g: float) -> Array:
	match biome:
		"forest":
			if g > 0.02:
				return [["object.pine", 0.065], ["object.pine_small", 0.05], ["object.broadleaf", 0.035],
					["object.dead_tree", 0.018], ["object.bush", 0.045], ["object.grass_tuft", 0.05],
					["object.fallen_log", 0.005], ["object.boulder", 0.004]]
			return [["object.grass_tuft", 0.11], ["object.bush", 0.02], ["object.broadleaf", 0.01],
				["object.pine_small", 0.012], ["object.fallen_log", 0.002]]
		"fields":
			return [["object.grass_tuft", 0.24 if g > 0.1 else 0.025], ["object.bush", 0.007],
				["object.broadleaf", 0.002]]
		"meadow":
			if g > 0.36:
				return [["object.broadleaf", 0.035], ["object.pine_small", 0.03], ["object.bush", 0.06],
					["object.grass_tuft", 0.12]]
			return [["object.grass_tuft", 0.12 if g > -0.05 else 0.02], ["object.bush", 0.007],
				["object.boulder", 0.002]]
		"scrap":
			return [["object.grass_tuft", 0.02], ["object.rusty_drum", 0.012 if g > 0.2 else 0.002],
				["object.tyre_stack", 0.008 if g > 0.2 else 0.001], ["object.dead_tree", 0.003]]
		"waste":
			return [["object.grass_tuft", 0.02], ["object.dead_tree", 0.016 if g > 0.15 else 0.002],
				["object.boulder", 0.016 if g < -0.22 else 0.0015], ["object.bush", 0.002], ["object.rusty_drum", 0.001]]
		"industrial":
			return [["object.grass_tuft", 0.008], ["object.crate", 0.008 if g > 0.3 else 0.0],
				["object.oil_drum", 0.006 if g > 0.3 else 0.0], ["object.boulder", 0.002]]
		_:
			return [["object.grass_tuft", 0.05], ["object.bush", 0.012], ["object.broadleaf", 0.006],
				["object.dead_tree", 0.003]]

func _dress() -> void:
	for y in range(SOUTH, NORTH):
		for x in range(WEST, EAST):
			var tile := Vector2i(x, y)
			var under := _at(x, y)
			if under == "" or under == "w" or _taken.has(tile):
				continue
			if _at(x - 1, y) == "w" or _at(x + 1, y) == "w" or _at(x, y - 1) == "w" or _at(x, y + 1) == "w":
				if rng.randf() < 0.22:
					_try("object.reeds", x, y, rng.randi_range(0, 3))
				continue
			var g := _grove.get_noise_2d(x, y)
			var things: Array
			# Woods thicken towards the rim of the map, so the end of the land is never a bare line.
			var rim := mini(mini(x - WEST, EAST - 1 - x), mini(y - SOUTH, NORTH - 1 - y))
			if rim < 7.0 + g * 9.0 and under != "c":
				things = [["object.pine", 0.11], ["object.pine_small", 0.08], ["object.broadleaf", 0.055],
					["object.dead_tree", 0.04], ["object.bush", 0.05]]
			elif under == "c":
				things = [["object.grass_tuft", 0.004]]
			else:
				things = _dressing("meadow" if _from_junction(x, y) < 10.0 else _biome(x, y), g)
			var roll := rng.randf()
			for entry: Array in things:
				roll -= entry[1]
				if roll < 0.0:
					# Trees want soil.
					var tree: bool = entry[0] in ["object.pine", "object.pine_small", "object.broadleaf"]
					if not (tree and under == "g"):
						_try(entry[0], x, y, rng.randi_range(0, 3))
					break

# ---- relief ----

## Every corner of these tiles stays level.
func _keep_level(x: int, y: int, width := 1, length := 1) -> void:
	for tx in range(x, x + width + 1):
		for ty in range(y, y + length + 1):
			_level[Vector2i(tx, ty)] = true

## Water and its banks, what is laid or built on level ground, and where people stand.
func _find_level() -> void:
	_keep_level(-3, -3, JUNCTION.size.x + 6, JUNCTION.size.y + 6)
	# The rim of the map meets the flat land beyond it.
	for side: Rect2i in [Rect2i(WEST, SOUTH, WIDE, 2), Rect2i(WEST, NORTH - 2, WIDE, 2), Rect2i(WEST, SOUTH, 2, TALL),
			Rect2i(EAST - 2, SOUTH, 2, TALL)]:
		_keep_level(side.position.x, side.position.y, side.size.x, side.size.y)
	for x in range(WEST, EAST):
		for y in range(SOUTH, NORTH):
			match _at(x, y):
				"w":
					_keep_level(x - 2, y - 2, 5, 5)
				"c":
					_keep_level(x, y)
	for x in range(WEST, 564):
		_keep_level(x, roundi(_course(ROAD, x)) - 2, 1, 5)
	_keep_level(WEST, 42, 564 - WEST, 7)  # the line
	_keep_level(343, SOUTH, 19, TALL)  # the highway
	_keep_level(454, 0, 52, 32)  # Pleasant Acres
	_keep_level(50, 75, 14, 12)  # the camp
	for entry: Array in _areas:
		_level_under(entry[0], entry[0].root)

## Walls and anything wider than a tile need level ground; people and what lies about are kept on it too.
func _level_under(area: RefCounted, node: Node) -> void:
	var script: Script = node.get_script()
	if script != null and script.resource_path.ends_with("map_level.gd"):
		return  # upper floors
	if script != null and "key" in node:
		var at := Vector2i(floori(node.position.x), floori(-node.position.z))
		if script.resource_path.ends_with("map_object.gd"):
			var def: Dictionary = Catalogue.library().object(node.key)
			if def.wall or def.width * def.length > 1:
				for tile: Vector2i in area.tiles_of(node.key, at.x, at.y, posmod(roundi(node.rotation.y / (PI / 2.0)), 4)):
					_keep_level(tile.x, tile.y)
		else:
			_keep_level(at.x - 1, at.y - 1, 3, 3)
	for child in node.get_children():
		_level_under(area, child)

## Whether every corner within `radius` of `at` may be raised.
func _can_shape(at: Vector2i, radius: int) -> bool:
	for x in range(at.x - radius, at.x + radius + 1):
		for y in range(at.y - radius, at.y + radius + 1):
			if Vector2(x - at.x, y - at.y).length() < radius and _level.has(Vector2i(x, y)):
				return false
	return true

func _shape(x: int, y: int) -> Node3D:
	var node := _area(x)._node("map_hill", "Relief", "Hill") as Node3D
	node.position = Vector3(x, 0, -y)
	return node

func _hill(at: Vector2i, radius: float, top: float, height: float) -> void:
	var node := _shape(at.x, at.y)
	node.radius = radius
	node.top = top
	node.height = height

func _relief() -> void:
	_find_level()
	# Its own generator, so that changing the relief moves nothing else.
	var roll := RandomNumberGenerator.new()
	roll.seed = 4207
	_quarry()
	for crag: Array in CRAGS:
		_crag(Vector2i(crag[0], crag[1]), crag[2], crag[3], crag[4])
	# One chance in each patch of country. Slopes are gentle enough that two overlapping stay walkable.
	for cell_x in range(WEST, EAST, 14):
		for cell_y in range(SOUTH, NORTH, 14):
			var at := Vector2i(cell_x + roll.randi_range(2, 11), cell_y + roll.randi_range(2, 11))
			var spec: Array = RELIEF[_biome(at.x, at.y)]
			var chance := roll.randf()
			var height := snappedf(roll.randf_range(spec[1], spec[2]), 0.25)
			var wide := roll.randi_range(8, 13)
			if chance > spec[0] or absf(height) < 0.5:
				continue
			# Shrunk until it fits between what must stay level; its height shrinks with it.
			for radius in range(wide, 4, -1):
				if _can_shape(at, radius):
					var top := roundi(radius * 0.25)
					var most := (radius - top) * 0.3
					_hill(at, radius, top, snappedf(clampf(height, -most, most), 0.25))
					break

## On `near`, or as close to it as there is room.
func _crag(near: Vector2i, radius: int, top: int, height: float) -> void:
	for reach in 14:
		for dx in range(-reach, reach + 1):
			for dy in range(-reach, reach + 1):
				var at := near + Vector2i(dx, dy)
				if _inside(at.x, at.y) and _can_shape(at, radius + 1):
					_hill(at, radius, top, height)
					_keep_level(at.x - radius, at.y - radius, radius * 2, radius * 2)  # nothing else piles on it
					return
	push_error("no room for the crag near %s" % near)

func _quarry() -> void:
	for x in range(QUARRY.position.x, QUARRY_RAMP.end.x + 1):
		for y in range(QUARRY.position.y, QUARRY.end.y + 1):
			if _level.has(Vector2i(x, y)):
				push_error("the quarry runs into level ground at %d, %d" % [x, y])
				return
	var pit := _shape(QUARRY.position.x, QUARRY.position.y)
	pit.mode = "flatten"
	pit.size = QUARRY.size
	pit.height = -QUARRY_DEPTH
	var ramp := _shape(QUARRY_RAMP.position.x, QUARRY_RAMP.position.y)
	ramp.mode = "ramp"
	ramp.size = QUARRY_RAMP.size
	ramp.height = -QUARRY_DEPTH
	ramp.end_height = 0.0
	_keep_level(QUARRY.position.x - 12, QUARRY.position.y - 12, QUARRY.size.x + QUARRY_RAMP.size.x + 24,
		QUARRY.size.y + 24)  # nothing rolls into it

# ---- writing ----

func _save() -> void:
	for entry: Array in _areas:
		var rows := PackedStringArray()
		for y in range(NORTH - 1, SOUTH - 1, -1):
			var row := ""
			for x in range(entry[3], entry[4]):
				var letter := _at(x, y)
				row += "." if letter == "" else letter
			rows.append(row)
		entry[1].rows = rows
		entry[0].save(DIR + String(entry[2]) + ".tscn", force)
		entry[0].root.free()

## The marshalling yard under the embankment: a landing, two passages, a great hall of dead track and the chamber where
## the Shunter still works. One level down, spanning two squares.
func _rail_yard() -> void:
	var a := Scatter.new("rail_yard", 77, -1)
	a.ground("concrete", 200, 46, 14, 12)  # the landing
	a.ground("dirt", 170, 49, 30, 4)  # west passage
	a.ground("gravel", 150, 39, 20, 24)  # great hall
	a.ground("dirt", 214, 50, 18, 3)  # east passage
	a.ground("gravel", 232, 45, 14, 14)  # the Shunter's chamber
	a.wall_in("object.rock_wall")
	a.object("object.ladder_up", 206, 52)
	a.reserve(204, 49, 5, 5)
	# Keep the way through clear.
	a.reserve(150, 49, 96, 4)
	for y: int in [43, 57]:
		for x in range(151, 169):
			a.object("object.rail", x, y)
	for at: Vector2i in [Vector2i(153, 46), Vector2i(162, 46), Vector2i(154, 55), Vector2i(163, 55)]:
		a.object("object.overpass_pillar", at.x, at.y)
	a.object("object.derailed_wagon", 158, 60)
	a.object("object.derailed_wagon", 160, 40)
	for x in range(234, 245):
		a.object("object.rail", x, 55)
	a.object("object.derailed_wagon", 238, 47)
	for at: Vector2i in [Vector2i(201, 56), Vector2i(212, 47), Vector2i(185, 52), Vector2i(151, 52), Vector2i(167, 49),
			Vector2i(223, 50), Vector2i(233, 57), Vector2i(244, 46), Vector2i(160, 61)]:
		a.try_object("object.yard_lamp", at.x, at.y)
	for at: Vector2i in [Vector2i(156, 51), Vector2i(164, 42), Vector2i(152, 59), Vector2i(180, 50), Vector2i(166, 60)]:
		a.npc("npc.slag_rat", at.x, at.y, 3)
	a.npc("npc.yard_shunter", 240, 52, 3)
	a.scatter("scrapyard", 151, 40, 18, 22, 0.5)
	a.scatter("scrapyard", 233, 46, 12, 12, 0.3)
	a.save(DIR + "rust_belt/rail_yard.tscn", force)
	a.root.free()
