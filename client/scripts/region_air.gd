extends RefCounted
## The air of each stretch of country: how light, how clear and how wet it is, and what drifts in it. It is one night, and
## where you stand in it matters: the last of the dusk is in the west, over the Grainlands, and the City's murk is in the
## east. Between them the woods hold mist, the Cokeworks breathes soot through a thin rain and Pleasant Acres has the clear sky it was sold with.
## A place says only what is unlike the open country round it (`PLAIN`); `at` blends them, so a border is a walk, not a line.

const Atmosphere := preload("res://scripts/atmosphere.gd")

## The open country: `Atmosphere.OUTSIDE` and what the sky and the weather need besides. `city` and `dusk` are how strongly the
## sky's two glows show, `cloud` how much of it is covered. `rain` is the share of a spell that falls here, `damp` how wet the
## ground stays between spells. `mist` lies on the ground. `motes` is how much drifts, `mote` its colour, `drift` which way.
## The `hear_` ones are how loud each of `air_sound.gd`'s beds is, 0 to 1.
const PLAIN := {
	"mid": Color(0.075, 0.115, 0.165), "top": Color(0.022, 0.036, 0.065), "city": 1.0, "dusk": 1.0, "cloud": 1.0,
	"rain": 1.0, "damp": 0.30, "mist": 0.0, "embers": 1.0,
	"motes": 0.0, "mote": Color(0.5, 0.5, 0.5), "drift": Vector3(0.2, -0.5, 0.0),
	"hear_wind": 0.35, "hear_field": 0.0, "hear_wood": 0.0, "hear_works": 0.0, "hear_tower": 0.0,
}

## `area` in tiles (x east, y north), `fade` how far outside it the air changes over.
const PLACES: Array[Dictionary] = [
	# The Grainlands: the sun is only just down. Long, low, warm light across the wheat, dry, with chaff in it.
	{"area": Rect2(-704, -64, 414, 192), "fade": 60.0, "look": {
		"moon": Color(1.0, 0.66, 0.42), "moon_energy": 0.92, "moon_from": Vector3(-23.0, -72.0, 0.0),
		"ambient": Color(0.50, 0.46, 0.60), "ambient_energy": 0.95,
		"fog": Color(0.44, 0.315, 0.27), "fog_from": 45.0, "fog_to": 640.0, "fog_density": 0.80,
		"mid": Color(0.20, 0.17, 0.25), "top": Color(0.045, 0.055, 0.115), "city": 0.15, "dusk": 2.4, "cloud": 0.75,
		"rain": 0.0, "damp": 0.06, "embers": 0.0,
		"motes": 0.55, "mote": Color(0.95, 0.78, 0.48), "drift": Vector3(0.9, 0.04, 0.2),
		"hear_wind": 0.25, "hear_field": 1.0}},
	# The woods and the solar field west of the Cross: still, green, and mist to the knee.
	{"area": Rect2(-215, -64, 170, 192), "fade": 45.0, "look": {
		"moon": Color(0.62, 0.80, 0.84), "moon_energy": 0.72,
		"ambient": Color(0.33, 0.47, 0.49), "ambient_energy": 0.80,
		"fog": Color(0.175, 0.24, 0.235), "fog_from": 20.0, "fog_to": 230.0, "fog_density": 0.88,
		"mid": Color(0.07, 0.12, 0.14), "city": 0.4, "rain": 0.35, "damp": 0.42, "mist": 0.45, "embers": 0.0,
		"hear_wind": 0.1, "hear_wood": 1.0}},
	# Under the Dead Tower: it stands between you and whatever light there is.
	{"area": Rect2(-40, 62, 126, 120), "fade": 16.0, "look": {
		"moon": Color(0.54, 0.67, 0.92), "moon_energy": 0.60,
		"ambient": Color(0.29, 0.39, 0.55), "ambient_energy": 0.76,
		"fog": Color(0.105, 0.14, 0.18), "fog_from": 30.0, "fog_to": 420.0, "city": 0.8, "dusk": 0.5,
		"rain": 0.6, "damp": 0.45, "mist": 0.35, "embers": 0.5,
		"hear_wind": 0.3, "hear_tower": 1.0}},
	# The road and the solar field east of the market: the cloud has torn open here.
	{"area": Rect2(196, -64, 50, 192), "fade": 26.0, "look": {
		"moon": Color(0.70, 0.80, 1.0), "moon_energy": 0.80, "ambient": Color(0.35, 0.44, 0.62),
		"fog": Color(0.15, 0.19, 0.25), "fog_from": 40.0, "cloud": 0.35, "rain": 0.25, "damp": 0.25, "embers": 0.0}},
	# The Cokeworks: brown air lit from below, soot, and a thin cold rain for the heat to show against.
	{"area": Rect2(262, -64, 64, 192), "fade": 18.0, "look": {
		"moon": Color(0.80, 0.70, 0.62), "moon_energy": 0.42,
		"ambient": Color(0.50, 0.41, 0.37), "ambient_energy": 0.86,
		"fog": Color(0.27, 0.185, 0.135), "fog_from": 14.0, "fog_to": 260.0, "fog_density": 0.88,
		"mid": Color(0.17, 0.115, 0.09), "top": Color(0.05, 0.04, 0.045), "city": 1.7, "dusk": 1.2, "cloud": 1.25,
		"rain": 0.4, "damp": 0.40, "embers": 2.0,
		"motes": 1.0, "mote": Color(0.30, 0.27, 0.26), "drift": Vector3(0.25, -0.55, 0.1),
		"hear_wind": 0.0, "hear_works": 1.0}},
	# The dead highway: pale, flat and empty, with nothing to stop the wind.
	{"area": Rect2(350, -64, 70, 192), "fade": 14.0, "look": {
		"ambient": Color(0.42, 0.47, 0.52), "ambient_energy": 0.82, "fog": Color(0.235, 0.265, 0.28),
		"fog_from": 14.0, "fog_to": 240.0, "fog_density": 0.90, "rain": 0.5, "mist": 0.35, "embers": 0.0,
		"hear_wind": 1.0}},
	# Pleasant Acres: a clear night and a big clean moon, as in the brochure.
	{"area": Rect2(444, -64, 78, 192), "fade": 26.0, "look": {
		"moon": Color(0.80, 0.88, 1.0), "moon_energy": 1.0, "moon_from": Vector3(-54.0, -30.0, 0.0),
		"ambient": Color(0.38, 0.45, 0.64), "ambient_energy": 0.82,
		"fog": Color(0.145, 0.19, 0.28), "fog_from": 60.0, "fog_density": 0.72,
		"mid": Color(0.06, 0.10, 0.19), "top": Color(0.015, 0.03, 0.08), "city": 0.7, "dusk": 0.3, "cloud": 0.15,
		"rain": 0.0, "damp": 0.12, "embers": 0.0,
		"hear_wind": 0.08, "hear_field": 0.55}},
	# The causeway over the water to the City: weather, and a lot of it.
	{"area": Rect2(566, -64, 280, 192), "fade": 40.0, "look": {
		"fog": Color(0.17, 0.205, 0.235), "fog_from": 18.0, "fog_to": 300.0, "fog_density": 0.88, "city": 1.6, "cloud": 1.3,
		"damp": 0.6, "embers": 0.0, "hear_wind": 1.0}},
]

## How much of each place's air there is at a tile, 0 to 1.
static func shares(tile: Vector2) -> PackedFloat32Array:
	var found := PackedFloat32Array()
	for place in PLACES:
		var area: Rect2 = place.area
		found.append(1.0 - smoothstep(0.0, place.fade, tile.distance_to(tile.clamp(area.position, area.end))))
	return found

## The air where these are the shares: every key of `Atmosphere.OUTSIDE` and `PLAIN`.
static func blend(share: PackedFloat32Array) -> Dictionary:
	var look := Atmosphere.OUTSIDE.merged(PLAIN)
	for i in PLACES.size():
		if share[i] > 0.0:
			var theirs: Dictionary = PLACES[i].look
			for key: String in look:
				# What a place leaves out is as in the open country, not as in the neighbour it borders on.
				look[key] = lerp(look[key], theirs.get(key, Atmosphere.OUTSIDE.get(key, PLAIN.get(key))), share[i])
	return look

static func at(tile: Vector2) -> Dictionary:
	return blend(shares(tile))
